//! From the key press to the finished picture: overlay, editor, pinned pictures, files, clipboard and recent captures.

use std::path::PathBuf;

use atlas_core::settings::Workflow;
use atlas_core::{names, time};

use super::*;
use crate::jobs::{Order, Picture, Place, Reply, Source};
use crate::overlay::{self, Found};
use crate::render::{self, Cut, Document, Finish};
use crate::screen::Desktop;
use crate::session::Kept;
use crate::{editor, pin};

impl App {
    // ---- Capture -------------------------------------------------------------------------------------------------

    pub(super) fn capture(self: &Rc<Self>, plan: Plan) {
        if self.leaving.get() {
            return;
        }
        if self.capturing.replace(true) {
            let open = self.overlay.borrow().clone().filter(Window::is_open);
            if let Some(w) = open {
                w.bring_to_front();
            }
            return;
        }
        // Nothing of ours should appear in the picture.
        let (menu, card) = (self.flyout.take(), self.card.take());
        for h in [menu.as_ref().map(Window::hwnd), card.as_ref().map(Window::hwnd)].into_iter().flatten() {
            self.unsettled.set(self.unsettled.get() || !h.is_invalid());
        }
        if let Some(w) = menu {
            w.close();
        }
        if let Some(w) = card {
            w.close();
        }
        let hub = self.hub_window();
        if plan.from_hub && !hub.is_invalid() && unsafe { IsWindowVisible(hub) }.as_bool() {
            hide_at_once(hub, true);
            unsafe {
                let _ = ShowWindow(hub, SW_HIDE);
            }
            self.hub_hidden.set(true);
            self.unsettled.set(true);
        }
        if plan.delay > 0 { self.count_down(plan) } else { self.grab(plan) }
    }

    fn count_down(self: &Rc<Self>, plan: Plan) {
        let go = Rc::new(Cell::new(false));
        let view = Countdown::new(self.shared.clone(), plan.delay, go.clone());
        let p = window::cursor_pos();
        let (work, k) = (window::work_area_at(p), window::scale_at(p));
        let size = crate::countdown::SIZE;
        let opt = Options {
            title: "Atlas ScreenShot".into(),
            class: w!("AtlasScreenShot.Countdown"),
            frame: Frame::Popup { activate: false },
            size,
            at: At::Px(work.right - (size.w * k).round() as i32, work.top),
            ..Options::default()
        };
        match Window::open(opt, view) {
            Ok(w) => {
                w.on_closed(self.sweeper());
                self.unsettled.set(true);
                self.after_countdown.replace(Some((plan, go)));
                self.countdown.replace(Some(w));
            }
            Err(e) => {
                log::write("capture", &format!("countdown: {e}"));
                self.grab(plan);
            }
        }
    }

    /// Takes the picture of the desktop and shows it to be selected.
    pub(super) fn grab(self: &Rc<Self>, plan: Plan) {
        if self.unsettled.replace(false) {
            settle_screen();
        }
        let s = self.now();
        let with_pointer = s.include_cursor && plan.purpose == Purpose::Capture;
        // The largest picture of a graphics card of the last fifteen years. Checked again below.
        let mut desk = Desktop::grab(with_pointer, 16_384);
        if let (Ok(d), Ok(g)) = (&desk, window::gfx()) {
            let (area, max) = (d.area(), g.max_texture() as f32);
            if area.w > max || area.h > max {
                desk = Desktop::grab(with_pointer, max as i32);
            }
        }
        let desk = match desk {
            Ok(d) => Rc::new(d),
            Err(e) => {
                log::write("capture", &format!("the screen could not be copied: {e}"));
                self.finish_capture(true);
                return self.tell(Content::note(false, t(T::CaptureFailed), ""));
            }
        };
        let again = plan.area.map(|[x, y, w, h]| {
            rect((x - desk.origin.0) as f32, (y - desk.origin.1) as f32, w as f32, h as f32).intersect(desk.area())
        });
        // An area of a monitor that is no longer there.
        let again = again.filter(|r| r.w >= 4.0 && r.h >= 4.0);

        // There is nothing left to choose: the result comes without another window.
        let act = match s.post_capture_workflow {
            Workflow::Annotate => None,
            Workflow::Copy => Some(Act::Copy),
            Workflow::SaveAndCopy => Some(Act::SaveAndCopy),
            Workflow::Editor => Some(Act::Edit),
        };
        let whole = (plan.mode == Mode::FullScreen).then(|| desk.area());
        if plan.purpose == Purpose::Capture
            && let (Some(act), Some(r)) = (act, again.or(whole))
        {
            let doc = overlay::cut_out(&desk, r, &Cut::Rect);
            let framed = s.beauty_frame_by_default;
            return self.captured(Some(Box::new(Taken { doc, mode: plan.mode, act, path: None, framed })));
        }

        let a = desk.area();
        let (x, y) = desk.origin;
        let screen = RECT { left: x, top: y, right: x + a.w as i32, bottom: y + a.h as i32 };
        let id = self.next_id();
        let mut view = Overlay::new(self.shared.clone(), id, desk, plan.purpose, plan.mode);
        if let Some(r) = again {
            view = view.with_area(r);
        }
        let opt = Options {
            title: "Atlas ScreenShot".into(),
            class: w!("AtlasScreenShot.Overlay"),
            frame: Frame::Screen(screen),
            ..Options::default()
        };
        match Window::open(opt, view) {
            Ok(w) => {
                w.on_closed(self.sweeper());
                self.overlay_id.set(id);
                self.overlay.replace(Some(w));
            }
            Err(e) => {
                log::write("capture", &format!("overlay: {e}"));
                self.finish_capture(true);
                self.tell(Content::note(false, t(T::CaptureFailed), ""));
            }
        }
    }

