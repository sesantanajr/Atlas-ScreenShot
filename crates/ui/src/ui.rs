//! Runtime of a view: layout, painting, transient state and input.

use std::collections::HashMap;
use std::rc::Rc;

use crate::edit::{Move, TextEdit};
use crate::geom::*;
use crate::gfx::Gfx;
use crate::layout::{Laid, Limits, layout};
use crate::node::*;
use crate::painter::{Fill, Painter};
use crate::text::TextStyle;
use crate::theme::Theme;

/// Virtual key codes used by the toolkit.
pub mod vk {
    pub const BACK: u16 = 0x08;
    pub const TAB: u16 = 0x09;
    pub const RETURN: u16 = 0x0D;
    pub const ESCAPE: u16 = 0x1B;
    pub const SPACE: u16 = 0x20;
    pub const PRIOR: u16 = 0x21;
    pub const NEXT: u16 = 0x22;
    pub const END: u16 = 0x23;
    pub const HOME: u16 = 0x24;
    pub const LEFT: u16 = 0x25;
    pub const UP: u16 = 0x26;
    pub const RIGHT: u16 = 0x27;
    pub const DOWN: u16 = 0x28;
    pub const INSERT: u16 = 0x2D;
    pub const DELETE: u16 = 0x2E;
}

/// Text clipboard used by the editing fields.
pub trait Clipboard {
    fn get(&mut self) -> Option<String>;
    fn set(&mut self, text: &str);
}

/// In-memory clipboard for tests.
#[derive(Default)]
pub struct MemoryClipboard(pub String);

impl Clipboard for MemoryClipboard {
    fn get(&mut self) -> Option<String> {
        Some(self.0.clone())
    }
    fn set(&mut self, text: &str) {
        self.0 = text.to_owned();
    }
}

pub struct Output<M> {
    pub msgs: Vec<M>,
    /// The event was used by an element; the application should not interpret it.
    pub handled: bool,
}

impl<M> Default for Output<M> {
    fn default() -> Self {
        Output { msgs: Vec::new(), handled: false }
    }
}

/// Element as announced to assistive technologies.
#[derive(Clone, Debug, PartialEq)]
pub struct Accessible {
    pub id: Id,
    pub role: Role,
    pub label: String,
    pub value: Option<String>,
    pub checked: Option<bool>,
    pub range: Option<(f32, f32, f32)>,
    pub rect: Rect,
    pub disabled: bool,
    pub focusable: bool,
    pub clickable: bool,
    /// Text or drawing inside a control, which already says it.
    pub inside: bool,
}

enum What<M> {
    Plain,
    Block,
    Scroll,
    Canvas(CanvasFn<M>),
    Slider { value: f32, min: f32, max: f32, step: f32, change: Rc<dyn Fn(f32) -> M> },
    Field { change: Rc<dyn Fn(String) -> M>, commit: Option<Rc<dyn Fn(String) -> M>>, style: TextStyle },
    Select { msgs: Vec<M>, selected: usize },
    Hotkey(Rc<dyn Fn(Chord) -> Option<M>>),
}

struct Hit<M> {
    id: Id,
    /// Visible part, in window coordinates.
    rect: Rect,
    /// Whole element, even where it is scrolled out of view.
    full: Rect,
    what: What<M>,
    click: Option<M>,
    double: Option<M>,
    right: Option<M>,
    drag: Option<M>,
    hover: Option<Rc<dyn Fn(bool) -> M>>,
    disabled: bool,
    focusable: bool,
    cursor: Option<Cursor>,
    tip: Option<String>,
    caption: bool,
    popup: bool,
    scroller: Option<Id>,
}

impl<M> Hit<M> {
    fn takes_press(&self) -> bool {
        self.click.is_some()
            || self.double.is_some()
            || self.drag.is_some()
            || !matches!(self.what, What::Plain | What::Scroll)
    }
}

#[derive(Default, Clone, Copy)]
struct Scroll {
    offset: f32,
    target: f32,
    max: f32,
    view: f32,
    /// Grab position while the thumb is being dragged.
    grab: Option<(f32, f32)>,
}

struct Edit {
    edit: TextEdit,
    /// Last value received from or sent to the application.
    synced: String,
    before: String,
    scroll_x: f32,
    blink: f64,
}

#[derive(Clone, Copy)]
struct Anim {
    v: f32,
    seen: u32,
}

const HOVER: u8 = 0;
const PRESS: u8 = 1;
const VALUE: u8 = 2;
const VALUE2: u8 = 3;
const ENTER: u8 = 4;
const BAR: u8 = 5;

struct State {
    mouse: Option<Point>,
    hover: Vec<Id>,
    press: Option<(Id, Point, Button)>,
    dragging: bool,
    focus: Option<Id>,
    focus_visible: bool,
    anims: HashMap<(Id, u8), Anim>,
    scrolls: HashMap<Id, Scroll>,
    edits: HashMap<Id, Edit>,
    open: Option<Id>,
    menu_index: usize,
    tip: Option<(Id, f64)>,
    now: f64,
    dt: f32,
    frame: u32,
    animating: bool,
    wake: Option<f64>,
    reduced_motion: bool,
}

impl State {
    fn anim(&mut self, id: Id, slot: u8, target: f32) -> f32 {
        self.anim_from(id, slot, target, target, 17.0, 0.004)
    }

    fn anim_from(&mut self, id: Id, slot: u8, start: f32, target: f32, speed: f32, eps: f32) -> f32 {
        let (dt, frame, still) = (self.dt, self.frame, self.reduced_motion);
        let a = self.anims.entry((id, slot)).or_insert(Anim { v: start, seen: frame });
        // An element that comes back after leaving the screen starts over.
        if frame.wrapping_sub(a.seen) > 1 {
            a.v = start;
        }
        a.seen = frame;
        if still {
            a.v = target;
        }
        if (a.v - target).abs() <= eps {
            a.v = target;
        } else {
            a.v += (target - a.v) * (1.0 - (-dt * speed).exp());
            self.animating = true;
        }
        a.v
    }

    fn wake_in(&mut self, s: f64) {
        self.wake = Some(self.wake.map_or(s, |w| w.min(s)));
    }

    fn hovered(&self, id: Id) -> bool {
        self.hover.contains(&id)
    }
}

pub struct Ui<M> {
    pub theme: Rc<Theme>,
    pub gfx: Rc<Gfx>,
    root: Node<M>,
    laid: Laid,
    size: Size,
    scale: f32,
    need_layout: bool,
    hits: Vec<Hit<M>>,
    acc: Vec<Accessible>,
    /// First element that is not behind a dialog.
    acc_from: usize,
    st: State,
}

