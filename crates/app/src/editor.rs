//! Studio: room to draw on a capture, crop it and present it over a background.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use atlas_core::settings::{Backdrop, Settings};
use atlas_ui::node::Kind;
use atlas_ui::*;

use crate::markup::{self, Item, Markup, box_handles, resize_box, resize_cursor};
use crate::model::{Act, Ask, Cmd, Shared};
use crate::output;
use crate::overlay::{Found, found_card, hud};
use crate::render::{self, Cut, Document, Finish, FrameStyle, Outside, Scene, sheet};
use crate::strings::{T, t, tf};
use crate::tools::{self, Edit, TOOL, labelled, option, tool, with_key};
use crate::widgets::*;

#[derive(Clone, Debug)]
pub enum Msg {
    Pointer(CanvasEvent),
    Edit(Edit),
    Backdrop(Backdrop),
    Margin(f32),
    Corners(f32),
    Shadow,
    Bar,
    Signed,
    Crop,
    ApplyCrop,
    CancelCrop,
    Zoom(f32),
    Fit,
    Act(Act),
    Save,
    Read(bool),
    Found(Found),
    CloseFound,
    Link(String),
    /// The picture was copied or saved, or could not be, and what there is to say about it.
    Told(Option<String>, bool),
    Leave(bool),
    Stay,
    Minimize,
    Maximize,
    Close,
}

/// Panel on the right and title on top, with the line that separates each from the picture.
pub const PANEL: f32 = 292.0;
const HEADER: f32 = 46.0;
/// Space of the floating bars over the picture.
const TOP: f32 = 76.0;
const BOTTOM: f32 = 64.0;
const NOTE: u32 = 1;
const SAVE: u32 = 2;

#[derive(Clone, Copy, Debug)]
enum CropDrag {
    Handle(usize, Point, Rect),
    Move(Point, Rect),
    New(Point),
}

/// What is on the table: a picture and what was drawn over it.
type State = (Document, Markup);

/// What decides whether there is something to lose.
type Stamp = (u64, Vec<Item>, FrameStyle, bool);

pub struct Editor {
    shared: Shared,
    pub id: u64,
    /// Picture being edited. Its annotations live in `markup`.
    pub doc: Document,
    pub markup: Rc<RefCell<Markup>>,
    /// States before each crop, with their own history.
    past: Vec<State>,
    /// States after each crop that was undone. They are good while nothing else changes in the one before it.
    ahead: Vec<(u64, State)>,
    pub frame: FrameStyle,
    signed: bool,
    /// DIP per pixel. Nothing means that the picture fits in the window.
    zoom: Option<f32>,
    pan: Point,
    size: Size,
    scale: f32,
    at: Point,
    /// The pointer is over the picture and its table, not over a panel.
    over: bool,
    mods: Mods,
    space: bool,
    panning: Option<Point>,
    pub crop: Option<Rect>,
    crop_drag: Option<CropDrag>,
    reading: bool,
    found: Option<Found>,
    note: Option<(String, bool)>,
    asking: bool,
    /// The last that is known to be somewhere else.
    kept: Stamp,
    /// The last that somebody asked to copy or save, and how many answers are still to come.
    sent: Option<Stamp>,
    answers: u32,
    /// The person wants to close, and that depends on an answer.
    leaving: bool,
    path: Rc<RefCell<Option<PathBuf>>>,
}

impl Editor {
    pub fn new(shared: Shared, id: u64, doc: Document, framed: bool) -> Editor {
        let (now, mut mk) = {
            let m = shared.get();
            (m.now.clone(), Markup::from_model(&m, doc.unit))
        };
        mk.load(doc.items.clone());
        let base = Finish::from(&now, true).frame.unwrap();
        let on = framed || now.beauty_frame_by_default || now.default_studio_backdrop != Backdrop::None;
        let frame = if on { base } else { FrameStyle { backdrop: Backdrop::None, ..base } };
        let mut e = Editor {
            shared,
            id,
            doc,
            markup: Rc::new(RefCell::new(mk)),
            past: Vec::new(),
            ahead: Vec::new(),
            frame,
            signed: now.enable_watermark,
            zoom: None,
            pan: pt(0.0, 0.0),
            size: size(1180.0, 760.0),
            scale: 1.0,
            at: pt(0.0, 0.0),
            over: false,
            mods: Mods::NONE,
            space: false,
            panning: None,
            crop: None,
            crop_drag: None,
            reading: false,
            found: None,
            note: None,
            asking: false,
            kept: (0, Vec::new(), frame, false),
            sent: None,
            answers: 0,
            leaving: false,
            path: Rc::new(RefCell::new(None)),
        };
        e.kept = e.stamp();
        e
    }

    /// What is in it was not copied, saved nor kept anywhere yet: closing it asks first.
    pub fn unsaved(mut self) -> Editor {
        self.forget();
        self
    }

    /// What is in it is being copied or saved, and until then it is nowhere else.
    pub fn on_its_way(mut self) -> Editor {
        self.expect();
        self.unsaved()
    }

    fn forget(&mut self) {
        self.kept = (0, Vec::new(), self.frame, self.signed);
    }

    fn expect(&mut self) {
        self.sent = Some(self.stamp());
        self.answers += 1;
    }