    /// The screen that the overlay shows is no longer there.
    pub(super) fn interrupt_capture(&self) {
        let open = self.overlay.borrow().clone().filter(Window::is_open);
        if let Some(w) = open {
            w.send(overlay::Msg::Interrupt);
        }
    }

    /// Ready for the next capture. The main window comes back if it was hidden for this one.
    pub(super) fn finish_capture(&self, front: bool) {
        self.capturing.set(false);
        self.last_capture.set(Some(Instant::now()));
        if self.hub_hidden.replace(false) {
            let open = self.hub.borrow().clone().filter(Window::is_open);
            if let Some(w) = open {
                if front {
                    w.bring_to_front();
                } else {
                    unsafe {
                        let _ = ShowWindow(w.hwnd(), SW_SHOWNA);
                    }
                }
                hide_at_once(w.hwnd(), false);
            }
        }
    }

    pub(super) fn answer(self: &Rc<Self>, a: Ask) {
        match a {
            Ask::Captured(taken) => self.captured(taken),
            Ask::Interrupted(t) => {
                self.finish_capture(false);
                self.open_studio(Editor::new(self.shared.clone(), self.next_id(), t.doc, t.framed).unsaved(), t.mode);
            }
            Ask::Read { codes, doc, window } => {
                let source = if doc.is_plain() { Some(doc.image.clone()) } else { self.flat(&doc, &Finish::nothing()) };
                match source {
                    Some(i) => jobs::read(&self.mail, codes, Source::Pixels(i), window),
                    None => self.read_done(window, Found { codes, text: Err(t(T::CaptureFailed).into()) }),
                }
            }
            Ask::Edited { window, act, px, path } => {
                let from = self.studios.borrow().iter().find(|s| s.id == window).map(|s| (s.mode, s.unit));
                let (mode, unit) = from.unwrap_or((Mode::Region, 1.0));
                let image = Image::new(px);
                if act == Act::Pin {
                    return self.open_pin(image, unit, None);
                }
                // A picture edited here goes to the recent captures once, however many times it is exported.
                let reply = if window == BY_CARD { Reply::Card } else { Reply::Editor(window) };
                let id = if window == BY_CARD { self.next_id() } else { window };
                self.deliver(id, mode, unit, Source::Pixels(image), act, path, window != BY_CARD, reply);
            }
        }
    }

    fn captured(self: &Rc<Self>, taken: Option<Box<Taken>>) {
        let Some(taken) = taken else { return self.finish_capture(true) };
        let Taken { doc, mode, act, path, framed } = *taken;
        self.finish_capture(!matches!(act, Act::Edit | Act::Pin));
        let s = self.now();
        let unit = doc.unit;
        let picture = |f: &Finish| {
            if doc.is_plain() && f.frame.is_none() && f.watermark.is_none() {
                Some(doc.image.clone())
            } else {
                self.flat(&doc, f)
            }
        };
        let failed = || self.tell(Content::note(false, t(T::CaptureFailed), ""));
        match act {
            Act::Text => match picture(&Finish::nothing()) {
                Some(i) => jobs::read(&self.mail, false, Source::Pixels(i), BY_CARD),
                None => failed(),
            },
            Act::Edit => {
                if let Some(i) = picture(&Finish::nothing()) {
                    let act = if s.auto_copy_to_clipboard { Act::Copy } else { Act::Edit };
                    self.deliver(self.next_id(), mode, unit, Source::Pixels(i), act, None, true, Reply::Quiet);
                }
                self.open_editor(doc, mode, framed);
            }
            Act::Pin => match picture(&Finish::from(&s, framed)) {
                Some(i) => {
                    self.deliver(
                        self.next_id(),
                        mode,
                        unit,
                        Source::Pixels(i.clone()),
                        Act::Pin,
                        None,
                        true,
                        Reply::Quiet,
                    );
                    let place =
                        if mode == Mode::FullScreen || framed { None } else { self.shared.get().state.last_region };
                    self.open_pin(i, unit, place);
                }
                None => failed(),
            },
            Act::Copy | Act::Save | Act::SaveAndCopy => match picture(&Finish::from(&s, framed)) {
                Some(i) => self.deliver(self.next_id(), mode, unit, Source::Pixels(i), act, path, true, Reply::Card),
                None => failed(),
            },
        }
        self.save_soon();
    }