impl<M: Clone + 'static> Ui<M> {
    pub fn new(gfx: &Rc<Gfx>, theme: Rc<Theme>) -> Ui<M> {
        Ui {
            theme,
            gfx: gfx.clone(),
            root: col(),
            laid: Laid::default(),
            size: Size::default(),
            scale: 1.0,
            need_layout: true,
            hits: Vec::new(),
            acc: Vec::new(),
            acc_from: 0,
            st: State {
                mouse: None,
                hover: Vec::new(),
                press: None,
                dragging: false,
                focus: None,
                focus_visible: false,
                anims: HashMap::new(),
                scrolls: HashMap::new(),
                edits: HashMap::new(),
                open: None,
                menu_index: 0,
                tip: None,
                now: 0.0,
                dt: 0.0,
                frame: 0,
                animating: false,
                wake: None,
                reduced_motion: false,
            },
        }
    }

    pub fn set_reduced_motion(&mut self, v: bool) {
        self.st.reduced_motion = v;
    }

    /// Replaces the view after the application state changed.
    pub fn set_root(&mut self, root: Node<M>) {
        self.root = root;
        self.need_layout = true;
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// True while something is still moving and another frame is needed.
    pub fn animating(&self) -> bool {
        self.st.animating
    }

    /// Seconds until something changes by itself (caret, tooltip).
    pub fn wake(&self) -> Option<f64> {
        self.st.wake
    }

    pub fn focus(&self) -> Option<Id> {
        self.st.focus
    }

    pub fn set_focus(&mut self, id: Option<Id>, visible: bool) {
        self.st.focus = id;
        self.st.focus_visible = visible;
        if let Some(id) = id
            && let Some(e) = self.st.edits.get_mut(&id)
        {
            e.before = e.edit.text();
            e.blink = self.st.now;
        }
    }

    /// Selects everything in a text field (used when a dialog opens with a suggested value).
    pub fn select_all(&mut self, id: Id) {
        if let Some(e) = self.st.edits.get_mut(&id) {
            e.edit.select_all();
        }
    }

    pub fn accessible(&self) -> &[Accessible] {
        &self.acc
    }

    /// The same, without what is behind an open dialog and without the texts of the controls. Each one appears once.
    pub fn reachable(&self) -> impl Iterator<Item = &Accessible> {
        let mut seen = std::collections::HashSet::new();
        let list = self.acc.get(self.acc_from..).unwrap_or_default();
        list.iter()
            .filter(move |a| !a.inside && (a.role != Role::Label || !a.label.trim().is_empty()) && seen.insert(a.id))
    }

    /// The menu of a choice is open.
    pub fn is_expanded(&self, id: Id) -> bool {
        self.st.open == Some(id)
    }

    /// Visible element with this exact accessible name.
    pub fn find(&self, label: &str) -> Option<&Accessible> {
        self.acc.iter().rev().find(|a| a.label == label && !a.rect.is_empty())
    }

    pub fn rect_of(&self, id: Id) -> Option<Rect> {
        self.hits.iter().rev().find(|h| h.id == id).map(|h| h.full)
    }

    pub fn scroll_to_top(&mut self, id: Id) {
        self.st.scrolls.remove(&id);
    }

    /// Texts of the last drawing that did not fit: cut with an ellipsis, or a single word broken in two lines.
    pub fn misfits(&self) -> Vec<String> {
        fn walk<M>(n: &Node<M>, l: &Laid, out: &mut Vec<String>) {
            if let (Kind::Text { text, .. }, Some(b)) = (&n.kind, &l.block)
                && (b.is_cut() || (b.lines > 1 && !text.contains(char::is_whitespace)))
            {
                out.push(text.clone());
            }
            n.kids.iter().zip(&l.kids).for_each(|(n, l)| walk(n, l, out));
        }
        let mut out = Vec::new();
        walk(&self.root, &self.laid, &mut out);
        out
    }

    pub fn paint(&mut self, p: &mut Painter<'_>, size: Size, now: f64) {
        self.st.dt = if self.st.frame == 0 { 0.0 } else { (now - self.st.now).clamp(0.0, 0.034) as f32 };
        self.st.now = now;
        self.st.frame = self.st.frame.wrapping_add(1);
        self.st.animating = false;
        self.st.wake = None;
        if self.size != size || self.scale != p.scale {
            self.size = size;
            self.scale = p.scale;
            self.need_layout = true;
        }
        if self.need_layout {
            self.laid = layout(&self.root, Limits::tight(size), &mut self.gfx.text.borrow_mut());
            self.need_layout = false;
        }
        self.hits.clear();
        self.acc.clear();
        let full = rect(0.0, 0.0, size.w, size.h);
        let theme = self.theme.clone();
        let mut cx = Cx {
            st: &mut self.st,
            hits: &mut self.hits,
            acc: &mut self.acc,
            acc_from: 0,
            t: &theme,
            menu: None,
            popup: false,
        };
        paint_node(
            &mut cx,
            p,
            &self.root,
            &self.laid,
            pt(0.0, 0.0),
            id("root"),
            Inherit { clip: full, group: 0.0, disabled: false, scroller: None, control: false },
        );

        if let Some(menu) = cx.menu.take() {
            paint_menu(&mut cx, p, menu, full);
        } else if cx.st.open.is_some() {
            cx.st.open = None;
        }
        self.acc_from = cx.acc_from;
        self.refresh_hover();
        self.paint_tip(p, full);

        let f = self.st.frame;
        if f.is_multiple_of(128) {
            self.st.anims.retain(|_, a| f.wrapping_sub(a.seen) < 128);
        }
    }

    fn paint_tip(&mut self, p: &mut Painter<'_>, full: Rect) {
        let Some((id, since)) = self.st.tip else { return };
        if self.st.press.is_some() || self.st.open.is_some() {
            return;
        }
        let Some((anchor, tip)) =
            self.hits.iter().rev().find(|h| h.id == id).and_then(|h| Some((h.rect, h.tip.clone()?)))
        else {
            return;
        };
        const DELAY: f64 = 0.45;
        let waited = self.st.now - since;
        if waited < DELAY {
            self.st.wake_in(DELAY - waited + 0.01);
            return;
        }
        let a = self.st.anim_from(id ^ 0x7449, ENTER, 0.0, 1.0, 22.0, 0.01);
        let style = TextStyle::new(12.0, 400);
        let b = p.block(&tip, &style, 300.0);
        let (w, h) = (b.size.w + 20.0, b.size.h + 12.0);
        let below = anchor.bottom() + 8.0;
        let y = if below + h + 6.0 <= full.bottom() { below } else { anchor.y - h - 8.0 };
        let r = rect(anchor.center().x - w / 2.0, y, w, h).clamp_into(full.inflate(-6.0));
        let t = self.theme.clone();
        let r = snap(r, self.scale);
        p.faded(a, |p| {
            p.shadow(r, 7.0, crate::painter::Shadow { blur: 12.0, dy: 4.0, color: t.shadow.color });
            p.fill_round(r, 7.0, t.raised);
            p.stroke_round(r, 7.0, 1.0, t.line_strong);
            p.text_block(&b, pt(r.x + 10.0, r.y + 6.0), t.text);
        });
    }

    fn refresh_hover(&mut self) {
        let mut found = Vec::new();
        if let Some(m) = self.st.mouse {
            for h in self.hits.iter().rev() {
                if h.rect.contains(m) {
                    found.push(h.id);
                    // What is under a panel does not see the pointer.
                    if h.popup || matches!(h.what, What::Block) {
                        break;
                    }
                }
            }
        }
        if found != self.st.hover {
            self.st.hover = found;
            self.st.animating = true;
        }
        let tip = self.st.hover.iter().find(|id| self.hits.iter().any(|h| h.id == **id && h.tip.is_some())).copied();
        match (tip, self.st.tip) {
            (Some(a), Some((b, _))) if a == b => {}
            (Some(a), _) => self.st.tip = Some((a, self.st.now)),
            (None, _) => self.st.tip = None,
        }
    }

    fn top_hit(&self, p: Point, want: impl Fn(&Hit<M>) -> bool) -> Option<usize> {
        for (i, h) in self.hits.iter().enumerate().rev() {
            if h.rect.contains(p) {
                if want(h) {
                    return Some(i);
                }
                if matches!(h.what, What::Block) {
                    return None;
                }
            }
        }
        None
    }

    fn hit_index(&self, id: Id) -> Option<usize> {
        self.hits.iter().rposition(|h| h.id == id)
    }

    pub fn cursor(&self) -> Cursor {
        let Some(m) = self.st.mouse else { return Cursor::Arrow };
        if let Some((id, ..)) = self.st.press
            && let Some(i) = self.hit_index(id)
        {
            return self.hits[i].cursor.unwrap_or(Cursor::Arrow);
        }
        match self.top_hit(m, |h| h.cursor.is_some() && !h.disabled) {
            Some(i) => self.hits[i].cursor.unwrap(),
            None => Cursor::Arrow,
        }
    }

    /// The point belongs to an area that moves the window, not to a control.
    pub fn is_caption(&self, p: Point) -> bool {
        let Some(i) = self.top_hit(p, |h| h.caption || h.takes_press()) else { return false };
        self.hits[i].caption && !self.hits[i].takes_press()
    }

    pub fn is_over_control(&self, p: Point) -> bool {
        self.top_hit(p, |h| h.takes_press()).is_some_and(|i| !matches!(self.hits[i].what, What::Block))
    }

    pub fn caret_rect(&self) -> Option<Rect> {
        let id = self.st.focus?;
        let i = self.hit_index(id)?;
        let What::Field { style, .. } = &self.hits[i].what else { return None };
        let e = self.st.edits.get(&id)?;
        let b = self.gfx.text.borrow_mut().block(&e.edit.text(), style, f32::INFINITY);
        let c = b.caret(e.edit.caret as u32);
        let r = self.hits[i].full;
        Some(rect(r.x + 11.0 + c.x - e.scroll_x, r.y + (r.h - c.h) / 2.0, 1.0, c.h))
    }

    pub fn is_editing(&self) -> bool {
        self.st.focus.and_then(|f| self.hit_index(f)).is_some_and(|i| matches!(self.hits[i].what, What::Field { .. }))
    }

    pub fn is_recording_hotkey(&self) -> bool {
        self.st.focus.and_then(|f| self.hit_index(f)).is_some_and(|i| matches!(self.hits[i].what, What::Hotkey(_)))
    }

    // ---- Pointer -------------------------------------------------------------------------------------------------

    pub fn pointer(&mut self, kind: PointerKind, pos: Point, mods: Mods) -> Output<M> {
        let mut out = Output::default();
        match kind {
            PointerKind::Move => self.on_move(pos, mods, &mut out),
            PointerKind::Leave => {
                if self.st.press.is_none() {
                    let old = std::mem::take(&mut self.st.hover);
                    self.st.mouse = None;
                    self.st.tip = None;
                    self.emit_hover(&old, pos, mods, &mut out);
                }
            }
            PointerKind::Down(b) => self.on_down(b, pos, mods, false, &mut out),
            PointerKind::Double => self.on_down(Button::Left, pos, mods, true, &mut out),
            PointerKind::Up(b) => self.on_up(b, pos, mods, &mut out),
            PointerKind::Wheel(d) => self.on_wheel(d, pos, mods, &mut out),
        }
        out
    }

    /// The mouse was taken away: its button will go up without this window knowing.
    pub fn let_go(&mut self) {
        self.st.press = None;
        self.st.dragging = false;
        for s in self.st.scrolls.values_mut() {
            s.grab = None;
        }
        self.st.animating = true;
    }

    fn emit_hover(&mut self, old: &[Id], pos: Point, mods: Mods, out: &mut Output<M>) {
        // First who loses the pointer, then who gets it.
        for i in 0..self.hits.len() {
            let h = &self.hits[i];
            if matches!(h.what, What::Canvas(_)) && old.contains(&h.id) && !self.st.hover.contains(&h.id) {
                self.canvas_event(i, PointerKind::Leave, pos, mods, out);
            }
        }
        for h in &self.hits {
            if let Some(f) = &h.hover {
                let (was, is) = (old.contains(&h.id), self.st.hover.contains(&h.id));
                if was != is {
                    out.msgs.push(f(is));
                }
            }
        }
    }

    fn canvas_event(&self, i: usize, kind: PointerKind, pos: Point, mods: Mods, out: &mut Output<M>) {
        if let What::Canvas(f) = &self.hits[i].what {
            let r = self.hits[i].full;
            let ev = CanvasEvent { kind, pos: pos.offset(-r.x, -r.y), size: Size { w: r.w, h: r.h }, mods };
            out.msgs.extend(f(ev));
            out.handled = true;
        }
    }

    fn on_move(&mut self, pos: Point, mods: Mods, out: &mut Output<M>) {
        self.st.mouse = Some(pos);
        let old = self.st.hover.clone();
        self.refresh_hover();
        if old != self.st.hover {
            self.emit_hover(&old, pos, mods, out);
        }
        for s in self.st.scrolls.values_mut() {
            if let Some((y0, o0)) = s.grab {
                let track = s.view - bar_len(s) - 8.0;
                s.offset = (o0 + (pos.y - y0) / track.max(1.0) * s.max).clamp(0.0, s.max);
                s.target = s.offset;
                self.st.animating = true;
                return;
            }
        }
        if let Some((id, start, button)) = self.st.press {
            let Some(i) = self.hit_index(id) else { return };
            match &self.hits[i].what {
                What::Canvas(_) => self.canvas_event(i, PointerKind::Move, pos, mods, out),
                What::Slider { .. } => self.slide_to(i, pos, out),
                What::Field { .. } => self.field_pointer(i, pos, true),
                _ if button == Button::Left && !self.st.dragging && pos.distance(start) > 6.0 => {
                    if let Some(m) = self.hits[i].drag.clone() {
                        self.st.dragging = true;
                        self.st.press = None;
                        out.msgs.push(m);
                    }
                }
                _ => {}
            }
        } else if let Some(i) = self.top_hit(pos, |h| h.takes_press()) {
            self.canvas_event(i, PointerKind::Move, pos, mods, out);
        }
    }

    fn on_down(&mut self, b: Button, pos: Point, mods: Mods, double: bool, out: &mut Output<M>) {
        self.st.mouse = Some(pos);
        self.st.tip = None;
        self.st.dragging = false;
        self.refresh_hover();
        self.st.animating = true;
        if b == Button::Left
            && let Some(sid) = self.scrollbar_at(pos)
        {
            let s = self.st.scrolls.get_mut(&sid).unwrap();
            s.grab = Some((pos.y, s.offset));
            out.handled = true;
            return;
        }
        let hit = self.top_hit(pos, |h| h.takes_press() || (b == Button::Right && h.right.is_some()));
        if self.st.open.is_some() && !hit.is_some_and(|i| self.hits[i].popup) {
            // A press outside only closes the menu.
            self.st.open = None;
            out.handled = true;
            return;
        }
        let Some(i) = hit else {
            self.blur(out);
            return;
        };
        if self.hits[i].disabled {
            out.handled = true;
            return;
        }
        let id = self.hits[i].id;
        if self.st.focus != Some(id) && !self.hits[i].popup {
            self.blur(out);
        }
        self.st.press = Some((id, pos, b));
        match &self.hits[i].what {
            What::Canvas(_) => {
                let kind = if double { PointerKind::Double } else { PointerKind::Down(b) };
                self.canvas_event(i, kind, pos, mods, out);
                return;
            }
            What::Slider { .. } if b == Button::Left => {
                self.set_focus(Some(id), false);
                self.slide_to(i, pos, out);
            }
            What::Field { .. } if b == Button::Left => {
                let was = self.st.focus == Some(id);
                if !was {
                    self.set_focus(Some(id), false);
                }
                self.field_pointer(i, pos, mods.shift && was);
                if double && let Some(e) = self.st.edits.get_mut(&id) {
                    e.edit.select_word_at(e.edit.caret);
                }
            }
            What::Hotkey(_) if b == Button::Left => self.set_focus(Some(id), true),
            What::Block => {}
            _ => {
                if self.hits[i].focusable && !self.hits[i].popup {
                    self.set_focus(Some(id), false);
                }
                if double && let Some(m) = self.hits[i].double.clone() {
                    self.st.press = None;
                    out.msgs.push(m);
                }
            }
        }
        out.handled = true;
    }

    fn on_up(&mut self, b: Button, pos: Point, mods: Mods, out: &mut Output<M>) {
        self.st.animating = true;
        for s in self.st.scrolls.values_mut() {
            if s.grab.take().is_some() {
                return;
            }
        }
        let Some((id, _, pressed)) = self.st.press else { return };
        if pressed != b {
            return;
        }
        self.st.press = None;
        let Some(i) = self.hit_index(id) else { return };
        out.handled = true;
        if matches!(self.hits[i].what, What::Canvas(_)) {
            return self.canvas_event(i, PointerKind::Up(b), pos, mods, out);
        }
        if self.hits[i].disabled || !self.hits[i].rect.contains(pos) {
            return;
        }
        match b {
            Button::Left => self.activate(i, out),
            Button::Right => out.msgs.extend(self.hits[i].right.clone()),
            Button::Middle => {}
        }
    }

    fn activate(&mut self, i: usize, out: &mut Output<M>) {
        let id = self.hits[i].id;
        if let What::Select { selected, .. } = &self.hits[i].what {
            self.st.menu_index = *selected;
            self.st.open = if self.st.open == Some(id) { None } else { Some(id) };
            return;
        }
        if self.hits[i].popup {
            self.st.open = None;
        }
        out.msgs.extend(self.hits[i].click.clone());
    }

    fn on_wheel(&mut self, d: f32, pos: Point, mods: Mods, out: &mut Output<M>) {
        if let Some(i) = self.top_hit(pos, |h| matches!(h.what, What::Canvas(_))) {
            return self.canvas_event(i, PointerKind::Wheel(d), pos, mods, out);
        }
        if let Some(i) = self.top_hit(pos, |h| matches!(h.what, What::Scroll)) {
            let id = self.hits[i].id;
            if let Some(s) = self.st.scrolls.get_mut(&id) {
                s.target = (s.target - d * 96.0).clamp(0.0, s.max);
                self.st.animating = true;
                self.st.open = None;
                out.handled = true;
            }
        }
    }

    fn scrollbar_at(&self, p: Point) -> Option<Id> {
        let i = self.top_hit(p, |h| matches!(h.what, What::Scroll) || h.popup)?;
        let h = &self.hits[i];
        let s = self.st.scrolls.get(&h.id)?;
        if s.max <= 0.5 || p.x < h.rect.right() - 14.0 {
            return None;
        }
        let bar = bar_rect(h.rect, s);
        (p.y >= bar.y - 2.0 && p.y <= bar.bottom() + 2.0).then_some(h.id)
    }

    fn slide_to(&mut self, i: usize, pos: Point, out: &mut Output<M>) {
        let r = self.hits[i].full;
        if let What::Slider { min, max, step, change, value } = &mut self.hits[i].what {
            let f = ((pos.x - r.x - 8.0) / (r.w - 16.0).max(1.0)).clamp(0.0, 1.0);
            let v = quantize(*min + (*max - *min) * f, *min, *max, *step);
            if (v - *value).abs() > 1e-4 {
                *value = v;
                out.msgs.push(change(v));
            }
            out.handled = true;
        }
    }

    fn field_pointer(&mut self, i: usize, pos: Point, select: bool) {
        let (id, r) = (self.hits[i].id, self.hits[i].full);
        let What::Field { style, .. } = &self.hits[i].what else { return };
        if let Some(e) = self.st.edits.get_mut(&id) {
            let b = self.gfx.text.borrow_mut().block(&e.edit.text(), style, f32::INFINITY);
            let at = b.hit(pt(pos.x - r.x - 11.0 + e.scroll_x, b.size.h / 2.0)) as usize;
            e.edit.go(Move::To(at), select);
            e.blink = self.st.now;
            self.st.animating = true;
        }
    }

    /// Leaves the focused element, committing a pending text edit.
    pub fn blur(&mut self, out: &mut Output<M>) {
        if let Some(id) = self.st.focus.take() {
            self.commit(id, out);
            self.st.animating = true;
        }
    }

    fn commit(&mut self, id: Id, out: &mut Output<M>) {
        let Some(i) = self.hit_index(id) else { return };
        if let (What::Field { commit: Some(f), .. }, Some(e)) = (&self.hits[i].what, self.st.edits.get_mut(&id)) {
            let now = e.edit.text();
            if now != e.before {
                e.before = now.clone();
                // Accept whatever the application turns the value into (clamping, normalization).
                e.synced = String::from("\u{0}");
                out.msgs.push(f(now));
            }
        }
    }

    // ---- Keyboard ------------------------------------------------------------------------------------------------

    pub fn key(&mut self, c: Chord, clip: &mut dyn Clipboard) -> Output<M> {
        let mut out = Output::default();
        self.st.tip = None;
        let plain = c.mods.none();
        if let Some(open) = self.st.open {
            out.handled = true;
            self.st.animating = true;
            let Some(i) = self.hit_index(open) else {
                self.st.open = None;
                return out;
            };
            let What::Select { msgs, .. } = &self.hits[i].what else { return out };
            let n = msgs.len();
            match c.vk {
                vk::DOWN => self.st.menu_index = (self.st.menu_index + 1).min(n.saturating_sub(1)),
                vk::UP => self.st.menu_index = self.st.menu_index.saturating_sub(1),
                vk::HOME => self.st.menu_index = 0,
                vk::END => self.st.menu_index = n.saturating_sub(1),
                vk::RETURN | vk::SPACE => {
                    out.msgs.extend(msgs.get(self.st.menu_index).cloned());
                    self.st.open = None;
                }
                vk::ESCAPE | vk::TAB => self.st.open = None,
                _ => {}
            }
            return out;
        }
        if let Some(id) = self.st.focus
            && let Some(i) = self.hit_index(id)
        {
            match &self.hits[i].what {
                What::Hotkey(f) => {
                    let f = f.clone();
                    match c.vk {
                        vk::TAB if plain || c.mods == Mods::SHIFT => {}
                        vk::ESCAPE if plain => {
                            self.blur(&mut out);
                            out.handled = true;
                            return out;
                        }
                        _ => {
                            out.msgs.extend(f(c));
                            out.handled = true;
                            return out;
                        }
                    }
                }
                What::Field { .. } => {
                    if self.field_key(id, i, c, clip, &mut out) {
                        out.handled = true;
                        return out;
                    }
                }
                What::Slider { value, min, max, step, change } => {
                    let big = ((max - min) / 10.0).max(*step);
                    let v = match c.vk {
                        vk::LEFT | vk::DOWN => value - step,
                        vk::RIGHT | vk::UP => value + step,
                        vk::PRIOR => value + big,
                        vk::NEXT => value - big,
                        vk::HOME => *min,
                        vk::END => *max,
                        _ => f32::NAN,
                    };
                    if !v.is_nan() && plain {
                        let v = quantize(v, *min, *max, *step);
                        out.msgs.push(change(v));
                        out.handled = true;
                        return out;
                    }
                }
                _ => {}
            }
            let pressable = self.hits[i].click.is_some() || matches!(self.hits[i].what, What::Select { .. });
            if plain && pressable && matches!(c.vk, vk::RETURN | vk::SPACE) && !self.hits[i].disabled {
                self.st.focus_visible = true;
                self.activate(i, &mut out);
                out.handled = true;
                return out;
            }
        }
        if c.vk == vk::TAB && (plain || c.mods == Mods::SHIFT) {
            self.move_focus(c.mods.shift, &mut out);
            out.handled = true;
        } else if plain && matches!(c.vk, vk::PRIOR | vk::NEXT) {
            let id = self.hits.iter().rev().find(|h| matches!(h.what, What::Scroll)).map(|h| h.id);
            if let Some(s) = id.and_then(|id| self.st.scrolls.get_mut(&id)) {
                let d = (s.view - 60.0) * if c.vk == vk::NEXT { 1.0 } else { -1.0 };
                s.target = (s.target + d).clamp(0.0, s.max);
                self.st.animating = true;
                out.handled = true;
            }
        }
        out
    }

    fn move_focus(&mut self, back: bool, out: &mut Output<M>) {
        // Inside a dialog, Tab only visits the dialog.
        let first = self.hits.iter().rposition(|h| matches!(h.what, What::Block)).map_or(0, |i| i + 1);
        let order: Vec<Id> = self.hits[first..].iter().filter(|h| h.focusable && !h.disabled).map(|h| h.id).collect();
        if order.is_empty() {
            return;
        }
        let at = self.st.focus.and_then(|f| order.iter().position(|i| *i == f));
        let next = match (at, back) {
            (None, false) => 0,
            (None, true) => order.len() - 1,
            (Some(i), false) => (i + 1) % order.len(),
            (Some(i), true) => (i + order.len() - 1) % order.len(),
        };
        self.blur(out);
        self.set_focus(Some(order[next]), true);
        if let Some(e) = self.st.edits.get_mut(&order[next]) {
            e.edit.select_all();
        }
        self.reveal(order[next]);
        self.st.animating = true;
    }

    /// Scrolls the containers of an element until it is visible.
    pub fn reveal(&mut self, id: Id) {
        let Some(h) = self.hits.iter().find(|h| h.id == id) else { return };
        let (full, Some(sid)) = (h.full, h.scroller) else { return };
        let Some(view) = self.hits.iter().find(|h| h.id == sid && matches!(h.what, What::Scroll)).map(|h| h.rect)
        else {
            return;
        };
        if let Some(s) = self.st.scrolls.get_mut(&sid) {
            if full.y < view.y + 16.0 {
                s.target = (s.target - (view.y + 16.0 - full.y)).clamp(0.0, s.max);
            } else if full.bottom() > view.bottom() - 16.0 {
                s.target = (s.target + full.bottom() - view.bottom() + 16.0).clamp(0.0, s.max);
            }
        }
    }

    fn field_key(&mut self, id: Id, i: usize, c: Chord, clip: &mut dyn Clipboard, out: &mut Output<M>) -> bool {
        let What::Field { change, .. } = &self.hits[i].what else { return false };
        let change = change.clone();
        let now = self.st.now;
        let Some(e) = self.st.edits.get_mut(&id) else { return false };
        let before = e.edit.text();
        let (ctrl, shift) = (c.mods.ctrl, c.mods.shift);
        if c.mods.alt || c.mods.win {
            return false;
        }
        match c.vk {
            vk::LEFT => e.edit.go(if ctrl { Move::WordLeft } else { Move::Left }, shift),
            vk::RIGHT => e.edit.go(if ctrl { Move::WordRight } else { Move::Right }, shift),
            vk::HOME => e.edit.go(Move::Start, shift),
            vk::END => e.edit.go(Move::End, shift),
            vk::BACK => e.edit.backspace(ctrl),
            vk::DELETE => e.edit.delete(ctrl),
            vk::RETURN => {
                self.commit(id, out);
                return true;
            }
            vk::ESCAPE => {
                let old = e.before.clone();
                e.edit.set_text(&old);
                if old != before {
                    e.synced = old.clone();
                    out.msgs.push(change(old));
                }
                self.st.focus = None;
                return true;
            }
            0x41 if ctrl => e.edit.select_all(),
            0x43 if ctrl => {
                let s = e.edit.selected_text();
                if !s.is_empty() {
                    clip.set(&s);
                }
            }
            0x58 if ctrl => {
                let s = e.edit.cut();
                if !s.is_empty() {
                    clip.set(&s);
                }
            }
            0x56 if ctrl => {
                if let Some(s) = clip.get() {
                    e.edit.insert(&s);
                }
            }
            0x5A if ctrl => e.edit.undo(),
            0x59 if ctrl => e.edit.redo(),
            vk::UP | vk::DOWN => {}
            vk::TAB => return false,
            // Letters arrive again as characters: keep them away from the application shortcuts.
            _ => return !ctrl,
        }
        e.blink = now;
        self.st.animating = true;
        let after = e.edit.text();
        if after != before {
            e.synced = after.clone();
            out.msgs.push(change(after));
        }
        true
    }

    /// Typed character (after keyboard layout and dead keys).
    pub fn char(&mut self, ch: &str) -> Output<M> {
        let mut out = Output::default();
        let Some(id) = self.st.focus else { return out };
        let Some(i) = self.hit_index(id) else { return out };
        if let (What::Field { change, .. }, Some(e)) = (&self.hits[i].what, self.st.edits.get_mut(&id)) {
            let before = e.edit.text();
            e.edit.insert(ch);
            e.blink = self.st.now;
            let after = e.edit.text();
            if after != before {
                e.synced = after.clone();
                out.msgs.push(change(after));
            }
            self.st.animating = true;
            out.handled = true;
        }
        out
    }

    /// Runs the default action of an element, as requested by a screen reader.
    /// Changes a slider, as an assistive technology does.
    pub fn set_number(&mut self, id: Id, v: f32) -> Output<M> {
        let mut out = Output::default();
        if let Some(i) = self.hit_index(id)
            && !self.hits[i].disabled
            && let What::Slider { min, max, step, change, .. } = &self.hits[i].what
        {
            out.msgs.push(change(quantize(v, *min, *max, *step)));
            out.handled = true;
        }
        out
    }

    /// Changes the text of a field, as if it had been typed and accepted.
    pub fn set_text(&mut self, id: Id, text: &str) -> Output<M> {
        let mut out = Output::default();
        if let Some(i) = self.hit_index(id)
            && !self.hits[i].disabled
            && let What::Field { change, commit, .. } = &self.hits[i].what
        {
            out.msgs.push(change(text.to_owned()));
            out.msgs.extend(commit.as_ref().map(|f| f(text.to_owned())));
            out.handled = true;
        }
        out
    }

    pub fn invoke(&mut self, id: Id) -> Output<M> {
        let mut out = Output::default();
        if let Some(i) = self.hit_index(id)
            && !self.hits[i].disabled
        {
            self.activate(i, &mut out);
            out.handled = true;
        }
        out
    }
}

