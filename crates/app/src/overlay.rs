//! Selection layer: a still picture of the desktop where the person chooses an area and draws on it.
//!
//! Positions are pixels of the desktop picture. The annotations live in those same coordinates, so moving or resizing the
//! selection never touches them.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use atlas_core::settings::{Mode, Workflow};
use atlas_ui::*;

use crate::markup::{self, Item, Markup, box_handles, drag_rect, resize_box, resize_cursor};
use crate::model::{Act, Ask, Cmd, Shared, Taken};
use crate::render::{Cut, Document};
use crate::screen::Desktop;
use crate::strings::{T, t, tf};
use crate::tools::{self, Edit, TOOL, tool, with_key};
use crate::widgets::*;
use crate::{hub, output};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Capture,
    /// Select an area and copy the text in it.
    Text,
    /// Pick the color of a pixel.
    Color,
}

#[derive(Clone, Debug)]
pub enum Msg {
    Pointer(CanvasEvent),
    OverBar(bool),
    Mode(Mode),
    TextMode,
    LastRegion,
    Delay,
    Edit(Edit),
    Framed,
    Finish(Act),
    Save,
    Read(bool),
    /// The person does not want it any more.
    GiveUp,
    /// There is no screen to show any more: Windows was locked, or the monitors changed.
    Interrupt,
    Found(Found),
    CloseFound,
    Note(String),
}

/// Text or codes found in the capture.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub codes: bool,
    pub text: Result<String, String>,
    /// It is already in the clipboard.
    pub copied: bool,
}

impl Found {
    pub fn new(codes: bool, text: Result<String, String>) -> Found {
        Found { codes, text, copied: false }
    }

    /// What to say about what was read.
    pub fn title(&self) -> T {
        match (self.copied, self.codes) {
            (false, _) => T::CopyFailed,
            (_, true) => T::CodeCopied,
            _ => T::TextCopied,
        }
    }
}

#[derive(Clone, Debug)]
enum Drag {
    Select { from: Point },
    Free,
    Shift { from: Point, orig: Rect, cut: Cut },
    Resize { handle: usize, from: Point, orig: Rect },
}

pub struct Overlay {
    shared: Shared,
    theme: Rc<Theme>,
    desk: Rc<Desktop>,
    purpose: Purpose,
    pub mode: Mode,
    /// Monitor that decides the size of the toolbars.
    monitor: usize,
    at: Point,
    mods: Mods,
    over_bar: bool,
    /// The pointer is over the picture, not over a panel nor outside.
    over: bool,
    drag: Option<Drag>,
    free: Vec<Point>,
    space: bool,
    pub sel: Option<Rect>,
    pub cut: Cut,
    pub locked: bool,
    pub markup: Rc<RefCell<Markup>>,
    framed: bool,
    loupe: bool,
    zoom: usize,
    guides: bool,
    note: Option<(String, bool)>,
    reading: bool,
    found: Option<Found>,
    /// Number of this window: the answer to a question of the last capture may come late.
    id: u64,
    /// Chosen in the "save as" dialog, which runs outside the view.
    path: Rc<RefCell<Option<PathBuf>>>,
    finished: bool,
}

/// Pixels shown by the magnifier, for each zoom level.
const ZOOMS: [f32; 4] = [9.0, 13.0, 19.0, 27.0];
const SMALLEST: f32 = 4.0;
const NOTE: u32 = 1;
const BAR_H: f32 = 92.0;

/// A press that moves less than this (DIP) is a click.
const CLICK: f32 = 5.0;

impl Overlay {
    pub fn new(shared: Shared, id: u64, desk: Rc<Desktop>, purpose: Purpose, mode: Mode) -> Overlay {
        let monitor = desk.monitor_at(desk.pointer);
        let (theme, now, mk) = {
            let m = shared.get();
            let theme = m.contrast.clone().unwrap_or_else(|| Rc::new(Theme::new(true, m.accent())));
            (theme, m.now.clone(), Markup::from_model(&m, desk.monitor(monitor).scale))
        };
        let at = desk.pointer;
        let mut o = Overlay {
            shared,
            id,
            theme,
            desk,
            purpose,
            mode,
            monitor,
            at,
            mods: Mods::NONE,
            over_bar: false,
            over: false,
            drag: None,
            free: Vec::new(),
            space: false,
            sel: None,
            cut: Cut::Rect,
            locked: false,
            markup: Rc::new(RefCell::new(mk)),
            framed: now.beauty_frame_by_default,
            loupe: now.show_magnifier_loupe || purpose == Purpose::Color,
            zoom: 1,
            guides: now.show_crosshair_guides && purpose != Purpose::Color,
            note: None,
            reading: false,
            found: None,
            path: Rc::new(RefCell::new(None)),
            finished: false,
        };
        if purpose == Purpose::Capture && mode == Mode::FullScreen {
            o.sel = Some(o.desk.area());
            o.lock();
        }
        o
    }

    /// Opens with an area already selected (repeat the last one).
    pub fn with_area(mut self, area: Rect) -> Overlay {
        self.sel = Some(area.intersect(self.desk.area()));
        self.lock();
        self
    }

    fn scale(&self) -> f32 {
        self.desk.monitor(self.monitor).scale
    }

    /// Area of the current monitor, in DIP of the overlay.
    fn screen(&self) -> Rect {
        self.dip(self.desk.monitor(self.monitor).area)
    }

    fn dip(&self, r: Rect) -> Rect {
        let k = self.scale();
        rect(r.x / k, r.y / k, r.w / k, r.h / k)
    }

    fn lock(&mut self) {
        let Some(r) = self.sel else { return };
        self.locked = true;
        self.drag = None;
        self.note = None;
        self.settle(r);
    }

    /// The monitor of the area decides the size of the lines, but what is already drawn keeps the one it has.
    fn settle(&mut self, area: Rect) {
        self.monitor = self.desk.monitor_of(area);
        let unit = self.scale();
        let mut m = self.markup.borrow_mut();
        if m.items.is_empty() {
            m.look.unit = unit;
        }
    }

    fn follow(&mut self, host: &mut Host) {
        if host.scale != self.scale() {
            host.set_scale(self.scale());
        }
    }

    /// Area under the pointer that a click would capture.
    pub fn target(&self) -> Option<(Rect, String)> {
        if self.over_bar || self.purpose == Purpose::Color {
            return None;
        }
        let window = || self.desk.window_at(self.at).map(|w| (w.area, w.title.clone()));
        let monitor = || Some((self.desk.monitor(self.desk.monitor_at(self.at)).area, String::new()));
        match self.mode {
            Mode::Region => window(),
            Mode::Window => window().or_else(monitor),
            Mode::Monitor => monitor(),
            _ => None,
        }
    }

    fn free_cut(&self) -> Option<(Rect, Cut)> {
        let (mut l, mut t, mut r, mut b) = (f32::MAX, f32::MAX, 0.0f32, 0.0f32);
        for p in &self.free {
            l = l.min(p.x);
            t = t.min(p.y);
            r = r.max(p.x);
            b = b.max(p.y);
        }
        let k = self.scale();
        (self.free.len() >= 3 && r - l >= SMALLEST * k && b - t >= SMALLEST * k)
            .then(|| (rect(l, t, r - l, b - t), Cut::Free(Rc::new(self.free.clone()))))
    }