    /// The document as a single picture.
    fn flat(&self, doc: &Document, f: &Finish) -> Option<Image> {
        match render::flatten(doc, &self.now(), f) {
            Ok(px) => Some(Image::new(px)),
            Err(e) => {
                log::write("capture", &format!("the picture could not be drawn: {e}"));
                None
            }
        }
    }

    // ---- Results -------------------------------------------------------------------------------------------------

    /// Copies and saves a picture in the background, according to what was asked for and to the preferences.
    #[allow(clippy::too_many_arguments)]
    fn deliver(
        &self,
        id: u64,
        mode: Mode,
        unit: f32,
        source: Source,
        act: Act,
        path: Option<PathBuf>,
        keep: bool,
        reply: Reply,
    ) {
        let (s, sequence) = {
            let m = self.shared.get();
            (m.now.clone(), m.state.sequence)
        };
        let fresh = matches!(reply, Reply::Card | Reply::Quiet) && keep;
        let copy =
            matches!(act, Act::Copy | Act::SaveAndCopy) || (fresh && s.auto_copy_to_clipboard && act != Act::Pin);
        let save = matches!(act, Act::Save | Act::SaveAndCopy) || (fresh && s.auto_save_captures);
        let place = match path {
            Some(p) => Place::File(p),
            None => Place::Auto,
        };
        jobs::picture(
            &self.mail,
            Order {
                id,
                mode,
                unit,
                source,
                copy: copy.then_some(self.hwnd.0 as isize),
                save: (save && !s.disable_save_to_disk).then_some(place),
                settings: s,
                sequence,
                keep,
                reply,
            },
        );
    }

    pub(super) fn picture_done(self: &Rc<Self>, p: Picture) {
        let Picture { id, mode, unit, size, thumb, png, copied, saved, sequence, keep, reply, failed } = p;
        if let Some(why) = failed {
            log::write("capture", &format!("a picture was lost: {why}"));
            return self.reply(reply, Content::note(false, t(T::CaptureFailed), ""));
        }
        let path = saved.as_ref().and_then(|r| r.as_ref().ok()).cloned();
        let sound = {
            let mut m = self.shared.edit();
            m.state.sequence = m.state.sequence.max(sequence);
            if keep && let Some(px) = thumb {
                let path = path.clone().or_else(|| m.shots.iter().find(|s| s.id == id).and_then(|s| s.path.clone()));
                let shot = Shot { id, thumb: Image::new(px), size, at: time::local_now(), mode, path, unit, png };
                match m.shots.iter_mut().find(|s| s.id == id) {
                    Some(old) => *old = shot,
                    None => m.shots.push(shot),
                }
            }
            m.now.play_capture_sound && keep && reply == Reply::Card
        };
        self.trim_shots();
        self.save_soon();
        self.refresh();
        if sound {
            output::play_sound();
        }
        if let Some(Err(why)) = &saved {
            log::write("capture", &format!("could not save: {why}"));
            return self.reply(reply, card::save_failed(why));
        }
        if copied == Some(false) {
            return self.reply(reply, Content::note(false, t(T::CopyFailed), ""));
        }
        let title = card::title_of(copied == Some(true), path.as_deref());
        match reply {
            Reply::Quiet => {}
            Reply::Card if keep => self.tell(Content::Shot { id, title, ok: true }),
            r => {
                let line = path.map(|p| tf(T::SavedAs, &[("path", &card::file_name(&p))])).unwrap_or(title);
                self.reply(r, Content::note(true, &line, ""));
            }
        }
    }

    /// Tells the result where the person is looking.
    fn reply(self: &Rc<Self>, to: Reply, c: Content) {
        if let Reply::Editor(id) = to
            && let Content::Note { ok, title, .. } = &c
        {
            let w = self.studios.borrow().iter().find(|s| s.id == id).map(|s| s.window.clone());
            if let Some(w) = w.filter(Window::is_open) {
                return w.send(editor::Msg::Told(title.clone(), *ok));
            }
        }
        self.tell(c);
    }