fn quantize(v: f32, min: f32, max: f32, step: f32) -> f32 {
    let v = if step > 0.0 { min + ((v - min) / step).round() * step } else { v };
    v.clamp(min, max)
}

pub(crate) fn snap(r: Rect, scale: f32) -> Rect {
    let s = |v: f32| (v * scale).round() / scale;
    let (x, y) = (s(r.x), s(r.y));
    rect(x, y, s(r.right()) - x, s(r.bottom()) - y)
}

fn bar_len(s: &Scroll) -> f32 {
    (s.view * s.view / (s.view + s.max)).max(28.0)
}

fn bar_rect(view: Rect, s: &Scroll) -> Rect {
    let len = bar_len(s);
    let y = view.y + 4.0 + (view.h - len - 8.0) * if s.max > 0.0 { s.offset / s.max } else { 0.0 };
    rect(view.right() - 9.0, y, 5.0, len)
}

struct MenuRequest<M> {
    owner: Id,
    anchor: Rect,
    options: Vec<(String, M)>,
    selected: usize,
    look: SelectLook,
}

struct Cx<'a, M> {
    st: &'a mut State,
    hits: &'a mut Vec<Hit<M>>,
    acc: &'a mut Vec<Accessible>,
    acc_from: usize,
    t: &'a Theme,
    menu: Option<MenuRequest<M>>,
    popup: bool,
}