    /// The selection as an independent picture, still editable.
    pub fn document(&self) -> Option<Document> {
        Some(self.document_of(self.sel?, &self.cut))
    }

    fn document_of(&self, r: Rect, cut: &Cut) -> Document {
        let mk = self.markup.borrow();
        let mut d = cut_out(&self.desk, r, cut);
        d.items = mk.items.iter().map(|i| Item { shape: i.shape.moved(-r.x, -r.y), ..i.clone() }).collect();
        d.unit = mk.look.unit;
        d
    }

    /// What was drawn and nobody has finished. Between two areas there is only the whole screen to show it on.
    pub fn unfinished(&self) -> Option<Taken> {
        if self.finished || self.markup.borrow().items.is_empty() {
            return None;
        }
        let ready = self.document().filter(|_| self.locked);
        let doc = ready.unwrap_or_else(|| self.document_of(self.desk.area(), &Cut::Rect));
        Some(Taken { doc, mode: self.mode, act: Act::Edit, path: None, framed: self.framed })
    }

    fn finish(&mut self, act: Act, host: &mut Host) {
        if self.finished {
            return;
        }
        self.markup.borrow_mut().finish_text();
        let (Some(doc), Some(r)) = (self.document(), self.sel) else { return };
        self.finished = true;
        if self.cut == Cut::Rect && self.mode != Mode::FullScreen {
            let (x, y) = self.desk.origin;
            self.shared.edit().state.last_region = Some([r.x as i32 + x, r.y as i32 + y, r.w as i32, r.h as i32]);
        }
        self.shared.remember(&mut self.markup.borrow_mut());
        let path = self.path.borrow_mut().take();
        self.shared.ask(Ask::Captured(Some(Box::new(Taken { doc, mode: self.mode, act, path, framed: self.framed }))));
        host.close();
    }

    fn cancel(&mut self, host: &mut Host) {
        if !std::mem::replace(&mut self.finished, true) {
            self.shared.remember(&mut self.markup.borrow_mut());
            self.shared.ask(Ask::Captured(None));
        }
        host.close();
    }

    /// Windows took the screen away. There is nobody to ask, so what was drawn goes on in the editor.
    fn interrupt(&mut self, host: &mut Host) {
        self.markup.borrow_mut().finish_text();
        let Some(t) = self.unfinished() else { return self.cancel(host) };
        self.finished = true;
        self.shared.remember(&mut self.markup.borrow_mut());
        self.shared.ask(Ask::Interrupted(Box::new(t)));
        host.close();
    }

    fn select(&mut self, r: Rect, cut: Cut, mods: Mods, host: &mut Host) {
        self.sel = Some(r);
        self.cut = cut;
        self.lock();
        if self.purpose == Purpose::Text {
            if self.markup.borrow().items.is_empty() {
                return self.finish(Act::Text, host);
            }
            // That would end the capture, and with it what was already drawn.
            self.purpose = Purpose::Capture;
            self.follow(host);
            return self.read(false);
        }
        let flow = self.shared.get().now.post_capture_workflow;
        match flow {
            _ if mods.ctrl => self.finish(Act::Copy, host),
            _ if mods.alt => {}
            Workflow::Annotate => {}
            Workflow::Copy => return self.finish(Act::Copy, host),
            Workflow::SaveAndCopy => return self.finish(Act::SaveAndCopy, host),
            Workflow::Editor => return self.finish(Act::Edit, host),
        }
        self.follow(host);
    }

    fn reselect(&mut self) {
        self.locked = false;
        self.sel = None;
        self.cut = Cut::Rect;
        self.free.clear();
        self.drag = None;
        self.found = None;
        if self.mode == Mode::FullScreen {
            self.mode = Mode::Region;
        }
        let mut m = self.markup.borrow_mut();
        m.finish_text();
        m.selected = None;
    }

    fn say(&mut self, s: String, ok: bool, host: &mut Host) {
        host.timer(NOTE, reading_time(&s));
        self.note = Some((s, ok));
    }

    /// The warning that something would be lost is on the screen.
    fn warned(&self) -> bool {
        matches!(self.note, Some((_, false)))
    }

    /// Gives the capture up, and tells whether it did. What was drawn, even if it is hidden now, is not lost at the first
    /// time: while the warning is there, the second one is on purpose.
    fn give_up(&mut self, host: &mut Host) -> bool {
        self.markup.borrow_mut().finish_text();
        let leave = self.warned() || self.markup.borrow().items.is_empty();
        if leave {
            self.cancel(host);
        } else {
            self.say(t(T::EscAgain).into(), false, host);
        }
        leave
    }

    /// Whoever goes on working changed their mind about leaving.
    fn go_on(&mut self) {
        if self.warned() {
            self.note = None;
        }
    }

    fn set_mode(&mut self, m: Mode, host: &mut Host) {
        self.purpose = Purpose::Capture;
        self.mode = m;
        self.drag = None;
        self.sel = None;
        if m == Mode::FullScreen {
            self.select(self.desk.area(), Cut::Rect, Mods::NONE, host);
        }
    }

    fn copy_color(&mut self, rgb: bool, host: &mut Host) {
        let c = self.desk.color_at(self.at);
        let s = if rgb { rgb_text(c) } else { c.to_hex() };
        let copy = s.clone();
        host.run(move |h| {
            output::copy_text(h, &copy);
        });
        self.say(tf(T::ColorCopied, &[("c", &s)]), true, host);
    }

    fn use_last_region(&mut self, host: &mut Host) -> bool {
        let Some([x, y, w, h]) = self.shared.get().state.last_region else { return false };
        let (ox, oy) = self.desk.origin;
        let r = rect((x - ox) as f32, (y - oy) as f32, w as f32, h as f32).intersect(self.desk.area());
        if r.w < SMALLEST || r.h < SMALLEST {
            return false;
        }
        self.mode = Mode::Region;
        self.select(r, Cut::Rect, self.mods, host);
        true
    }

    // ---- Mouse ---------------------------------------------------------------------------------------------------