    pub(super) fn read_done(self: &Rc<Self>, to: u64, found: Found) {
        if to != BY_CARD {
            let w = self.overlay.borrow().clone().filter(Window::is_open);
            if let Some(w) = w.filter(|_| to == self.overlay_id.get()) {
                return w.send(overlay::Msg::Found(found));
            }
            let w = self.studios.borrow().iter().find(|s| s.id == to).map(|s| s.window.clone());
            if let Some(w) = w.filter(Window::is_open) {
                w.send(editor::Msg::Found(found));
            }
            return;
        }
        match &found.text {
            Ok(s) => {
                let ok = output::copy_text(self.hwnd, s);
                let title = t(match (ok, found.codes) {
                    (false, _) => T::CopyFailed,
                    (_, true) => T::CodeCopied,
                    _ => T::TextCopied,
                });
                let link = overlay::web_address(s).map(|u| (t(T::OpenAddress).to_owned(), Cmd::Link(u.to_owned())));
                self.tell(Content::Note { ok, title: title.into(), body: s.trim().to_owned(), link });
            }
            Err(why) => {
                let why = if why.is_empty() { t(T::TextNone) } else { why };
                self.tell(Content::note(false, why, ""));
            }
        }
    }

    // ---- Recent captures -----------------------------------------------------------------------------------------

    pub(super) fn trim_shots(&self) {
        let mut m = self.shared.edit();
        let max = m.now.max_history_items.max(0) as usize;
        let extra = m.shots.len().saturating_sub(max);
        m.shots.drain(..extra);
    }

    pub(super) fn shot(self: &Rc<Self>, id: u64, what: ShotCmd) {
        let Some(s) = self.shared.get().shots.iter().find(|s| s.id == id).cloned() else { return };
        let picture = || match gfx::decode_image(&s.png) {
            Ok(px) => Some(Image::new(px)),
            Err(e) => {
                log::write("capture", &format!("a recent capture could not be read: {e}"));
                None
            }
        };
        match what {
            ShotCmd::Edit => {
                if let Some(image) = picture() {
                    self.open_editor(Document { unit: s.unit, ..Document::plain(image) }, s.mode, false);
                }
            }
            ShotCmd::Copy => self.deliver(id, s.mode, s.unit, Source::Png(s.png), Act::Copy, None, false, Reply::Card),
            ShotCmd::Text => jobs::read(&self.mail, false, Source::Png(s.png), BY_CARD),
            ShotCmd::Pin => {
                if let Some(image) = picture() {
                    self.open_pin(image, s.unit, None);
                }
            }
            ShotCmd::Save => {
                let owner = self.hub_window();
                if let Some(p) = output::ask_path(owner, &self.shared) {
                    self.deliver(id, s.mode, s.unit, Source::Png(s.png), Act::Save, Some(p), false, Reply::Card);
                }
            }
            ShotCmd::Remove => {
                self.shared.edit().shots.retain(|x| x.id != id);
                self.refresh();
            }
            ShotCmd::Drag => {
                if let Some(p) = self.file_to_drag(&s) {
                    output::drag_file(self.hwnd, &p);
                }
            }
            ShotCmd::ShowInFolder => {
                if !s.path.as_deref().is_some_and(output::show_in_folder) {
                    self.tell(Content::note(false, t(T::FileGone), ""));
                }
            }
        }
    }

    /// The saved file, or a temporary one with a readable name.
    fn file_to_drag(&self, s: &Shot) -> Option<PathBuf> {
        if let Some(p) = s.path.clone().filter(|p| p.is_file()) {
            return Some(p);
        }
        let folder = output::drag_folder();
        std::fs::create_dir_all(&folder).ok()?;
        let stem = format!("Atlas_{}_{}", s.at.ymd(), s.at.hms('-'));
        let p = folder.join(format!("{}.png", names::sanitize(&stem)));
        std::fs::write(&p, &*s.png).ok()?;
        Some(p)
    }

    // ---- Editor and pinned pictures ------------------------------------------------------------------------------

    pub(super) fn open_editor(self: &Rc<Self>, doc: Document, mode: Mode, framed: bool) {
        self.open_studio(Editor::new(self.shared.clone(), self.next_id(), doc, framed), mode);
    }