    /// The answer about something that was asked for: with a single failure, what is here may be nowhere else.
    fn told(&mut self, ok: bool, host: &mut Host) {
        self.answers = self.answers.saturating_sub(1);
        if !ok {
            self.sent = None;
            self.forget();
        }
        if self.answers == 0
            && let Some(s) = self.sent.take()
        {
            self.kept = s;
        }
        if std::mem::take(&mut self.leaving) || self.asking {
            self.leave(host);
        }
    }

    fn stamp(&self) -> Stamp {
        (self.doc.image.id(), self.markup.borrow().items.clone(), self.frame, self.signed)
    }

    /// There are changes that were neither copied nor saved.
    pub fn is_dirty(&self) -> bool {
        self.stamp() != self.kept
    }

    fn frame(&self) -> Option<FrameStyle> {
        // The crop is made over the bare picture.
        (self.frame.backdrop != Backdrop::None && self.crop.is_none()).then_some(self.frame)
    }

    fn canvas_size(&self) -> Size {
        size((self.size.w - PANEL).max(100.0), (self.size.h - HEADER).max(100.0))
    }

    /// Scale (DIP per pixel) and corner of the picture inside the canvas.
    fn place(&self) -> (f32, Point) {
        let (k, at) = self.exact_place();
        // On whole pixels the picture is as sharp as the original.
        let snap = |v: f32| (v * self.scale).round() / self.scale;
        (k, pt(snap(at.x), snap(at.y)))
    }

    fn exact_place(&self) -> (f32, Point) {
        let c = self.canvas_size();
        let s = sheet(self.doc.image.size(), self.frame().as_ref(), self.doc.unit).size;
        let room = rect(28.0, TOP, (c.w - 56.0).max(40.0), (c.h - TOP - BOTTOM).max(40.0));
        let fit = (room.w / s.w).min(room.h / s.h).min(1.0 / self.scale).max(0.01);
        let k = self.zoom.unwrap_or(fit);
        (k, pt(room.center().x + self.pan.x - s.w * k / 2.0, room.center().y + self.pan.y - s.h * k / 2.0))
    }

    fn content_origin(&self) -> Point {
        sheet(self.doc.image.size(), self.frame().as_ref(), self.doc.unit).content.origin()
    }

    /// Canvas (DIP) to pixels of the picture.
    fn to_picture(&self, p: Point) -> Point {
        let (k, at) = self.place();
        let o = self.content_origin();
        pt((p.x - at.x) / k - o.x, (p.y - at.y) / k - o.y)
    }

    /// Where a pixel of the picture is in the window.
    pub fn on_screen(&self, p: Point) -> Point {
        let (k, at) = self.place();
        let o = self.content_origin();
        pt(at.x + (o.x + p.x) * k, HEADER + at.y + (o.y + p.y) * k)
    }

    fn zoom_to(&mut self, k: f32, anchor: Point) {
        // Without rounding, which would add up over many steps of the wheel.
        let (old, at) = self.exact_place();
        let k = k.clamp(0.04 / self.scale, 16.0 / self.scale);
        let q = pt((anchor.x - at.x) / old, (anchor.y - at.y) / old);
        self.zoom = Some(k);
        let (_, now) = self.exact_place();
        self.pan = self.pan.offset(anchor.x - q.x * k - now.x, anchor.y - q.y * k - now.y);
        self.keep_in_sight();
    }

    /// At least a part of the picture is always visible.
    fn keep_in_sight(&mut self) {
        let c = self.canvas_size();
        let s = sheet(self.doc.image.size(), self.frame().as_ref(), self.doc.unit).size;
        let (k, _) = self.place();
        let (lx, ly) = (((s.w * k + c.w) / 2.0 - 80.0).max(0.0), ((s.h * k + c.h) / 2.0 - 80.0).max(0.0));
        self.pan = pt(self.pan.x.clamp(-lx, lx), self.pan.y.clamp(-ly, ly));
    }

    fn fit(&mut self) {
        self.zoom = None;
        self.pan = pt(0.0, 0.0);
    }

    fn middle(&self) -> Point {
        let c = self.canvas_size();
        pt(c.w / 2.0, (c.h + TOP - BOTTOM) / 2.0)
    }

    pub fn undo(&mut self) {
        self.markup.borrow_mut().finish_text();
        if self.markup.borrow().can_undo() {
            self.markup.borrow_mut().undo();
        } else if let Some(before) = self.past.pop() {
            let after = self.swap(before);
            self.ahead.push((self.markup.borrow().changes, after));
        }
    }

    fn can_undo(&self) -> bool {
        self.markup.borrow().can_undo() || !self.past.is_empty()
    }

    pub fn redo(&mut self) {
        self.markup.borrow_mut().finish_text();
        if self.markup.borrow().can_redo() {
            self.markup.borrow_mut().redo();
        } else if self.can_redo()
            && let Some((_, after)) = self.ahead.pop()
        {
            let before = self.swap(after);
            self.past.push(before);
        }
    }

    fn can_redo(&self) -> bool {
        let m = self.markup.borrow();
        m.can_redo() || self.ahead.last().is_some_and(|a| a.0 == m.changes)
    }