    fn pointer(&mut self, ev: CanvasEvent, host: &mut Host) {
        self.over = ev.kind != PointerKind::Leave;
        if !self.over {
            return;
        }
        let area = self.desk.area();
        let k = host.scale;
        let p = pt((ev.pos.x * k).round().clamp(0.0, area.w - 1.0), (ev.pos.y * k).round().clamp(0.0, area.h - 1.0));
        let step = pt(p.x - self.at.x, p.y - self.at.y);
        self.at = p;
        self.mods = ev.mods;
        self.over_bar = false;
        if matches!(ev.kind, PointerKind::Down(Button::Left) | PointerKind::Double) {
            self.go_on();
        }
        if self.locked {
            return self.pointer_locked(ev.kind, p, ev.mods, host);
        }
        match ev.kind {
            PointerKind::Down(Button::Left) | PointerKind::Double => {
                if self.purpose == Purpose::Color {
                    self.copy_color(false, host);
                    return self.done_with_color(host);
                }
                self.drag = Some(match self.mode {
                    Mode::Freeform if self.purpose == Purpose::Capture => {
                        self.free = vec![p];
                        Drag::Free
                    }
                    _ => Drag::Select { from: p },
                });
            }
            PointerKind::Down(Button::Right) => {
                if self.purpose == Purpose::Color {
                    self.copy_color(true, host);
                    self.done_with_color(host);
                } else if self.drag.take().is_some() {
                    self.sel = None;
                    self.free.clear();
                } else {
                    self.give_up(host);
                }
            }
            PointerKind::Move => match &mut self.drag {
                Some(Drag::Free) => {
                    if self.free.last().is_none_or(|l| l.distance(p) >= 2.0) {
                        self.free.push(p);
                    }
                }
                Some(Drag::Select { from }) => {
                    if self.space {
                        *from = from.offset(step.x, step.y);
                    }
                    if self.space || self.sel.is_some() || p.distance(*from) >= CLICK * k {
                        self.sel = Some(span(*from, p, ev.mods.shift).intersect(area));
                    }
                }
                _ => {
                    let m = self.desk.monitor_at(p);
                    if m != self.monitor {
                        self.monitor = m;
                        self.follow(host);
                    }
                }
            },
            PointerKind::Up(Button::Left) => self.release(p, ev.mods, host),
            PointerKind::Wheel(d) => {
                let z = self.zoom as i32 - d.signum() as i32;
                self.zoom = z.clamp(0, ZOOMS.len() as i32 - 1) as usize;
            }
            _ => {}
        }
    }