#[derive(Clone, Copy)]
struct Inherit {
    clip: Rect,
    group: f32,
    disabled: bool,
    scroller: Option<Id>,
    /// Inside a button or another control with a name.
    control: bool,
}

fn paint_node<M: Clone + 'static>(
    cx: &mut Cx<'_, M>,
    p: &mut Painter<'_>,
    n: &Node<M>,
    l: &Laid,
    at: Point,
    auto_id: Id,
    inh: Inherit,
) {
    let s = &n.style;
    let nid = n.key.unwrap_or(auto_id);
    let disabled = inh.disabled || n.act.disabled;
    let mut full = rect(at.x + l.pos.x, at.y + l.pos.y, l.size.w, l.size.h);

    let mut opacity = s.opacity;
    if n.act.disabled && !inh.disabled {
        opacity *= 0.42;
    }
    if s.enter != 0.0 {
        let t = cx.st.anim_from(nid, ENTER, 0.0, 1.0, 13.0, 0.01);
        opacity *= t;
        full.y += (1.0 - t) * s.enter;
    }
    if opacity <= 0.003 {
        return;
    }
    if full.intersect(inh.clip).is_empty() && s.shadow.is_none() && !l.kids.is_empty() && s.scroll {
        return;
    }

    let wants_hit = n.act.click.is_some()
        || n.act.double.is_some()
        || n.act.right.is_some()
        || n.act.drag.is_some()
        || n.act.hover.is_some()
        || n.act.tip.is_some()
        || n.act.caption
        || n.act.cursor.is_some()
        || s.bg_hover.is_some()
        || s.border_hover.is_some()
        || s.lift != 0.0
        || s.scroll
        || s.block
        || !matches!(
            n.kind,
            Kind::Box
                | Kind::Space
                | Kind::Text { .. }
                | Kind::Icon { .. }
                | Kind::Picture { .. }
                | Kind::Segments { .. }
        );
    let hot = wants_hit && !disabled && cx.st.hovered(nid);
    let pressed = hot && cx.st.press.is_some_and(|(i, ..)| i == nid);
    let hover = if wants_hit { cx.st.anim(nid, HOVER, hot as u8 as f32) } else { 0.0 };
    let press = if wants_hit { cx.st.anim(nid, PRESS, pressed as u8 as f32) } else { 0.0 };
    let group = if n.act.click.is_some() || s.bg_hover.is_some() || s.lift != 0.0 { hover } else { inh.group };
    full.y -= s.lift * (hover - press * 0.6).max(0.0);
    let r = snap(full, p.scale);
    let focused = cx.st.focus == Some(nid);

    if wants_hit {
        cx.hits.push(Hit {
            id: nid,
            rect: r.intersect(inh.clip),
            full: r,
            what: match &n.kind {
                _ if s.block => What::Block,
                _ if s.scroll => What::Scroll,
                Kind::Canvas { pointer: Some(f), .. } => What::Canvas(f.clone()),
                Kind::Slider { min, max, step, change, value, .. } => {
                    What::Slider { value: *value, min: *min, max: *max, step: *step, change: change.clone() }
                }
                Kind::Field(f) => What::Field { change: f.change.clone(), commit: f.commit.clone(), style: f.style },
                Kind::Select { options, selected, .. } => {
                    What::Select { msgs: options.iter().map(|o| o.1.clone()).collect(), selected: *selected }
                }
                Kind::Hotkey { record, .. } => What::Hotkey(record.clone()),
                _ => What::Plain,
            },
            click: n.act.click.clone(),
            double: n.act.double.clone(),
            right: n.act.right.clone(),
            drag: n.act.drag.clone(),
            hover: n.act.hover.clone(),
            disabled,
            focusable: (n.act.focusable
                || matches!(n.kind, Kind::Slider { .. } | Kind::Field(_) | Kind::Select { .. } | Kind::Hotkey { .. }))
                && !disabled,
            cursor: match n.kind {
                Kind::Field(_) => Some(Cursor::Text),
                Kind::Slider { .. } | Kind::Select { .. } | Kind::Hotkey { .. } => Some(Cursor::Hand),
                _ => n.act.cursor,
            },
            tip: n.act.tip.clone(),
            caption: n.act.caption,
            popup: cx.popup,
            scroller: inh.scroller,
        });
    }
    if s.block {
        cx.acc_from = cx.acc.len();
    }
    let known = cx.acc.len();
    describe(cx, n, nid, r.intersect(inh.clip), disabled, inh.control);
    let control = inh.control || cx.acc.len() > known && !matches!(cx.acc[known].role, Role::Dialog | Role::Image);

    let inner = |cx: &mut Cx<'_, M>, p: &mut Painter<'_>| {
        if let Some(sh) = s.shadow {
            let mut sh = sh;
            sh.blur *= 1.0 + hover * 0.35 * (s.lift != 0.0) as u8 as f32;
            p.shadow(r, s.radius, sh);
        }
        match (&s.bg, s.bg_hover) {
            (Fill::Solid(base), Some(h)) => {
                p.fill_round(r, s.radius, base.mix(h, hover).mix(s.bg_press.unwrap_or(h), press));
            }
            (base, h) => {
                p.fill_round(r, s.radius, base.clone());
                if let Some(h) = h {
                    p.fill_round(r, s.radius, h.fade(hover).mix(s.bg_press.unwrap_or(h).fade(hover.max(press)), press));
                }
            }
        }
        let ns = NodeState { hover, press, focus: focused, time: cx.st.now, still: cx.st.reduced_motion };
        paint_kind(cx, p, n, l, nid, r, ns, group, disabled);

        let (mut kid_at, mut clip) = (pt(full.x, full.y), inh.clip);
        let mut scroller = inh.scroller;
        let mut bar = None;
        if s.scroll {
            let view_h = (l.size.h - s.pad.h()).max(0.0);
            let max = (l.content_h - view_h).max(0.0);
            let e = cx.st.scrolls.entry(nid).or_default();
            e.max = max;
            e.view = r.h;
            e.target = e.target.clamp(0.0, max);
            let (dt, still) = (cx.st.dt, cx.st.reduced_motion);
            if (e.offset - e.target).abs() < 0.4 || still || e.grab.is_some() {
                e.offset = e.target;
            } else {
                e.offset += (e.target - e.offset) * (1.0 - (-dt * 20.0).exp());
                cx.st.animating = true;
            }
            e.offset = e.offset.clamp(0.0, max);
            kid_at.y -= (e.offset * p.scale).round() / p.scale;
            bar = Some(*e);
            scroller = Some(nid);
        }
        if s.scroll || s.clip {
            clip = clip.intersect(r);
        }
        let down = Inherit { clip, group, disabled, scroller, control };
        let kids = |cx: &mut Cx<'_, M>, p: &mut Painter<'_>| {
            for (i, (k, kl)) in n.kids.iter().zip(&l.kids).enumerate() {
                let kr = rect(kid_at.x + kl.pos.x, kid_at.y + kl.pos.y, kl.size.w, kl.size.h);
                // Skip what is scrolled out of view, but keep it reachable with the Tab key.
                if (s.scroll || s.clip) && kr.inflate(60.0).intersect(clip).is_empty() && !k.has_focusable() {
                    continue;
                }
                paint_node(cx, p, k, kl, kid_at, child_id(nid, i), down);
            }
        };
        if s.scroll || s.clip {
            if s.radius > 0.0 { p.clip_round(r, s.radius, |p| kids(cx, p)) } else { p.clip_rect(r, |p| kids(cx, p)) }
        } else {
            kids(cx, p);
        }
        if let Some(b) = bar
            && b.max > 0.5
        {
            let near = cx.st.mouse.is_some_and(|m| r.contains(m) && m.x > r.right() - 18.0) || b.grab.is_some();
            let a = cx.st.anim(
                nid,
                BAR,
                if near {
                    1.0
                } else if hot {
                    0.45
                } else {
                    0.18
                },
            );
            let mut q = bar_rect(r, &b);
            q.x -= a.max(0.45) * 2.0 - 0.9;
            q.w += a.max(0.45) * 2.0 - 0.9;
            p.fill_round(q, q.w / 2.0, cx.t.text3.with_alpha(0.25 + 0.5 * a));
        }
        if s.border > 0.0 {
            let c = match (&s.border_fill, s.border_hover) {
                (Fill::Solid(a), Some(h)) => Fill::Solid(a.mix(h, hover)),
                (f, _) => f.clone(),
            };
            p.stroke_round(r, s.radius, s.border, c);
        }
        if focused && cx.st.focus_visible && !matches!(n.kind, Kind::Field(_) | Kind::Hotkey { .. }) && !s.scroll {
            p.ring(r, s.radius.max(6.0), 1.5, 2.0, cx.t.accent_text);
        }
    };
    if opacity < 0.999 { p.group(opacity, |p| inner(cx, p)) } else { inner(cx, p) }
}