    fn swap(&mut self, (doc, mut m): State) -> State {
        m.take_over(&self.markup.borrow());
        self.fit();
        (std::mem::replace(&mut self.doc, doc), self.markup.replace(m))
    }

    /// Whether what is at this point of the picture can be seen.
    fn shows(&self, p: Point) -> bool {
        let s = self.doc.image.size();
        self.doc.cut.shows(rect(0.0, 0.0, s.w, s.h), p)
    }

    fn start_crop(&mut self) {
        let mut m = self.markup.borrow_mut();
        m.finish_text();
        m.selected = None;
        drop(m);
        let s = self.doc.image.size();
        self.crop = Some(rect(0.0, 0.0, s.w, s.h));
        self.found = None;
        self.fit();
    }

    pub fn apply_crop(&mut self) {
        let Some(r) = self.crop.take() else { return };
        self.crop_drag = None;
        self.fit();
        let r = r.round();
        let s = self.doc.image.size();
        if r.w < 1.0 || r.h < 1.0 || r == rect(0.0, 0.0, s.w, s.h) {
            return;
        }
        let items: Vec<Item> = {
            let m = self.markup.borrow();
            m.items.iter().map(|i| Item { shape: i.shape.moved(-r.x, -r.y), ..i.clone() }).collect()
        };
        self.markup.borrow_mut().changed();
        let fresh = self.markup.borrow().continued(items);
        let image = Image::new(self.doc.image.px().crop(r.x as i32, r.y as i32, r.w as i32, r.h as i32));
        let cut = match &self.doc.cut {
            Cut::Free(v) => Cut::Free(Rc::new(v.iter().map(|p| p.offset(-r.x, -r.y)).collect())),
            // Part of a circle is not a circle: from here on its corners are real transparent pixels.
            Cut::Ellipse | Cut::Rect => Cut::Rect,
        };
        let image = if self.doc.cut == Cut::Ellipse { self.round_pixels(r).unwrap_or(image) } else { image };
        let before = self.swap((Document { image, cut, items: Vec::new(), unit: self.doc.unit }, fresh));
        self.past.push(before);
        self.ahead.clear();
    }

    /// Pixels of a circular capture, already without what is outside the circle.
    fn round_pixels(&self, r: Rect) -> Option<Image> {
        let bare = Document { items: Vec::new(), ..self.doc.clone() };
        let px = render::flatten(&bare, &self.shared.get().now, &Finish::nothing()).ok()?;
        Some(Image::new(px.crop(r.x as i32, r.y as i32, r.w as i32, r.h as i32)))
    }

    /// The company decided whether captures have the watermark.
    fn mark_is_decided(&self) -> bool {
        self.shared.get().policies.locks("EnforceWatermark")
    }

    fn is_signed(&self) -> bool {
        if self.mark_is_decided() { self.shared.get().now.enable_watermark } else { self.signed }
    }

    /// Text of the watermark, when the picture has it.
    fn mark(&self) -> Option<String> {
        render::watermark(&Settings { enable_watermark: self.is_signed(), ..self.shared.get().now.clone() })
    }

    /// The picture as it will be exported.
    pub fn finished(&self) -> windows::core::Result<Pixels> {
        self.flat(self.mark())
    }

    /// The same without the watermark, when it has one: another edition begins with this one.
    pub fn bare(&self) -> Option<Pixels> {
        self.mark().and_then(|_| self.flat(None).ok())
    }

    fn flat(&self, watermark: Option<String>) -> windows::core::Result<Pixels> {
        let now = self.shared.get().now.clone();
        let doc = Document { items: self.markup.borrow().items.clone(), ..self.doc.clone() };
        render::flatten(&doc, &now, &Finish { frame: self.frame(), watermark })
    }

    fn export(&mut self, act: Act, path: Option<PathBuf>, host: &mut Host) -> bool {
        self.markup.borrow_mut().finish_text();
        match self.finished() {
            Ok(px) => {
                self.shared.remember(&mut self.markup.borrow_mut());
                self.shared.ask(Ask::Edited { window: self.id, act, px, bare: self.bare(), path });
                // A picture that is only on the screen goes away with a click.
                if act != Act::Pin {
                    self.expect();
                }
                // It is already among the recent captures.
                if self.shared.get().now.max_history_items > 0 {
                    self.kept = self.stamp();
                }
                true
            }
            Err(e) => {
                self.say(tf(T::SaveFailed, &[("why", &e.message())]), false, host);
                false
            }
        }
    }