    fn release(&mut self, _p: Point, mods: Mods, host: &mut Host) {
        match self.drag.take() {
            Some(Drag::Free) => {
                if let Some((r, cut)) = self.free_cut() {
                    self.select(r, cut, mods, host);
                }
                self.free.clear();
            }
            Some(Drag::Select { .. }) => {
                let k = self.scale();
                let drawn = self.sel.filter(|r| r.w >= SMALLEST * k && r.h >= SMALLEST * k);
                match (self.mode, drawn) {
                    (Mode::Circular, Some(r)) => self.select(r, Cut::Ellipse, mods, host),
                    (_, Some(r)) => self.select(r, Cut::Rect, mods, host),
                    (_, None) => {
                        self.sel = None;
                        if let Some((r, _)) = self.target() {
                            self.select(r, Cut::Rect, mods, host);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn done_with_color(&mut self, host: &mut Host) {
        self.finished = true;
        self.shared.ask(Ask::Captured(None));
        host.close();
    }

    /// The selection fills its monitor, so there is nowhere to move it.
    fn fills_monitor(&self) -> bool {
        let m = self.desk.monitor(self.monitor).area;
        self.sel.is_some_and(|r| r.w >= m.w - 2.0 && r.h >= m.h - 2.0)
    }

    fn handles(&self) -> Vec<(usize, Point)> {
        match (self.sel, &self.cut) {
            (_, Cut::Free(_)) | (None, _) => Vec::new(),
            (Some(r), _) => box_handles(r, 7.0 * self.scale()),
        }
    }

    fn handle_at(&self, p: Point) -> Option<usize> {
        let tol = 9.0 * self.scale();
        self.handles().into_iter().find(|(_, h)| h.distance(p) <= tol).map(|h| h.0)
    }

    fn pointer_locked(&mut self, kind: PointerKind, p: Point, mods: Mods, host: &mut Host) {
        let k = self.scale();
        let tol = 7.0 * k;
        let area = self.desk.area();
        let Some(sel) = self.sel else { return };
        match (&self.drag, kind) {
            (Some(Drag::Shift { from, orig, cut }), PointerKind::Move) => {
                let (dx, dy) = (p.x - from.x, p.y - from.y);
                let r = orig.offset(dx, dy).clamp_into(area);
                let cut = cut.clone();
                let (dx, dy) = (r.x - orig.x, r.y - orig.y);
                self.cut = match cut {
                    Cut::Free(v) => Cut::Free(Rc::new(v.iter().map(|q| q.offset(dx, dy)).collect())),
                    c => c,
                };
                self.sel = Some(r);
                return;
            }
            (Some(Drag::Resize { handle, from, orig }), PointerKind::Move) => {
                let r = resize_box(*orig, *handle, p.x - from.x, p.y - from.y, mods.shift).intersect(area).round();
                if r.w >= SMALLEST && r.h >= SMALLEST {
                    self.sel = Some(r);
                }
                return;
            }
            (Some(Drag::Shift { .. } | Drag::Resize { .. }), PointerKind::Up(_)) => {
                self.drag = None;
                self.settle(sel);
                self.follow(host);
                return;
            }
            _ => {}
        }
        let press = matches!(kind, PointerKind::Down(Button::Left) | PointerKind::Double);
        if press {
            self.found = None;
            let shift = Drag::Shift { from: p, orig: sel, cut: self.cut.clone() };
            if !self.markup.borrow().is_editing_text() {
                if mods.alt {
                    self.drag = Some(shift);
                    return;
                }
                let over_object = self.markup.borrow().selected.is_some() && self.markup.borrow().hit(p, tol).is_some();
                if !over_object && let Some(handle) = self.handle_at(p) {
                    self.drag = Some(Drag::Resize { handle, from: p, orig: sel });
                    return;
                }
            }
            let inside = sel.contains(p);
            let mut m = self.markup.borrow_mut();
            if !self.cut.shows(sel, p) && (inside || !m.items.is_empty()) && m.press_outside(p, tol) {
                return;
            }
            let used = (inside || m.hit(p, tol).is_some() || m.selected.is_some()) && m.pointer(kind, p, mods, tol);
            if used {
                return;
            }
            let empty = m.items.is_empty();
            drop(m);
            if inside && kind == PointerKind::Double {
                return self.finish(Act::Copy, host);
            }
            if inside && !(empty && self.fills_monitor()) {
                self.drag = Some(shift);
            } else if empty {
                // Nothing would be lost: start over from here.
                self.reselect();
                self.drag = Some(Drag::Select { from: p });
            }
            return;
        }
        match kind {
            PointerKind::Down(Button::Right) => {
                let mut m = self.markup.borrow_mut();
                if m.is_editing_text() || m.selected.is_some() {
                    m.finish_text();
                    m.selected = None;
                } else if m.items.is_empty() {
                    drop(m);
                    self.reselect();
                }
            }
            PointerKind::Wheel(d) => self.markup.borrow_mut().grow(d.signum()),
            _ => {
                self.markup.borrow_mut().pointer(kind, p, mods, tol);
            }
        }
    }

    // ---- Keyboard ------------------------------------------------------------------------------------------------

    fn key(&mut self, c: Chord, host: &mut Host) -> bool {
        let m = c.mods;
        let is = |k: u8| c.vk == k as u16;
        if self.locked {
            let h = host.hwnd;
            if self.markup.borrow_mut().key(c, &mut window::SystemClipboard(h)) {
                return true;
            }
        }
        if c.vk == vk::ESCAPE {
            if self.found.take().is_some() {
                return true;
            }
            if !self.locked && self.drag.take().is_some() {
                self.sel = None;
                self.free.clear();
                return true;
            }
            self.give_up(host);
            return true;
        }
        if self.locked {
            return self.key_locked(c, host);
        }
        if c.vk == vk::SPACE {
            self.space = true;
            return true;
        }
        let arrow = match c.vk {
            vk::LEFT => Some((-1, 0)),
            vk::RIGHT => Some((1, 0)),
            vk::UP => Some((0, -1)),
            vk::DOWN => Some((0, 1)),
            _ => None,
        };
        if let Some((dx, dy)) = arrow {
            // Moves the real pointer, one pixel at a time: precise and possible without a mouse.
            let n = if m.ctrl { 10 } else { 1 };
            host.run(move |_| nudge_pointer(dx * n, dy * n));
            return true;
        }
        if m != Mods::NONE {
            return false;
        }
        if c.vk == vk::RETURN {
            if self.purpose != Purpose::Color
                && let Some((r, _)) = self.target()
            {
                self.select(r, Cut::Rect, Mods::NONE, host);
            } else if self.purpose == Purpose::Color {
                self.copy_color(false, host);
                self.done_with_color(host);
            }
            return true;
        }
        if is(b'C') {
            self.copy_color(false, host);
            if self.purpose == Purpose::Color {
                self.done_with_color(host);
            }
            return true;
        }
        if is(b'L') || is(b'G') {
            let (name, on) = if is(b'L') {
                ("ShowMagnifierLoupe", &mut self.loupe)
            } else {
                ("ShowCrosshairGuides", &mut self.guides)
            };
            *on ^= !self.shared.get().policies.locks(name);
            return true;
        }
        if self.purpose == Purpose::Color {
            return false;
        }
        if is(b'R') {
            return self.use_last_region(host);
        }
        if is(b'O') {
            self.toggle_text();
            return true;
        }
        // Same numbers of 1.x.
        let modes = [Mode::Region, Mode::Circular, Mode::Freeform, Mode::Window, Mode::Monitor, Mode::FullScreen];
        if (b'1' as u16..=b'6' as u16).contains(&c.vk) {
            self.set_mode(modes[(c.vk - b'1' as u16) as usize], host);
            return true;
        }
        false
    }

    fn toggle_text(&mut self) {
        if !self.shared.get().now.disable_ocr {
            self.purpose = if self.purpose == Purpose::Text { Purpose::Capture } else { Purpose::Text };
            if self.purpose == Purpose::Text {
                self.mode = Mode::Region;
            }
        }
    }

    fn key_locked(&mut self, c: Chord, host: &mut Host) -> bool {
        let m = c.mods;
        let key = |k: u8| c.vk == k as u16;
        if m.ctrl && !m.alt && !m.win {
            if key(b'C') || c.vk == vk::INSERT {
                self.finish(Act::Copy, host);
            } else if key(b'S') {
                self.save(m.shift, host);
            } else if key(b'E') {
                self.finish(Act::Edit, host);
            } else if key(b'P') {
                self.pin(host);
            } else if key(b'R') {
                self.reselect();
            } else if !matches!(c.vk, vk::LEFT | vk::RIGHT | vk::UP | vk::DOWN) {
                return false;
            }
        }
        let step = if m.ctrl { 10.0 } else { 1.0 };
        let (dx, dy) = match c.vk {
            vk::LEFT => (-step, 0.0),
            vk::RIGHT => (step, 0.0),
            vk::UP => (0.0, -step),
            vk::DOWN => (0.0, step),
            _ => (0.0, 0.0),
        };
        if dx != 0.0 || dy != 0.0 {
            let (Some(r), area) = (self.sel, self.desk.area()) else { return true };
            if m.shift && !matches!(self.cut, Cut::Free(_)) {
                let n = rect(r.x, r.y, (r.w + dx).max(SMALLEST), (r.h + dy).max(SMALLEST));
                self.sel = Some(n.intersect(area));
            } else if !m.shift {
                let n = r.offset(dx, dy).clamp_into(area);
                if let Cut::Free(v) = &self.cut {
                    self.cut = Cut::Free(Rc::new(v.iter().map(|q| q.offset(n.x - r.x, n.y - r.y)).collect()));
                }
                self.sel = Some(n);
            }
            self.settle(self.sel.unwrap_or(r));
            self.follow(host);
            return true;
        }
        if m.ctrl || m.alt || m.win {
            return m.ctrl;
        }
        if c.vk == vk::RETURN {
            self.finish(Act::Copy, host);
        } else if key(b'O') {
            self.read(false);
        } else if key(b'Q') {
            self.read(true);
        } else {
            return false;
        }
        true
    }

    fn pin(&mut self, host: &mut Host) {
        if !self.shared.get().now.disable_pin_to_screen {
            self.finish(Act::Pin, host);
        }
    }

    fn save(&mut self, direct: bool, host: &mut Host) {
        if self.shared.get().now.disable_save_to_disk {
            return;
        }
        if direct {
            return self.finish(Act::Save, host);
        }
        self.markup.borrow_mut().finish_text();
        let (shared, slot) = (self.shared.clone(), self.path.clone());
        host.run(move |h| {
            if let Some(p) = output::ask_path(h, &shared) {
                *slot.borrow_mut() = Some(p);
                output::post_close(h);
            }
        });
    }

    fn read(&mut self, codes: bool) {
        let off = {
            let m = self.shared.get();
            if codes { m.now.disable_qr_scanner } else { m.now.disable_ocr }
        };
        if off || self.reading {
            return;
        }
        self.markup.borrow_mut().finish_text();
        if let Some(doc) = self.document() {
            self.reading = true;
            self.found = None;
            self.shared.ask(Ask::Read { codes, doc, window: self.id });
        }
    }

    // ---- Interface -----------------------------------------------------------------------------------------------

    /// Where a click would put the next number.
    fn next_number(&self) -> Option<Point> {
        let seen = self.locked && self.over && self.sel.is_some_and(|r| self.cut.shows(r, self.at));
        if !seen || self.mods.alt || self.drag.is_some() || self.handle_at(self.at).is_some() {
            return None;
        }
        self.markup.borrow().next_at(self.at, 7.0 * self.scale())
    }

    fn cursor(&self) -> Cursor {
        if !self.locked {
            return match self.mode {
                Mode::Window | Mode::Monitor if self.purpose == Purpose::Capture => Cursor::Arrow,
                _ => Cursor::Cross,
            };
        }
        match &self.drag {
            Some(Drag::Shift { .. }) => return Cursor::Move,
            Some(Drag::Resize { handle, .. }) => return resize_cursor(*handle),
            _ => {}
        }
        let m = self.markup.borrow();
        let tol = 7.0 * self.scale();
        let inside = self.sel.is_some_and(|r| r.contains(self.at));
        if self.mods.alt && inside {
            return Cursor::Move;
        }
        if !m.is_dragging()
            && !m.is_editing_text()
            && m.selected.is_none()
            && let Some(h) = self.handle_at(self.at)
        {
            return resize_cursor(h);
        }
        let own = m.cursor(self.at, tol);
        match own {
            Cursor::Arrow if inside && !self.fills_monitor() => Cursor::Move,
            Cursor::Arrow if m.items.is_empty() => Cursor::Cross,
            _ if !inside && m.selected.is_none() && m.hit(self.at, tol).is_none() => {
                if m.items.is_empty() {
                    Cursor::Cross
                } else {
                    Cursor::Arrow
                }
            }
            c => c,
        }
    }

    fn top_bar(&self) -> Node<Msg> {
        let th = &*self.theme;
        let m = self.screen();
        let text_mode = self.purpose == Purpose::Text;
        let has_last = self.shared.get().state.last_region.is_some();
        let ocr = !self.shared.get().now.disable_ocr;
        let order = [Mode::Region, Mode::Circular, Mode::Freeform, Mode::Window, Mode::Monitor, Mode::FullScreen];
        let mut bar = row().pad(7.0).gap(3.0);
        for (i, mode) in order.into_iter().enumerate() {
            let name = t(hub::mode_name(mode));
            let on = self.mode == mode && !text_mode;
            let c = if on { th.on_accent } else { th.text2 };
            let n = row()
                .h(TOOL)
                .pad_xy(if on { 13.0 } else { 9.0 }, 0.0)
                .gap(7.0)
                .main(Main::Center)
                .radius(9.0)
                .child(icon(mode_icon(mode), 17.0, c).hover_color(if on { th.on_accent } else { th.text }))
                .child_if(on, || text(name, 13.0, th.on_accent).weight(600).one_line())
                .on_click(Msg::Mode(mode))
                .no_focus()
                .tip(with_key(name, &(i + 1).to_string()))
                .label(name)
                .role(Role::Radio)
                .selected(on);
            bar = bar.child(if on {
                n.bg(th.accent_fill()).bg_states(Color::WHITE.with_alpha(0.08), Color::BLACK.with_alpha(0.1))
            } else {
                n.bg_states(th.text.with_alpha(0.09), th.text.with_alpha(0.15))
            });
        }
        bar = bar
            .child(tools::separator(th))
            .child_if(ocr, || tool(th, Icon::ScanText, &with_key(t(T::ReadText), "O"), text_mode, Msg::TextMode))
            .child_if(has_last, || tool(th, Icon::Repeat, &with_key(t(T::LastRegion), "R"), false, Msg::LastRegion))
            .child(tool(th, Icon::Timer, t(T::TrayDelayed), false, Msg::Delay).once())
            .child(tools::separator(th))
            .child(tool(th, Icon::X, &with_key(t(T::Cancel), "Esc"), false, Msg::GiveUp).once());
        let hint = t(match (self.purpose, self.mode) {
            (Purpose::Text, _) => T::OverlayText,
            (_, Mode::Window) => T::OverlayWindow,
            (_, Mode::Monitor) => T::OverlayMonitor,
            (_, Mode::Freeform) => T::OverlayFreeform,
            (_, Mode::Circular) => T::OverlayCircular,
            _ => T::OverlayRegion,
        });
        col()
            .offset(m.x, m.y + 24.0)
            .w(m.w)
            .cross(Cross::Center)
            .gap(10.0)
            .child(hud(th, bar, 16.0).key("modes").on_hover(Msg::OverBar).enter(-10.0))
            .child(pill(th, &format!("{hint}  ·  {}", t(T::EscCancels))).key("hint").enter(-6.0))
    }

    /// Corner of the toolbar and whether it is above the selection.
    fn toolbar_spot(&self, w: f32) -> Point {
        let (s, m) = (self.dip(self.sel.unwrap_or_default()), self.screen());
        let x = (s.right() - w)
            .max(s.x.min(m.right() - w - 12.0))
            .clamp(m.x + 12.0, (m.right() - w - 12.0).max(m.x + 12.0));
        let below = s.bottom() + 14.0;
        let y = if below + BAR_H <= m.bottom() - 12.0 {
            below
        } else if s.y - 14.0 - BAR_H >= m.y + 12.0 {
            s.y - 14.0 - BAR_H
        } else {
            // No room outside: over the bottom of the selection.
            s.bottom().min(m.bottom()) - BAR_H - 18.0
        };
        pt(x, y)
    }

    /// On a narrow monitor the main button is only an icon.
    fn main_button(&self) -> f32 {
        if self.screen().w < 860.0 { TOOL } else { 112.0 }
    }

    /// Place of the toolbar.
    fn bar(&self) -> Rect {
        let w = tools::palette_width() + tools::SEP + TOOL * 4.0 + self.main_button() + 16.0 + 24.0;
        let p = self.toolbar_spot(w);
        rect(p.x, p.y, w, BAR_H)
    }

    /// Actions of the selected object.
    fn object_bar(&self) -> Option<Node<Msg>> {
        let m = self.markup.borrow();
        let i = m.selected_item().filter(|_| !m.is_editing_text())?;
        Some(tools::object_bar(&self.theme, self.dip(m.bounds(i)), self.screen(), self.bar(), Msg::Edit))
    }

    fn toolbar(&self) -> Node<Msg> {
        let th = &*self.theme;
        let mk = self.markup.borrow();
        let s = self.shared.get().now.clone();
        let side = self.main_button();
        let compact = side == TOOL;
        let at = self.bar();
        let first = row()
            .fill_w()
            .gap(tools::GAP)
            .child(tools::palette(th, &mk, Msg::Edit))
            .child(tools::separator(th))
            .child(
                tool(th, Icon::Undo2, &with_key(t(T::Undo), "Ctrl+Z"), false, Msg::Edit(Edit::Undo))
                    .disabled(!mk.can_undo()),
            )
            .child(
                tool(th, Icon::Redo2, &with_key(t(T::Redo), "Ctrl+Y"), false, Msg::Edit(Edit::Redo))
                    .disabled(!mk.can_redo()),
            )
            .child(spacer())
            .child(tool(th, Icon::X, &with_key(t(T::Cancel), "Esc"), false, Msg::GiveUp).once())
            .child_if(!s.disable_save_to_disk, || {
                tool(th, Icon::Save, &with_key(t(T::SaveFile), "Ctrl+S"), false, Msg::Save)
            })
            .child(col().size(4.0, 1.0))
            .child(
                primary(th, if compact { "" } else { t(T::Copy) }, Some(Icon::Copy), Msg::Finish(Act::Copy))
                    .size(side, TOOL)
                    .no_focus()
                    .label(t(T::Copy))
                    .tip(with_key(t(T::Copy), "Enter")),
            );
        let r = self.sel.unwrap_or_default();
        let info = || {
            row()
                .gap(8.0)
                .pad_xy(8.0, 0.0)
                .child(icon(Icon::Move, 15.0, th.text3))
                .child(text(format!("{} × {} px", r.w as i32, r.h as i32), 12.5, th.text2).weight(550).one_line())
        };
        let second = row()
            .fill_w()
            .gap(tools::GAP)
            .child(if tools::has_style(&mk) { tools::style(th, &mk, Msg::Edit) } else { info() })
            .child(spacer())
            .child_if(!s.disable_ocr, || {
                tool(th, Icon::ScanText, &with_key(t(T::ReadText), "O"), false, Msg::Read(false))
            })
            .child_if(!s.disable_qr_scanner, || {
                tool(th, Icon::QrCode, &with_key(t(T::ReadCode), "Q"), false, Msg::Read(true))
            })
            .child_if(!s.disable_pin_to_screen, || {
                tool(th, Icon::Pin, &with_key(t(T::Pin), "Ctrl+P"), false, Msg::Finish(Act::Pin))
            })
            .child(tool(th, Icon::Frame, t(T::Frame), self.framed, Msg::Framed).role(Role::Toggle))
            .child(tool(th, Icon::PencilLine, &with_key(t(T::OpenEditor), "Ctrl+E"), false, Msg::Finish(Act::Edit)));
        hud(th, col().size(at.w, at.h).pad(8.0).gap(8.0).child(first).child(second), 16.0)
            .key("toolbar")
            .offset(at.x, at.y)
            .enter(if at.y > self.dip(r).bottom() { -8.0 } else { 8.0 })
    }

    fn found_panel(&self, f: &Found) -> Node<Msg> {
        let th = &*self.theme;
        let m = self.screen();
        let bar = self.bar();
        // Next to the toolbar, aligned with its right side.
        let above = bar.y - m.y > 320.0;
        let area = if above {
            rect(bar.x, m.y, bar.w, bar.y - m.y - 12.0)
        } else {
            rect(bar.x, bar.bottom() + 12.0, bar.w, m.bottom() - bar.bottom() - 24.0)
        };
        found_card(th, f, Msg::CloseFound, |s| {
            let s = s.to_owned();
            Msg::Note(s)
        })
        .place(1.0, if above { 1.0 } else { 0.0 })
        .in_area(area)
    }
}

trait InArea<M> {
    fn in_area(self, r: Rect) -> Node<M>;
}

impl<M> InArea<M> for Node<M> {
    /// Places the node inside an area of the overlay.
    fn in_area(self, r: Rect) -> Node<M> {
        stack().offset(r.x, r.y).size(r.w.max(1.0), r.h.max(1.0)).child(self)
    }
}

/// Result of the text or code reading. `link` makes the message that opens an address.
pub fn found_card<M: Message>(th: &Theme, f: &Found, close: M, link: impl Fn(&str) -> M) -> Node<M> {
    let (ok, title, body_text) = match &f.text {
        Ok(s) => (f.copied, f.title(), s.as_str()),
        Err(e) => (false, if f.codes { T::CodeFound } else { T::TextFound }, e.as_str()),
    };
    let address = f.text.as_ref().ok().filter(|_| f.codes).and_then(|s| web_address(s));
    let c = if ok { th.success } else { th.warning };
    hud(
        th,
        col()
            .w(440.0)
            .pad(16.0)
            .gap(10.0)
            .child(
                row()
                    .fill_w()
                    .gap(9.0)
                    .child(icon(if ok { Icon::CircleCheck } else { Icon::Info }, 18.0, c))
                    .child(text(t(title), 14.0, th.text).weight(620).one_line().fill_w())
                    .child(tool(th, Icon::X, t(T::Close), false, close).size(28.0, 28.0)),
            )
            .child(text(body_text, 13.0, th.text2).leading(1.4).max_lines(8))
            .child_opt(address.map(|a| {
                row()
                    .fill_w()
                    .main(Main::End)
                    .child(secondary(th, t(T::OpenAddress), Some(Icon::ExternalLink), link(a)).no_focus().once())
            })),
        16.0,
    )
    .key("found")
    .enter(8.0)
    .role(Role::Dialog)
    .label(t(title))
}

/// First line when it is a web address. Nothing else is ever opened from a code.
pub fn web_address(s: &str) -> Option<&str> {
    let l = s.lines().next()?.trim();
    let lower = l.to_ascii_lowercase();
    let ok = (lower.starts_with("https://") || lower.starts_with("http://"))
        && l.len() < 2048
        && !l.contains(|c: char| c.is_whitespace() || c.is_control());
    ok.then_some(l)
}

/// Floating panel of the overlay. It takes the mouse, so nothing is drawn behind it.
pub fn hud<M: Message>(th: &Theme, n: Node<M>, radius: f32) -> Node<M> {
    n.bg(th.raised).border(1.0, th.line_strong).radius(radius).shadow(th.shadow_big).block().cursor(Cursor::Arrow)
}

fn pill<M: Message>(th: &Theme, s: &str) -> Node<M> {
    row()
        .h(30.0)
        .pad_xy(14.0, 0.0)
        .radius(15.0)
        .bg(th.raised.with_alpha(0.94))
        .border(1.0, th.line_strong)
        .child(text(s, 12.5, th.text2).weight(500).one_line())
}

pub fn mode_icon(m: Mode) -> Icon {
    match m {
        Mode::Region => Icon::SquareDashed,
        Mode::Window => Icon::AppWindow,
        Mode::Monitor => Icon::Monitor,
        Mode::FullScreen => Icon::Expand,
        Mode::Freeform => Icon::Lasso,
        Mode::Circular => Icon::CircleDashed,
    }
}

pub fn rgb_text(c: Color) -> String {
    let b = |v: f32| (v * 255.0).round() as u8;
    format!("rgb({}, {}, {})", b(c.r), b(c.g), b(c.b))
}

/// Pixels between two points, both included.
fn span(a: Point, b: Point, square: bool) -> Rect {
    let r = drag_rect(a, b, square, false);
    rect(r.x, r.y, r.w + 1.0, r.h + 1.0)
}

/// Independent copy of a part of the desktop.
pub fn cut_out(desk: &Desktop, r: Rect, cut: &Cut) -> Document {
    let image = Image::new(desk.image.px().crop(r.x as i32, r.y as i32, r.w as i32, r.h as i32));
    let cut = match cut {
        Cut::Free(v) => Cut::Free(Rc::new(v.iter().map(|p| p.offset(-r.x, -r.y)).collect())),
        c => c.clone(),
    };
    Document { image, cut, items: Vec::new(), unit: desk.monitor(desk.monitor_of(r)).scale }
}

fn nudge_pointer(dx: i32, dy: i32) {
    let p = window::cursor_pos();
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetCursorPos(p.x + dx, p.y + dy);
    }
}

impl View for Overlay {
    type Msg = Msg;

    fn theme(&self) -> Rc<Theme> {
        self.theme.clone()
    }

    fn view(&mut self, info: &Info) -> Node<Msg> {
        let still = Still {
            desk: self.desk.clone(),
            theme: self.theme.clone(),
            markup: self.markup.clone(),
            sel: self.sel,
            cut: self.cut.clone(),
            locked: self.locked,
            target: if self.locked || self.sel.is_some() { None } else { self.target() },
            at: self.at,
            monitor: self.desk.monitor(self.monitor).area,
            scale: info.scale,
            loupe: (self.loupe && !self.locked && !self.over_bar && !matches!(self.mode, Mode::Monitor | Mode::Window))
                .then(|| ZOOMS[self.zoom]),
            guides: self.guides
                && !self.locked
                && !self.over_bar
                && self.drag.is_none()
                && matches!(self.mode, Mode::Region | Mode::Circular),
            veil: if self.purpose == Purpose::Color { 0.0 } else { 0.46 },
            circular: self.mode == Mode::Circular,
            free: if matches!(self.drag, Some(Drag::Free)) { self.free.clone() } else { Vec::new() },
            handles: if matches!(self.drag, Some(Drag::Shift { .. })) { Vec::new() } else { self.handles() },
            hint: self.purpose != Purpose::Color,
            next: self.next_number(),
        };
        let mut picture = canvas(move |p, _, s| still.paint(p, s)).fill().cursor(self.cursor());
        if let Kind::Canvas { pointer, .. } = &mut picture.kind {
            *pointer = Some(Rc::new(|e| Some(Msg::Pointer(e))));
        }
        let mut root = stack().fill().child(picture);
        if self.locked {
            if self.drag.is_none() && !self.markup.borrow().is_dragging() {
                root = root.child_opt(self.object_bar()).child(self.toolbar());
            }
        } else if self.drag.is_none() && self.purpose != Purpose::Color {
            root = root.child(self.top_bar());
        } else if self.purpose == Purpose::Color {
            let m = self.screen();
            root = root.child(
                col()
                    .offset(m.x, m.y + 24.0)
                    .w(m.w)
                    .cross(Cross::Center)
                    .child(pill(&self.theme, t(T::PickHint)).key("hint").enter(-6.0)),
            );
        }
        if let Some(f) = &self.found {
            root = root.child(self.found_panel(f));
        }
        if let Some((s, ok)) = &self.note {
            let m = self.screen();
            root = root.child(toast(&self.theme, s, *ok).place(0.5, 1.0).in_area(rect(m.x, m.y, m.w, m.h - 72.0)));
        }
        root
    }

    fn update(&mut self, msg: Msg, host: &mut Host) {
        if !matches!(msg, Msg::Pointer(_) | Msg::OverBar(_) | Msg::Delay | Msg::GiveUp | Msg::Note(_)) {
            self.go_on();
        }
        match msg {
            Msg::Pointer(e) => self.pointer(e, host),
            Msg::OverBar(on) => self.over_bar = on,
            Msg::Mode(m) => self.set_mode(m, host),
            Msg::TextMode => self.toggle_text(),
            Msg::LastRegion => {
                self.use_last_region(host);
            }
            Msg::Delay => {
                if self.give_up(host) {
                    self.shared.send(Cmd::CaptureDelayed);
                }
            }
            Msg::Edit(e) => tools::apply(&mut self.markup.borrow_mut(), e),
            Msg::Framed => self.framed = !self.framed,
            Msg::Finish(a) => self.finish(a, host),
            Msg::Save => self.save(false, host),
            Msg::Read(codes) => self.read(codes),
            Msg::GiveUp => {
                self.give_up(host);
            }
            Msg::Interrupt => self.interrupt(host),
            Msg::Found(f) => {
                self.reading = false;
                self.found = Some(f);
            }
            Msg::CloseFound => self.found = None,
            Msg::Note(link) => {
                if self.give_up(host) {
                    self.shared.send(Cmd::Link(link));
                }
            }
        }
    }

    fn caret(&self) -> Option<Rect> {
        self.markup.borrow().caret_box().map(|r| self.dip(r))
    }

    fn event(&mut self, ev: Event, host: &mut Host) -> bool {
        match ev {
            Event::Shown => {
                self.follow(host);
                true
            }
            // Holding the key down is not pressing it again.
            Event::Key { chord, repeat: true } if chord.vk == vk::ESCAPE => true,
            Event::Key { chord, .. } => {
                self.mods = chord.mods;
                if chord.vk != vk::ESCAPE {
                    self.go_on();
                }
                self.key(chord, host)
            }
            Event::KeyUp(vk::SPACE) => {
                self.space = false;
                true
            }
            Event::Text(s) => self.locked && self.markup.borrow_mut().typed(&s),
            Event::Timer(NOTE) => {
                host.kill_timer(NOTE);
                self.note = None;
                true
            }
            Event::CaptureLost => {
                self.markup.borrow_mut().cancel_drag();
                self.drag = None;
                if !self.locked {
                    self.sel = None;
                }
                true
            }
            Event::Close => {
                if self.path.borrow().is_some() {
                    self.finish(Act::Save, host);
                } else {
                    self.give_up(host);
                }
                true
            }
            _ => false,
        }
    }
}

/// What the picture needs to be painted.
struct Still {
    desk: Rc<Desktop>,
    theme: Rc<Theme>,
    markup: Rc<RefCell<Markup>>,
    sel: Option<Rect>,
    cut: Cut,
    locked: bool,
    target: Option<(Rect, String)>,
    at: Point,
    monitor: Rect,
    scale: f32,
    loupe: Option<f32>,
    guides: bool,
    veil: f32,
    circular: bool,
    free: Vec<Point>,
    handles: Vec<(usize, Point)>,
    hint: bool,
    next: Option<Point>,
}

impl Still {
    fn dip(&self, r: Rect) -> Rect {
        let k = self.scale;
        rect(r.x / k, r.y / k, r.w / k, r.h / k)
    }

    fn paint(&self, p: &mut Painter<'_>, s: NodeState) {
        p.again = self.markup.borrow().advance(s);
        let (area, veil) = (self.desk.area(), Color::rgba(0x05060A, self.veil));
        let accent = self.theme.accent_text;
        let line = 1.0 / self.scale;
        p.scaled(line, 0.0, 0.0, |p| {
            p.image(&self.desk.image, area, None, false);
            let mk = self.markup.borrow();
            let drawn = self.locked && !mk.items.is_empty();
            if let (true, Some(r)) = (drawn, self.sel) {
                mk.paint(p, r, &self.desk.image);
            }
            if self.veil > 0.0 {
                let hole = match (self.sel, &self.cut, &self.target) {
                    (Some(r), Cut::Free(v), _) if self.locked => (r.w > 0.0).then(|| Hole::Polygon(v.to_vec())),
                    (Some(r), Cut::Ellipse, _) => Some(Hole::Ellipse(r)),
                    (Some(r), ..) if self.circular && !self.locked => Some(Hole::Ellipse(r)),
                    (Some(r), ..) => Some(Hole::Rect(r, 0.0)),
                    (None, _, Some((r, _))) => Some(Hole::Rect(*r, 0.0)),
                    (None, ..) if self.free.len() > 2 => Some(Hole::Polygon(self.free.clone())),
                    _ => None,
                };
                p.clip_outside(area, hole.as_slice(), |p| {
                    // Annotations end where the capture ends.
                    if drawn {
                        p.image(&self.desk.image, area, None, false);
                    }
                    p.fill_rect(area, veil);
                });
            }
            if self.locked {
                mk.paint_selection(p, self.scale, accent);
            }
            if let Some(at) = self.next {
                mk.paint_next(p, at);
            }
        });
        if let Some((r, title)) = &self.target {
            let q = self.dip(*r).inflate(-1.0);
            p.stroke_round(q, 3.0, 2.0, accent);
            let size = format!("{} × {}", r.w as i32, r.h as i32);
            let label = if title.is_empty() { size } else { format!("{}  ·  {size}", shorten(title, 48)) };
            self.badge(p, q.inflate(1.0), &label);
        }
        if self.free.len() > 1 {
            let pts: Vec<Point> = self.free.iter().map(|q| pt(q.x / self.scale, q.y / self.scale)).collect();
            p.polyline(&pts, false, 2.0, accent);
        }
        if let Some(r) = self.sel {
            let q = self.dip(r);
            let edge = q.inflate(line * 0.5);
            let shade = Color::rgba(0x05060A, 0.4);
            match &self.cut {
                Cut::Free(v) if self.locked => {
                    let pts: Vec<Point> = v.iter().map(|q| pt(q.x / self.scale, q.y / self.scale)).collect();
                    p.polyline(&pts, true, 1.6, accent);
                }
                _ if self.circular || self.cut == Cut::Ellipse => {
                    p.stroke_ellipse(edge.inflate(1.0), 1.0, shade);
                    p.stroke_ellipse(edge, 1.6, accent);
                }
                _ => {
                    p.stroke_round(edge.inflate(1.0), 0.0, 1.0, shade);
                    p.stroke_round(edge, 0.0, 1.4, accent);
                }
            }
            if self.locked {
                for (_, h) in &self.handles {
                    markup::paint_handle(p, pt(h.x / self.scale, h.y / self.scale), 1.0, accent);
                }
            }
            self.badge(p, q, &format!("{} × {}", r.w as i32, r.h as i32));
        }
        let at = pt((self.at.x + 0.5) / self.scale, (self.at.y + 0.5) / self.scale);
        if self.guides {
            let m = self.dip(self.monitor);
            let c = Color::WHITE.with_alpha(0.42);
            let dark = Color::rgba(0x05060A, 0.3);
            for (a, b, off) in [
                (pt(m.x, at.y), pt(m.right(), at.y), pt(0.0, line)),
                (pt(at.x, m.y), pt(at.x, m.bottom()), pt(line, 0.0)),
            ] {
                p.hairline(a.offset(off.x, off.y), b.offset(off.x, off.y), line, dark);
                p.hairline(a, b, line, c);
            }
        }
        if let Some(n) = self.loupe {
            self.paint_loupe(p, at, n);
        }
    }

    fn badge(&self, p: &mut Painter<'_>, near: Rect, s: &str) {
        let m = self.dip(self.monitor);
        let style = TextStyle { max_lines: 1, ..TextStyle::new(12.0, 600) };
        let b = p.block(s, &style, 420.0);
        let (w, h) = (b.size.w + 18.0, 24.0);
        let mut y = near.y - h - 8.0;
        if y < m.y + 4.0 {
            y = near.y.max(m.y) + 8.0;
        }
        let x = (near.x.max(m.x) + if y > near.y { 8.0 } else { 0.0 }).min(m.right() - w - 8.0);
        let q = rect(x, y, w, h);
        p.fill_round(q, 7.0, self.theme.raised.with_alpha(0.95));
        p.stroke_round(q, 7.0, 1.0, self.theme.line_strong);
        p.text_block(&b, pt(q.x + 9.0, q.y + (h - b.size.h) / 2.0), self.theme.text);
    }

    fn paint_loupe(&self, p: &mut Painter<'_>, at: Point, n: f32) {
        const SIDE: f32 = 136.0;
        let th = &self.theme;
        let foot = if self.hint { 62.0 } else { 46.0 };
        let (w, h) = (SIDE + 12.0, SIDE + 12.0 + foot);
        let m = self.dip(self.monitor);
        let x = if at.x + 24.0 + w > m.right() - 8.0 { at.x - 24.0 - w } else { at.x + 24.0 };
        let y = if at.y + 24.0 + h > m.bottom() - 8.0 { at.y - 24.0 - h } else { at.y + 24.0 };
        let card = rect(x, y, w, h);
        p.shadow(card, 16.0, th.shadow_big);
        p.fill_round(card, 16.0, th.raised);
        let view = rect(x + 6.0, y + 6.0, SIDE, SIDE);
        let cell = SIDE / n;
        let half = ((n - 1.0) / 2.0).floor();
        let from = pt(self.at.x - half, self.at.y - half);
        p.clip_round(view, 11.0, |p| {
            p.fill_rect(view, Color::BLACK);
            // Near the borders of the desktop only part of the square exists.
            let src = rect(from.x, from.y, n, n).intersect(self.desk.area());
            let dst =
                rect(view.x + (src.x - from.x) * cell, view.y + (src.y - from.y) * cell, src.w * cell, src.h * cell);
            p.image(&self.desk.image, dst, Some(src), false);
            if cell > 6.0 {
                let c = Color::rgba(0x808080, 0.22);
                for i in 1..n as i32 {
                    let d = i as f32 * cell;
                    p.fill_rect(rect(view.x + d, view.y, 1.0 / self.scale, SIDE), c);
                    p.fill_rect(rect(view.x, view.y + d, SIDE, 1.0 / self.scale), c);
                }
            }
            let mid = rect(view.x + half * cell, view.y + half * cell, cell, cell);
            p.stroke_round(mid.inflate(1.5), 2.0, 1.0, Color::rgba(0x000000, 0.75));
            p.stroke_round(mid.inflate(0.5), 1.5, 1.5, Color::WHITE);
        });
        p.stroke_round(view, 11.0, 1.0, th.line_strong);
        p.stroke_round(card, 16.0, 1.0, th.line_strong);
        let c = self.desk.color_at(self.at);
        let y = view.bottom() + 9.0;
        p.fill_round(rect(x + 12.0, y + 1.0, 26.0, 26.0), 7.0, c);
        p.stroke_round(rect(x + 12.0, y + 1.0, 26.0, 26.0), 7.0, 1.0, th.line_strong);
        let hex = TextStyle { max_lines: 1, face: Face::Mono, ..TextStyle::new(13.0, 600) };
        let tiny = TextStyle { max_lines: 1, ..TextStyle::new(11.0, 450) };
        p.text(&c.to_hex(), &hex, rect(x + 46.0, y - 1.0, w - 52.0, 16.0), th.text);
        let (ox, oy) = self.desk.origin;
        let pos = format!("{}, {}", self.at.x as i32 + ox, self.at.y as i32 + oy);
        p.text(&pos, &tiny, rect(x + 46.0, y + 14.0, w - 52.0, 15.0), th.text2);
        if self.hint {
            let s = TextStyle { align: Align::Center, ..tiny };
            p.text(t(T::KeyC), &s, rect(x + 6.0, y + 32.0, w - 12.0, 16.0), th.text3);
        }
    }
}

fn shorten(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(n - 1).collect::<String>().trim_end())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drag_includes_both_ends() {
        assert_eq!(span(pt(0.0, 0.0), pt(1919.0, 1079.0), false), rect(0.0, 0.0, 1920.0, 1080.0));
        assert_eq!(span(pt(10.0, 10.0), pt(5.0, 30.0), true), rect(-10.0, 10.0, 21.0, 21.0));
    }

    #[test]
    fn only_web_addresses_are_offered() {
        assert_eq!(web_address("https://jornada365.cloud/x?a=1\noutro"), Some("https://jornada365.cloud/x?a=1"));
        for s in ["file:///c:/windows/system32/calc.exe", "ms-settings:", "javascript:alert(1)", "https://a b", "texto"]
        {
            assert!(web_address(s).is_none(), "{s}");
        }
    }
}