impl<M> Node<M> {
    fn has_focusable(&self) -> bool {
        self.act.focusable
            || matches!(self.kind, Kind::Slider { .. } | Kind::Field(_) | Kind::Select { .. } | Kind::Hotkey { .. })
            || self.kids.iter().any(|k| k.has_focusable())
    }
}

fn describe<M>(cx: &mut Cx<'_, M>, n: &Node<M>, nid: Id, r: Rect, disabled: bool, in_control: bool) {
    let role = match (&n.kind, n.role) {
        (_, role) if role != Role::None => role,
        (Kind::Text { .. }, _) => Role::Label,
        (Kind::Toggle { .. }, _) => Role::Toggle,
        (Kind::Slider { .. }, _) => Role::Slider,
        (Kind::Field(_), _) => Role::Field,
        (Kind::Select { .. }, _) => Role::Select,
        (Kind::Hotkey { .. }, _) => Role::Field,
        _ => return,
    };
    let find_toggle = || {
        if let Kind::Toggle { on, .. } = n.kind {
            return Some(on);
        }
        n.kids.iter().find_map(|k| if let Kind::Toggle { on, .. } = k.kind { Some(on) } else { None })
    };
    let focusable = n.act.focusable
        || matches!(n.kind, Kind::Slider { .. } | Kind::Field(_) | Kind::Select { .. } | Kind::Hotkey { .. });
    cx.acc.push(Accessible {
        id: nid,
        role,
        label: n.text_content().unwrap_or_default().to_owned(),
        value: match &n.kind {
            Kind::Field(f) => Some(f.value.clone()),
            Kind::Hotkey { value, .. } => Some(value.clone()),
            Kind::Select { options, selected, .. } => options.get(*selected).map(|o| o.0.clone()),
            _ => None,
        },
        checked: match role {
            Role::Toggle => find_toggle().or(Some(n.selected)),
            Role::Radio | Role::Tab => Some(n.selected),
            _ => None,
        },
        range: if let Kind::Slider { value, min, max, .. } = n.kind { Some((value, min, max)) } else { None },
        rect: r,
        disabled,
        focusable,
        clickable: n.act.click.is_some(),
        inside: in_control && !focusable && n.act.click.is_none(),
    });
}