    fn save(&mut self, host: &mut Host) {
        if self.shared.get().now.disable_save_to_disk {
            return;
        }
        self.markup.borrow_mut().finish_text();
        let (shared, slot) = (self.shared.clone(), self.path.clone());
        host.run(move |h| {
            if let Some(p) = output::ask_path(h, &shared) {
                *slot.borrow_mut() = Some(p);
                output::ring(h, SAVE);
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
        self.reading = true;
        self.found = None;
        self.markup.borrow_mut().finish_text();
        let doc = Document { items: self.markup.borrow().items.clone(), ..self.doc.clone() };
        self.shared.ask(Ask::Read { codes, doc, window: self.id });
    }

    fn say(&mut self, s: String, ok: bool, host: &mut Host) {
        host.timer(NOTE, reading_time(&s));
        self.note = Some((s, ok));
    }

    fn leave(&mut self, host: &mut Host) {
        if !self.is_dirty() {
            return self.close(host);
        }
        // The answer may take long, and whoever insists decides without it.
        self.leaving = !self.leaving && self.sent.as_ref() == Some(&self.stamp());
        self.asking = !self.leaving;
    }

    fn close(&mut self, host: &mut Host) {
        self.shared.remember(&mut self.markup.borrow_mut());
        host.close();
    }

    // ---- Input ---------------------------------------------------------------------------------------------------

    fn pointer(&mut self, ev: CanvasEvent) {
        self.over = ev.kind != PointerKind::Leave;
        if !self.over {
            return;
        }
        let moved = pt(ev.pos.x - self.at.x, ev.pos.y - self.at.y);
        self.at = ev.pos;
        self.mods = ev.mods;
        if self.panning.is_some() {
            match ev.kind {
                PointerKind::Move => {
                    if self.zoom.is_none() {
                        self.zoom = Some(self.place().0);
                    }
                    self.pan = self.pan.offset(moved.x, moved.y);
                    self.keep_in_sight();
                }
                PointerKind::Up(_) => self.panning = None,
                _ => {}
            }
            return;
        }
        match ev.kind {
            PointerKind::Down(Button::Middle) => {
                self.panning = Some(ev.pos);
                return;
            }
            PointerKind::Down(Button::Left) if self.space => {
                self.panning = Some(ev.pos);
                return;
            }
            PointerKind::Wheel(d) => {
                if ev.mods.ctrl {
                    let k = self.place().0 * 1.12f32.powf(d);
                    self.zoom_to(k, ev.pos);
                } else {
                    if self.zoom.is_none() {
                        self.zoom = Some(self.place().0);
                    }
                    let (dx, dy) = if ev.mods.shift { (d * 70.0, 0.0) } else { (0.0, d * 70.0) };
                    self.pan = self.pan.offset(dx, dy);
                    self.keep_in_sight();
                }
                return;
            }
            _ => {}
        }
        let p = self.to_picture(ev.pos);
        let tol = 7.0 / self.place().0;
        if self.crop.is_some() {
            return self.crop_pointer(ev.kind, p, tol, ev.mods);
        }
        let seen = self.shows(p);
        let mut m = self.markup.borrow_mut();
        match ev.kind {
            PointerKind::Down(Button::Right) => {
                m.finish_text();
                m.selected = None;
            }
            PointerKind::Down(_) | PointerKind::Double => {
                self.found = None;
                if seen || !m.press_outside(p, tol) {
                    m.pointer(ev.kind, p, ev.mods, tol);
                }
            }
            k => {
                m.pointer(k, p, ev.mods, tol);
            }
        }
    }

    fn crop_pointer(&mut self, kind: PointerKind, p: Point, tol: f32, mods: Mods) {
        let Some(r) = self.crop else { return };
        let s = self.doc.image.size();
        let all = rect(0.0, 0.0, s.w, s.h);
        match (kind, self.crop_drag) {
            (PointerKind::Double, _) if r.contains(p) => self.apply_crop(),
            (PointerKind::Down(Button::Left) | PointerKind::Double, _) => {
                let handle = box_handles(r, tol).into_iter().find(|(_, h)| h.distance(p) <= tol * 1.6);
                self.crop_drag = Some(match handle {
                    Some((i, _)) => CropDrag::Handle(i, p, r),
                    None if r.contains(p) && r != all => CropDrag::Move(p, r),
                    None => CropDrag::New(pt(p.x.clamp(0.0, s.w), p.y.clamp(0.0, s.h))),
                });
            }
            (PointerKind::Move, Some(d)) => {
                let next = match d {
                    CropDrag::Handle(i, from, o) => {
                        resize_box(o, i, p.x - from.x, p.y - from.y, mods.shift).intersect(all)
                    }
                    CropDrag::Move(from, o) => o.offset(p.x - from.x, p.y - from.y).clamp_into(all),
                    CropDrag::New(from) => markup::drag_rect(from, p, mods.shift, false).intersect(all),
                };
                if next.w >= 4.0 && next.h >= 4.0 {
                    self.crop = Some(next.round());
                }
            }
            (PointerKind::Up(_), _) => self.crop_drag = None,
            _ => {}
        }
    }

    fn key(&mut self, c: Chord, host: &mut Host) -> bool {
        let m = c.mods;
        let key = |k: u8| c.vk == k as u16;
        if self.asking {
            if c.vk == vk::ESCAPE {
                self.asking = false;
            }
            return c.vk == vk::ESCAPE;
        }
        if self.crop.is_some() {
            match c.vk {
                vk::RETURN => self.apply_crop(),
                vk::ESCAPE => {
                    self.crop = None;
                    self.crop_drag = None;
                }
                _ => return false,
            }
            return true;
        }
        let typing = self.markup.borrow().is_editing_text();
        if !typing && m.ctrl && !m.alt && !m.win && (key(b'Z') || key(b'Y')) {
            if key(b'Y') || m.shift {
                self.redo()
            } else {
                self.undo()
            }
            return true;
        }
        let h = host.hwnd;
        if self.markup.borrow_mut().key(c, &mut window::SystemClipboard(h)) {
            return true;
        }
        if m.ctrl && !m.alt && !m.win {
            const PLUS: u16 = 0xBB;
            const MINUS: u16 = 0xBD;
            const PAD_PLUS: u16 = 0x6B;
            const PAD_MINUS: u16 = 0x6D;
            const PAD_0: u16 = 0x60;
            let k = self.place().0;
            match c.vk {
                _ if key(b'C') || c.vk == vk::INSERT => {
                    self.export(Act::Copy, None, host);
                }
                _ if key(b'S') && m.shift && !self.shared.get().now.disable_save_to_disk => {
                    self.export(Act::Save, None, host);
                }
                _ if key(b'S') => self.save(host),
                _ if key(b'P') && !self.shared.get().now.disable_pin_to_screen => {
                    self.export(Act::Pin, None, host);
                }
                _ if key(b'0') || c.vk == PAD_0 => self.fit(),
                _ if key(b'1') => self.zoom_to(1.0 / self.scale, self.middle()),
                PLUS | PAD_PLUS => self.zoom_to(k * 1.25, self.middle()),
                MINUS | PAD_MINUS => self.zoom_to(k / 1.25, self.middle()),
                _ if key(b'W') => self.leave(host),
                _ => return false,
            }
            return true;
        }
        if m.alt || m.win {
            return false;
        }
        match c.vk {
            vk::SPACE => self.space = true,
            vk::ESCAPE if self.found.is_some() => self.found = None,
            vk::ESCAPE => self.leave(host),
            _ if key(b'C') => self.start_crop(),
            _ if key(b'O') => self.read(false),
            _ if key(b'Q') => self.read(true),
            _ => return false,
        }
        true
    }

    // ---- Interface -----------------------------------------------------------------------------------------------

    /// Where a click would put the next number, in pixels of the picture.
    fn next_number(&self) -> Option<Point> {
        let at = self.to_picture(self.at);
        let busy = self.panning.is_some() || self.space || self.crop.is_some() || self.asking;
        if busy || !self.over || !self.shows(at) {
            return None;
        }
        self.markup.borrow().next_at(at, 7.0 / self.place().0)
    }

    fn cursor(&self) -> Cursor {
        if self.panning.is_some() || self.space {
            return Cursor::Move;
        }
        let p = self.to_picture(self.at);
        let tol = 7.0 / self.place().0;
        if let Some(r) = self.crop {
            return match self.crop_drag {
                Some(CropDrag::Handle(i, ..)) => resize_cursor(i),
                Some(CropDrag::Move(..)) => Cursor::Move,
                Some(CropDrag::New(_)) => Cursor::Cross,
                None => match box_handles(r, tol).into_iter().find(|(_, h)| h.distance(p) <= tol * 1.6) {
                    Some((i, _)) => resize_cursor(i),
                    None if r.contains(p) => Cursor::Move,
                    None => Cursor::Cross,
                },
            };
        }
        self.markup.borrow().cursor(p, tol)
    }

    fn header(&self, th: &Theme, info: &Info) -> Node<Msg> {
        let s = self.doc.image.size();
        row()
            .fill_w()
            .h(HEADER - 1.0)
            .caption()
            .cross(Cross::Start)
            .child(
                row()
                    .h(HEADER)
                    .pad_ltrb(16.0, 0.0, 0.0, 0.0)
                    .gap(11.0)
                    .child(crate::brand::mark(22.0))
                    .child(text(t(T::EditorTitle), 13.5, th.text).weight(620).one_line())
                    .child(text(format!("{} × {} px", s.w as u32, s.h as u32), 12.5, th.text3).one_line()),
            )
            .child(spacer())
            .child(window_buttons(th, info.maximized, [Msg::Minimize, Msg::Maximize, Msg::Close]))
    }

    fn palette(&self, th: &Theme) -> Node<Msg> {
        let m = self.markup.borrow();
        let bar = if self.crop.is_some() {
            row()
                .gap(8.0)
                .pad(7.0)
                .child(text(t(T::CropHint), 13.0, th.text2).one_line().pad_xy(10.0, 0.0))
                .child(secondary(th, t(T::Cancel), None, Msg::CancelCrop).h(TOOL).no_focus())
                .child(primary(th, t(T::CropApply), Some(Icon::Check), Msg::ApplyCrop).h(TOOL).no_focus())
        } else {
            row()
                .pad(7.0)
                .gap(tools::GAP)
                .child(tools::palette(th, &m, Msg::Edit))
                .child(tools::separator(th))
                .child(tool(th, Icon::Crop, &with_key(t(T::Crop), "C"), false, Msg::Crop))
                .child(tools::separator(th))
                .child(
                    tool(th, Icon::Undo2, &with_key(t(T::Undo), "Ctrl+Z"), false, Msg::Edit(Edit::Undo))
                        .disabled(!self.can_undo()),
                )
                .child(
                    tool(th, Icon::Redo2, &with_key(t(T::Redo), "Ctrl+Y"), false, Msg::Edit(Edit::Redo))
                        .disabled(!self.can_redo()),
                )
        };
        hud(th, bar, 15.0)
            .key(if self.crop.is_some() { "crop-bar" } else { "palette" })
            .place(0.5, 0.0)
            .offset(0.0, 12.0)
    }

    fn zoom_bar(&self, th: &Theme) -> Node<Msg> {
        let k = self.place().0;
        let shown = format!("{:.0}%", k * self.scale * 100.0);
        let bar = row()
            .pad(4.0)
            .gap(2.0)
            .child(
                tool(th, Icon::ZoomOut, &with_key(t(T::Zoom), "Ctrl+−"), false, Msg::Zoom(k / 1.25)).size(30.0, 30.0),
            )
            .child(
                row()
                    .size(56.0, 30.0)
                    .main(Main::Center)
                    .radius(8.0)
                    .bg_states(th.text.with_alpha(0.08), th.text.with_alpha(0.13))
                    .child(text(shown, 12.5, th.text2).weight(600).one_line())
                    .on_click(Msg::Zoom(1.0 / self.scale))
                    .no_focus()
                    .label("100%")
                    .tip(with_key("100%", "Ctrl+1")),
            )
            .child(tool(th, Icon::ZoomIn, &with_key(t(T::Zoom), "Ctrl++"), false, Msg::Zoom(k * 1.25)).size(30.0, 30.0))
            .child(tool(th, Icon::Maximize2, &with_key(t(T::ZoomFit), "Ctrl+0"), false, Msg::Fit).size(30.0, 30.0));
        hud(th, bar, 12.0).key("zoom").place(0.5, 1.0).offset(0.0, -14.0)
    }

    fn panel(&self, th: &Theme) -> Node<Msg> {
        let m = self.markup.borrow();
        let model = self.shared.get();
        let s = &model.now;
        let section = |name: T, n: Node<Msg>| {
            col()
                .fill_w()
                .gap(12.0)
                .child(text(t(name), 12.0, th.text3).weight(650).role(Role::Heading).one_line())
                .child(n)
        };
        let mut c = col().fill_w().pad_ltrb(20.0, 18.0, 20.0, 18.0).gap(22.0);
        if self.crop.is_none() && tools::has_style(&m) {
            c = c.child(section(T::StyleTitle, tools::style_panel(th, &m, Msg::Edit)));
        }
        let f = self.frame;
        let mut look = col().fill_w().gap(12.0).child(
            col()
                .fill_w()
                .grid(54.0)
                .gap(8.0)
                .children(Backdrop::ALL.iter().map(|b| backdrop_tile(th, *b, *b == f.backdrop))),
        );
        if f.backdrop != Backdrop::None {
            look = look
                .child(labelled(
                    th,
                    t(T::Margin),
                    &format!("{:.0}", f.margin),
                    slider(th, (f.margin, 0.0, 120.0, 2.0), Msg::Margin),
                ))
                .child(labelled(
                    th,
                    t(T::Corners),
                    &format!("{:.0}", f.radius),
                    slider(th, (f.radius, 0.0, 40.0, 1.0), Msg::Corners),
                ))
                .child(col().fill_w().child(option(th, t(T::FrameShadow), f.shadow, Msg::Shadow)).child(option(
                    th,
                    t(T::WindowBar),
                    f.bar,
                    Msg::Bar,
                )));
        }
        c = c.child(section(T::Frame, look));
        let mark = option(th, t(T::Watermark), self.is_signed(), Msg::Signed).disabled(self.mark_is_decided());
        c = c.child(col().fill_w().child(mark));
        let wide = |ic: Icon, name: T, key: &str, msg: Msg| {
            row()
                .fill_w()
                .h(34.0)
                .pad_xy(8.0, 0.0)
                .gap(10.0)
                .radius(8.0)
                .bg_states(th.text.with_alpha(0.05), th.text.with_alpha(0.09))
                .child(icon(ic, 16.0, th.text2).hover_color(th.text))
                .child(text(t(name), 13.0, th.text2).one_line().fill_w().hover_color(th.text))
                .child(text(key, 11.5, th.text3).weight(550).one_line())
                .on_click(msg)
                .no_focus()
                .label(t(name))
                .role(Role::Button)
        };
        c = c.child(
            col()
                .fill_w()
                .gap(2.0)
                .child_if(!s.disable_ocr, || wide(Icon::ScanText, T::ReadText, "O", Msg::Read(false)))
                .child_if(!s.disable_qr_scanner, || wide(Icon::QrCode, T::ReadCodeShort, "Q", Msg::Read(true)))
                .child_if(!s.disable_pin_to_screen, || wide(Icon::Pin, T::Pin, "Ctrl+P", Msg::Act(Act::Pin))),
        );
        let foot = row()
            .fill_w()
            .pad_ltrb(20.0, 14.0, 20.0, 18.0)
            .gap(10.0)
            .child_if(!s.disable_save_to_disk, || {
                secondary(th, t(T::SaveFile), Some(Icon::Save), Msg::Save)
                    .weight_w(1.0)
                    .h(40.0)
                    .no_focus()
                    .tip(with_key(t(T::SaveFile), "Ctrl+S"))
            })
            .child(
                primary(th, t(T::Copy), Some(Icon::Copy), Msg::Act(Act::Copy))
                    .weight_w(1.0)
                    .h(40.0)
                    .no_focus()
                    .tip(with_key(t(T::Copy), "Ctrl+C")),
            );
        col()
            .w(PANEL - 1.0)
            .fill_h()
            .bg(th.surface)
            .child(col().fill().scroll().key("panel").child(c))
            .child(divider(th))
            .child(foot)
    }
}

fn backdrop_tile(th: &Theme, b: Backdrop, on: bool) -> Node<Msg> {
    let fill = FrameStyle::fill(b);
    let (ring, line, field, mute) = (th.accent_text, th.line_strong, th.field, th.text3);
    let gap = th.raised;
    canvas(move |p, r, s| {
        let q = r.inflate(-1.0);
        match &fill {
            Some(f) => p.fill_round(q, 9.0, f.clone()),
            None => {
                p.fill_round(q, 9.0, field);
                p.line(pt(q.x + 14.0, q.bottom() - 10.0), pt(q.right() - 14.0, q.y + 10.0), 1.6, mute);
            }
        }
        // A small capture over the background.
        if fill.is_some() {
            let k = rect(q.x + q.w * 0.22, q.y + q.h * 0.26, q.w * 0.56, q.h * 0.48);
            p.fill_round(k, 3.0, Color::rgba(0xFFFFFF, 0.88));
        }
        p.stroke_round(q, 9.0, 1.0, line);
        if on {
            p.stroke_round(q, 9.0, 2.0, ring);
            p.stroke_round(q.inflate(-2.0), 7.5, 1.4, gap);
        } else if s.hover > 0.0 {
            p.stroke_round(q, 9.0, 1.5, ring.with_alpha(0.6 * s.hover));
        }
    })
    .size(54.0, 42.0)
    .on_click(Msg::Backdrop(b))
    .no_focus()
    .role(Role::Radio)
    .selected(on)
    .label(if b == Backdrop::None { t(T::FrameNone) } else { b.as_str() })
    .tip(if b == Backdrop::None { t(T::FrameNone) } else { b.as_str() })
}

impl View for Editor {
    type Msg = Msg;

    fn theme(&self) -> Rc<Theme> {
        self.shared.theme()
    }

    fn view(&mut self, info: &Info) -> Node<Msg> {
        if (self.size, self.scale) != (info.size, info.scale) {
            (self.size, self.scale) = (info.size, info.scale);
            self.keep_in_sight();
        }
        let th = self.shared.theme();
        let (k, at) = self.place();
        let origin = self.content_origin();
        let board = if th.dark { Color::rgb(0x0A0B0F) } else { Color::rgb(0xE4E7EE) };
        let accent = th.accent_text;
        let (image, cut, unit, frame) = (self.doc.image.clone(), self.doc.cut.clone(), self.doc.unit, self.frame());
        let (markup, crop, scale) = (self.markup.clone(), self.crop, info.scale);
        let watermark = self.mark().filter(|_| crop.is_none());
        let next = self.next_number();
        let mut picture = canvas(move |p, r, s| {
            let m = markup.borrow();
            p.again = m.advance(s);
            let scene = Scene { image: &image, cut: &cut, markup: &m, frame, watermark: watermark.as_deref(), unit };
            let s = scene.sheet();
            let at = at.offset(r.x, r.y);
            let paper = rect(at.x, at.y, s.size.w * k, s.size.h * k);
            p.fill_rect(r, board);
            scene.paint(p, at, k, if cut == Cut::Rect { Outside::Keep } else { Outside::Fill(board) });
            // Covers what sticks out of the picture and puts it above the table.
            p.clip_outside(r, &[Hole::Rect(paper, 0.0)], |p| {
                p.fill_rect(r, board);
                if frame.is_some() || cut == Cut::Rect {
                    p.shadow(paper, 2.0, Shadow { blur: 34.0, dy: 10.0, color: Color::rgba(0x000000, 0.34) });
                }
            });
            let o = pt(at.x + origin.x * k, at.y + origin.y * k);
            p.scaled(k, o.x, o.y, |p| {
                m.paint_selection(p, 1.0 / k, accent);
                if let Some(at) = next {
                    m.paint_next(p, at);
                }
            });
            if let Some(c) = crop {
                let c = rect(o.x + c.x * k, o.y + c.y * k, c.w * k, c.h * k);
                p.clip_outside(paper, &[Hole::Rect(c, 0.0)], |p| p.fill_rect(paper, Color::rgba(0x05060A, 0.58)));
                let thin = Color::WHITE.with_alpha(0.34);
                for i in 1..3 {
                    let f = i as f32 / 3.0;
                    p.hairline(pt(c.x + c.w * f, c.y), pt(c.x + c.w * f, c.bottom()), 1.0 / scale, thin);
                    p.hairline(pt(c.x, c.y + c.h * f), pt(c.right(), c.y + c.h * f), 1.0 / scale, thin);
                }
                p.stroke_round(c, 0.0, 1.6, accent);
                for (_, h) in box_handles(c, 7.0) {
                    markup::paint_handle(p, h, 1.0, accent);
                }
            }
        })
        .fill()
        .cursor(self.cursor());
        if let Kind::Canvas { pointer, .. } = &mut picture.kind {
            *pointer = Some(Rc::new(|e| Some(Msg::Pointer(e))));
        }
        let c = self.canvas_size();
        let canvas_area = rect(0.0, 0.0, c.w, c.h);
        let object = {
            let m = self.markup.borrow();
            let busy = m.is_editing_text() || m.is_dragging() || self.crop.is_some();
            m.selected_item().filter(|_| !busy).map(|i| {
                let b = m.bounds(i);
                let r = rect(at.x + (origin.x + b.x) * k, at.y + (origin.y + b.y) * k, b.w * k, b.h * k);
                tools::object_bar(&th, r, canvas_area, rect(0.0, 0.0, c.w, TOP - 12.0), Msg::Edit)
            })
        };
        let mut table =
            stack().fill().clip().child(picture).child_opt(object).child(self.palette(&th)).child(self.zoom_bar(&th));
        if let Some(f) = &self.found {
            table = table.child(
                found_card(&th, f, Msg::CloseFound, |s| Msg::Link(s.to_owned())).place(1.0, 1.0).offset(-18.0, -18.0),
            );
        }
        if let Some((s, ok)) = &self.note {
            table = table.child(toast(&th, s, *ok).place(0.5, 1.0).offset(0.0, -68.0));
        }
        let body = row()
            .fill()
            .cross(Cross::Stretch)
            .child(table)
            .child(col().w(1.0).fill_h().bg(th.line))
            .child(self.panel(&th));
        let mut layers = stack().fill().child(
            col()
                .fill()
                .bg(if info.mica { th.bg_tint } else { th.bg })
                .child(self.header(&th, info))
                .child(divider(&th))
                .child(body),
        );
        if self.asking {
            layers = layers.child(dialog(
                &th,
                t(T::DiscardTitle),
                t(T::DiscardText),
                vec![
                    secondary(&th, t(T::Cancel), None, Msg::Stay),
                    danger(&th, t(T::DiscardClose), None, Msg::Leave(false)),
                    primary(&th, t(T::CopyClose), Some(Icon::Copy), Msg::Leave(true)),
                ],
            ));
        }
        layers
    }

    fn update(&mut self, msg: Msg, host: &mut Host) {
        match msg {
            Msg::Pointer(e) => self.pointer(e),
            Msg::Edit(Edit::Undo) => self.undo(),
            Msg::Edit(Edit::Redo) => self.redo(),
            Msg::Edit(e) => tools::apply(&mut self.markup.borrow_mut(), e),
            Msg::Backdrop(b) => {
                self.frame.backdrop = b;
                self.fit();
            }
            Msg::Margin(v) => self.frame.margin = v,
            Msg::Corners(v) => self.frame.radius = v,
            Msg::Shadow => self.frame.shadow = !self.frame.shadow,
            Msg::Bar => self.frame.bar = !self.frame.bar,
            Msg::Signed if self.mark_is_decided() => {}
            Msg::Signed => self.signed = !self.signed,
            Msg::Crop => self.start_crop(),
            Msg::ApplyCrop => self.apply_crop(),
            Msg::CancelCrop => {
                self.crop = None;
                self.crop_drag = None;
            }
            Msg::Zoom(k) => self.zoom_to(k, self.middle()),
            Msg::Fit => self.fit(),
            Msg::Act(a) => {
                self.export(a, None, host);
            }
            Msg::Save => self.save(host),
            Msg::Read(codes) => self.read(codes),
            Msg::Found(f) => {
                self.reading = false;
                self.found = Some(f);
            }
            Msg::CloseFound => self.found = None,
            Msg::Link(l) => self.shared.send(Cmd::Link(l)),
            Msg::Told(s, ok) => {
                if let Some(s) = s {
                    self.say(s, ok, host);
                }
                self.told(ok, host);
            }
            Msg::Leave(copy) => {
                self.asking = false;
                if !copy {
                    self.close(host);
                } else if self.export(Act::Copy, None, host) {
                    self.leave(host);
                }
            }
            Msg::Stay => self.asking = false,
            Msg::Minimize => host.run(window::minimize),
            Msg::Maximize => host.run(window::toggle_maximize),
            Msg::Close => self.leave(host),
        }
    }

    fn caret(&self) -> Option<Rect> {
        let r = self.markup.borrow().caret_box()?;
        let (k, _) = self.place();
        let at = self.on_screen(r.origin());
        Some(rect(at.x, at.y, r.w * k, r.h * k))
    }

    fn event(&mut self, ev: Event, host: &mut Host) -> bool {
        match ev {
            // Holding the key down is not pressing it again.
            Event::Key { chord, repeat: true } if chord.vk == vk::ESCAPE => true,
            Event::Key { chord, .. } => {
                self.mods = chord.mods;
                self.key(chord, host)
            }
            Event::KeyUp(vk::SPACE) => {
                self.space = false;
                true
            }
            Event::Text(s) => self.crop.is_none() && self.markup.borrow_mut().typed(&s),
            Event::Timer(NOTE) => {
                host.kill_timer(NOTE);
                self.note = None;
                true
            }
            Event::Timer(SAVE) => {
                host.kill_timer(SAVE);
                let path = self.path.borrow_mut().take();
                if path.is_some() {
                    self.export(Act::Save, path, host);
                }
                true
            }
            Event::CaptureLost => {
                self.markup.borrow_mut().cancel_drag();
                self.crop_drag = None;
                self.panning = None;
                true
            }
            Event::Close => {
                self.leave(host);
                true
            }
            _ => false,
        }
    }
}