    fn open_studio(self: &Rc<Self>, view: Editor, mode: Mode) {
        let (id, unit) = (view.id, view.doc.unit);
        let opt = Options {
            title: format!("{} — Atlas ScreenShot", t(T::EditorTitle)),
            class: w!("AtlasScreenShot.Editor"),
            size: size(1240.0, 800.0),
            min_size: size(1010.0, 600.0),
            ..Options::default()
        };
        match Window::open(opt, view) {
            Ok(window) => {
                window.on_closed(self.sweeper());
                self.studios.borrow_mut().push(Studio { id, window, mode, unit });
            }
            Err(e) => {
                log::write("app", &format!("editor: {e}"));
                self.tell(Content::note(false, t(T::CaptureFailed), ""));
            }
        }
    }

    /// `place` is the area the picture came from: it stays exactly over it.
    fn open_pin(self: &Rc<Self>, image: Image, unit: f32, place: Option<[i32; 4]>) {
        let (monitor, k) = screen::pointer_monitor();
        let room = size((monitor.right - monitor.left) as f32 / k, (monitor.bottom - monitor.top) as f32 / k);
        let (iw, ih) = (image.px().w as i32, image.px().h as i32);
        let view = Pin::new(self.shared.clone(), image, unit, room);
        let s = view.window_size();
        let center = match place {
            Some([x, y, w, h]) if (w, h) == (iw, ih) => POINT { x: x + w / 2, y: y + h / 2 },
            _ => POINT { x: (monitor.left + monitor.right) / 2, y: (monitor.top + monitor.bottom) / 2 },
        };
        let k = window::scale_at(center);
        let at = match place {
            Some([x, y, w, h]) if (w, h) == (iw, ih) && view.zoom == 1.0 && k == unit => {
                let pad = (pin::PAD * k).round() as i32;
                At::Px(x - pad, y - pad)
            }
            _ => At::Px(center.x - (s.w * k / 2.0) as i32, center.y - (s.h * k / 2.0) as i32),
        };
        let opt = Options {
            title: "Atlas ScreenShot".into(),
            class: w!("AtlasScreenShot.Pin"),
            frame: Frame::Popup { activate: true },
            size: s,
            at,
            ..Options::default()
        };
        match Window::open(opt, view) {
            Ok(w) => {
                w.on_closed(self.sweeper());
                self.pins.borrow_mut().push(w);
            }
            Err(e) => log::write("app", &format!("pinned picture: {e}")),
        }
    }

    // ---- Captures across an update -------------------------------------------------------------------------------

    /// Leaves the recent captures, and what was drawn and nobody saved, for the version that opens next.
    pub(super) fn keep_session(&self) {
        let mut list = Vec::new();
        let forbidden = {
            let m = self.shared.get();
            list.extend(m.shots.iter().map(|s| Kept {
                png: s.png.clone(),
                mode: s.mode,
                at: s.at,
                unit: s.unit,
                path: s.path.clone(),
            }));
            m.now.disable_save_to_disk
        };
        if forbidden {
            return;
        }
        let mut keep = |px: Option<Pixels>, mode, unit| {
            if let Some(png) = px.and_then(|px| gfx::encode_png(&px).ok()) {
                list.push(Kept { png: std::sync::Arc::new(png), mode, at: time::local_now(), unit, path: None });
            }
        };
        for s in self.studios.borrow().iter() {
            let unsaved = s.window.peek(|e| e.is_dirty().then(|| e.finished().ok()).flatten()).flatten();
            keep(unsaved, s.mode, s.unit);
        }
        let open = self.overlay.borrow().clone();
        if let Some(t) = open.and_then(|w| w.peek(overlay::Overlay::unfinished).flatten()) {
            keep(self.flat(&t.doc, &Finish::nothing()).map(|i| i.px().clone()), t.mode, t.doc.unit);
        }
        session::put(&list);
    }

    pub(super) fn restored(self: &Rc<Self>, list: Vec<(Kept, Pixels)>) {
        if list.is_empty() {
            return;
        }
        let mut old = Vec::new();
        for (k, px) in list {
            let size = png_size(&k.png);
            old.push(Shot {
                id: self.next_id(),
                thumb: Image::new(px),
                size,
                at: k.at,
                mode: k.mode,
                path: k.path,
                unit: k.unit,
                png: k.png,
            });
        }
        {
            // Captures made in the meantime are newer.
            let mut m = self.shared.edit();
            old.append(&mut m.shots);
            m.shots = old;
        }
        self.trim_shots();
        self.refresh();
    }
}

/// Size written in the header of a PNG file.
fn png_size(b: &[u8]) -> (u32, u32) {
    let int = |i: usize| b.get(i..i + 4).map_or(0, |x| u32::from_be_bytes(x.try_into().unwrap()));
    (int(16), int(20))
}