#[allow(clippy::too_many_arguments)]
fn paint_kind<M: Clone + 'static>(
    cx: &mut Cx<'_, M>,
    p: &mut Painter<'_>,
    n: &Node<M>,
    l: &Laid,
    nid: Id,
    r: Rect,
    ns: NodeState,
    group: f32,
    disabled: bool,
) {
    let inner = r.inset(n.style.pad);
    match &n.kind {
        Kind::Box | Kind::Space => {}
        Kind::Text { color, hover, .. } => {
            if let Some(b) = &l.block {
                let c = hover.map_or(*color, |h| color.mix(h, group));
                p.text_block(b, pt(inner.x, inner.y + ((inner.h - b.size.h) / 2.0).max(0.0)), c);
            }
        }
        Kind::Icon { icon, size, color, hover, weight } => {
            let c = hover.map_or(*color, |h| color.mix(h, group));
            let q = rect(inner.x + (inner.w - size) / 2.0, inner.y + (inner.h - size) / 2.0, *size, *size);
            p.icon(*icon, snap(q, p.scale), c, *weight);
        }
        Kind::Picture { image, cover, radius } => {
            if *cover {
                p.image_cover(image, inner, *radius);
            } else {
                p.image_contain(image, inner, *radius);
            }
        }
        Kind::Canvas { paint, .. } => {
            paint(p, inner, ns);
            if std::mem::take(&mut p.again) && !ns.still {
                cx.st.animating = true;
            }
        }
        Kind::Toggle { on, look } => {
            let v = cx.st.anim_from(nid, VALUE, *on as u8 as f32, *on as u8 as f32, 20.0, 0.004);
            let q = rect(inner.x, inner.center().y - 11.0, 40.0, 22.0);
            p.fill_round(q, 11.0, look.off.mix(look.on, v));
            p.stroke_round(q, 11.0, 1.0, look.line.fade(1.0 - v));
            let d = 14.0 + 2.0 * group.max(ns.hover);
            let c = pt(q.x + 11.0 + 18.0 * v, q.center().y);
            p.fill_ellipse(rect(c.x - d / 2.0, c.y - d / 2.0, d, d), look.knob.mix(look.knob_on, v));
        }
        Kind::Segments { selected, thumb, line, radius } => {
            if let Some(k) = l.kids.get(*selected) {
                let x = cx.st.anim_from(nid, VALUE, k.pos.x, k.pos.x, 22.0, 0.3);
                let w = cx.st.anim_from(nid, VALUE2, k.size.w, k.size.w, 22.0, 0.3);
                let q = rect(r.x + x, r.y + k.pos.y, w, k.size.h);
                p.shadow(q, *radius, crate::painter::Shadow { blur: 6.0, dy: 1.5, color: cx.t.shadow.color.fade(0.6) });
                p.fill_round(q, *radius, thumb.clone());
                p.stroke_round(q, *radius, 1.0, *line);
            }
        }
        Kind::Slider { value, min, max, look, .. } => {
            let f = ((value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0);
            let f = cx.st.anim_from(nid, VALUE, f, f, 40.0, 0.002);
            let cy = r.center().y;
            let track = rect(r.x + 2.0, cy - 2.0, r.w - 4.0, 4.0);
            let x = r.x + 8.0 + (r.w - 16.0) * f;
            p.fill_round(track, 2.0, look.track);
            p.fill_round(rect(track.x, track.y, x - track.x, 4.0), 2.0, look.fill);
            let d = 16.0 + 2.0 * ns.hover;
            let knob = rect(x - d / 2.0, cy - d / 2.0, d, d);
            p.shadow(knob, d / 2.0, crate::painter::Shadow { blur: 5.0, dy: 1.0, color: Color::rgba(0x000000, 0.3) });
            p.fill_ellipse(knob, look.knob);
            p.stroke_ellipse(knob.inflate(-0.5), 1.0, look.line);
            let dot = 6.0 + 2.0 * ns.hover - 1.5 * ns.press;
            p.fill_ellipse(rect(x - dot / 2.0, cy - dot / 2.0, dot, dot), look.fill);
        }
        Kind::Field(f) => paint_field(cx, p, f, nid, r, ns),
        Kind::Hotkey { value, look, prompt, .. } => {
            let on = cx.st.anim(nid, VALUE, ns.focus as u8 as f32);
            p.fill_round(r, 9.0, look.bg.mix(look.bg_focus, on));
            p.stroke_round(r, 9.0, 1.0 + on * 0.5, look.line.mix(look.line_focus, on.max(ns.hover * 0.35)));
            if ns.focus {
                p.text(
                    prompt,
                    &TextStyle { max_lines: 1, ..TextStyle::new(12.5, 500) },
                    r.inset(Edges::xy(11.0, 0.0)),
                    look.line_focus,
                );
            } else if value.is_empty() {
                p.text("—", &TextStyle::new(13.0, 400), r.inset(Edges::xy(11.0, 0.0)), look.hint);
            } else {
                keycaps(p, value, pt(r.x + 7.0, r.center().y), look.text, look.bg_focus, look.line);
            }
        }
        Kind::Select { options, selected, look } => {
            let open = cx.st.open == Some(nid) && !disabled;
            let on = cx.st.anim(nid, VALUE, open as u8 as f32);
            let f = &look.field;
            if n.kids.is_empty() {
                p.fill_round(r, 9.0, f.bg.mix(look.hover, ns.hover.max(on)));
                p.stroke_round(r, 9.0, 1.0, f.line.mix(f.line_focus, on));
                if let Some((label, _)) = options.get(*selected) {
                    let st = TextStyle { max_lines: 1, ..TextStyle::new(13.5, 400) };
                    p.text(label, &st, rect(r.x + 12.0, r.y, r.w - 40.0, r.h), f.text);
                }
                p.icon(crate::Icon::ChevronDown, rect(r.right() - 25.0, r.center().y - 7.0, 14.0, 14.0), f.hint, 2.2);
            }
            if open {
                cx.menu = Some(MenuRequest {
                    owner: nid,
                    anchor: r,
                    options: options.clone(),
                    selected: *selected,
                    look: look.clone(),
                });
            }
        }
    }
}

/// Keyboard shortcut drawn as key caps. Returns the total width.
pub fn keycaps(p: &mut Painter<'_>, value: &str, at: Point, text: Color, bg: Color, line: Color) -> f32 {
    let st = TextStyle::new(11.5, 600);
    let mut x = at.x;
    for part in value.split('+') {
        let label = match part {
            "PrintScreen" => "Print Screen",
            other => other,
        };
        let b = p.block(label, &st, f32::INFINITY);
        let w = (b.size.w + 12.0).max(22.0);
        let r = snap(rect(x, at.y - 10.5, w, 21.0), p.scale);
        p.fill_round(r, 5.5, bg);
        p.stroke_round(r, 5.5, 1.0, line);
        p.hairline(pt(r.x + 5.0, r.bottom() - 1.0), pt(r.right() - 5.0, r.bottom() - 1.0), 1.0, line);
        p.text_block(&b, pt(r.x + (r.w - b.size.w) / 2.0, r.y + (r.h - b.size.h) / 2.0 - 0.5), text);
        x += w + 4.0;
    }
    x - 4.0 - at.x
}

fn paint_field<M>(cx: &mut Cx<'_, M>, p: &mut Painter<'_>, f: &FieldSpec<M>, nid: Id, r: Rect, ns: NodeState) {
    let now = cx.st.now;
    let e = cx.st.edits.entry(nid).or_insert_with(|| {
        let mut edit = TextEdit::new(&f.value, false);
        edit.max_len = f.max_len;
        Edit { edit, synced: f.value.clone(), before: f.value.clone(), scroll_x: 0.0, blink: now }
    });
    // The application changed the value by itself (reset, normalization, policy).
    if e.synced != f.value {
        if e.edit.text() != f.value {
            e.edit.set_text(&f.value);
        }
        if !ns.focus {
            e.before = f.value.clone();
        }
        e.synced = f.value.clone();
    }
    let value = e.edit.text();
    let b = p.block(&value, &f.style, f32::INFINITY);
    let caret = b.caret(e.edit.caret as u32);
    let area = r.inset(Edges::xy(11.0, 0.0));
    if ns.focus {
        if caret.x - e.scroll_x > area.w - 2.0 {
            e.scroll_x = caret.x - area.w + 2.0;
        }
        e.scroll_x = e.scroll_x.min(caret.x).min((b.size.w - area.w + 4.0).max(0.0)).max(0.0);
    } else {
        e.scroll_x = 0.0;
    }
    let (sx, (a, z), at) = (e.scroll_x, e.edit.selection(), e.edit.caret);
    let blink = ((now - e.blink) % 1.06) < 0.53;
    let look = &f.look;
    let on = cx.st.anim(nid, VALUE, ns.focus as u8 as f32);
    p.fill_round(r, 9.0, look.bg.mix(look.bg_focus, on));
    p.stroke_round(r, 9.0, 1.0 + on * 0.5, look.line.mix(look.line_focus, on.max(ns.hover * 0.35)));
    p.clip_rect(area.inflate(1.0), |p| {
        let y = r.y + (r.h - b.size.h) / 2.0;
        if ns.focus && a != z {
            for q in b.range(a as u32, z as u32) {
                p.fill_round(rect(area.x + q.x - sx, y + q.y, q.w, q.h), 3.0, look.selection);
            }
        }
        if value.is_empty() {
            let hint = TextStyle { max_lines: 1, ..f.style };
            p.text(&f.hint, &hint, area, look.hint);
        } else {
            p.text_block(&b, pt(area.x - sx, y), look.text);
        }
        if ns.focus && a == z && (blink || cx.st.reduced_motion) {
            let c = if value.is_empty() { p.block("|", &f.style, f32::INFINITY).size.h } else { caret.h };
            let _ = at;
            let q = snap(rect(area.x + caret.x - sx, r.y + (r.h - c) / 2.0 + 1.0, 1.5, c - 2.0), p.scale);
            p.fill_rect(q, look.line_focus);
        }
    });
    if ns.focus && !cx.st.reduced_motion {
        cx.st.wake_in(0.27);
    }
}

fn paint_menu<M: Clone + 'static>(cx: &mut Cx<'_, M>, p: &mut Painter<'_>, m: MenuRequest<M>, full: Rect) {
    let item_h = 34.0;
    let st = TextStyle { max_lines: 1, ..TextStyle::new(13.5, 400) };
    let widest = m.options.iter().map(|(l, _)| p.block(l, &st, f32::INFINITY).size.w).fold(0.0, f32::max);
    let w = (widest + 58.0).max(m.anchor.w).min(full.w - 16.0);
    let h = item_h * m.options.len() as f32 + 10.0;
    let below = m.anchor.bottom() + 5.0;
    let up = below + h > full.bottom() - 8.0 && m.anchor.y - h - 5.0 > 0.0;
    let y = if up { m.anchor.y - h - 5.0 } else { below };
    let a = cx.st.anim_from(m.owner ^ 0x4D45, ENTER, 0.0, 1.0, 24.0, 0.01);
    let slide = (1.0 - a) * if up { 5.0 } else { -5.0 };
    // It opens towards the middle of the window.
    let x = if m.anchor.center().x < full.center().x { m.anchor.x } else { m.anchor.right() - w };
    let r = snap(rect(x, y, w, h).clamp_into(full.inflate(-8.0)).offset(0.0, slide), p.scale);
    cx.hits.push(Hit {
        id: m.owner ^ 0x4D,
        rect: r,
        full: r,
        what: What::Plain,
        click: None,
        double: None,
        right: None,
        drag: None,
        hover: None,
        disabled: false,
        focusable: false,
        cursor: Some(Cursor::Arrow),
        tip: None,
        caption: false,
        popup: true,
        scroller: None,
    });
    let look = &m.look;
    p.group(a, |p| {
        p.shadow(r, 11.0, look.shadow);
        p.fill_round(r, 11.0, look.menu);
        p.stroke_round(r, 11.0, 1.0, look.menu_line);
        for (i, (label, msg)) in m.options.iter().enumerate() {
            let q = rect(r.x + 5.0, r.y + 5.0 + i as f32 * item_h, r.w - 10.0, item_h);
            let iid = child_id(m.owner ^ 0x4954, i);
            if cx.st.hovered(iid) && cx.st.mouse.is_some_and(|m| q.contains(m)) {
                cx.st.menu_index = i;
            }
            let t = cx.st.anim(iid, HOVER, (cx.st.menu_index == i) as u8 as f32);
            p.fill_round(q, 7.0, look.hover.fade(t));
            let on = i == m.selected;
            p.text(
                label,
                &TextStyle { weight: if on { 600 } else { 400 }, ..st },
                rect(q.x + 10.0, q.y, q.w - 38.0, q.h),
                look.field.text,
            );
            if on {
                p.icon(crate::Icon::Check, rect(q.right() - 24.0, q.center().y - 7.5, 15.0, 15.0), look.check, 2.4);
            }
            cx.acc.push(Accessible {
                id: iid,
                role: Role::Radio,
                label: label.clone(),
                value: None,
                checked: Some(on),
                range: None,
                rect: q,
                disabled: false,
                focusable: true,
                clickable: true,
                inside: false,
            });
            cx.hits.push(Hit {
                id: iid,
                rect: q,
                full: q,
                what: What::Plain,
                click: Some(msg.clone()),
                double: None,
                right: None,
                drag: None,
                hover: None,
                disabled: false,
                focusable: false,
                cursor: Some(Cursor::Hand),
                tip: None,
                caption: false,
                popup: true,
                scroller: None,
            });
        }
    });
}
