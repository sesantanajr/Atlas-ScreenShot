//! Annotations over a picture: the model, the mouse and keyboard interaction and the drawing. The capture overlay and the
//! editor use the same code, and the exported file is drawn by the same function that draws the screen.
//!
//! All coordinates are pixels of the picture.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use atlas_core::settings::Settings;
use atlas_core::state::State;
use atlas_ui::edit::{Move, TextEdit};
use atlas_ui::*;

use crate::strings::T;
use crate::style::Style;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Select,
    Arrow,
    Rect,
    Ellipse,
    Line,
    Pen,
    Marker,
    Text,
    Step,
    Blur,
    Pixelate,
    Redact,
    Spot,
    Ruler,
}

impl Tool {
    pub const ALL: [Tool; 14] = [
        Tool::Select,
        Tool::Arrow,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Line,
        Tool::Pen,
        Tool::Marker,
        Tool::Text,
        Tool::Step,
        Tool::Blur,
        Tool::Pixelate,
        Tool::Redact,
        Tool::Spot,
        Tool::Ruler,
    ];

    /// Icon, name and letter that selects it. The letters are the ones of 1.x.
    pub fn info(self) -> (Icon, T, char) {
        match self {
            Tool::Select => (Icon::MousePointer2, T::ToolSelect, 'V'),
            Tool::Arrow => (Icon::ArrowUpRight, T::ToolArrow, 'A'),
            Tool::Rect => (Icon::Square, T::ToolRect, 'R'),
            Tool::Ellipse => (Icon::Circle, T::ToolEllipse, 'E'),
            Tool::Line => (Icon::Slash, T::ToolLine, 'L'),
            Tool::Pen => (Icon::Pencil, T::ToolPen, 'P'),
            Tool::Marker => (Icon::Highlighter, T::ToolMarker, 'H'),
            Tool::Text => (Icon::Type, T::ToolTextTool, 'T'),
            Tool::Step => (Icon::ListOrdered, T::ToolStep, 'S'),
            Tool::Blur => (Icon::Droplets, T::ToolBlur, 'B'),
            Tool::Pixelate => (Icon::Mosaic, T::ToolPixelate, 'X'),
            Tool::Redact => (Icon::RectangleEllipsis, T::ToolRedact, 'K'),
            Tool::Spot => (Icon::Lightbulb, T::ToolSpot, 'D'),
            Tool::Ruler => (Icon::Ruler, T::ToolRuler, 'M'),
        }
    }

    pub fn from_key(vk: u16) -> Option<Tool> {
        Tool::ALL.into_iter().find(|t| t.info().2 as u16 == vk)
    }

    pub fn from_name(s: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|t| format!("{t:?}") == s)
    }

    pub fn has_color(self) -> bool {
        !matches!(self, Tool::Select | Tool::Blur | Tool::Pixelate | Tool::Spot)
    }

    /// Tools that change what is under them instead of drawing something.
    pub fn is_effect(self) -> bool {
        matches!(self, Tool::Blur | Tool::Pixelate)
    }

    /// Smallest size, largest size and the step between two of them, in DIP: the thickness of a line or the strength of
    /// an effect.
    pub fn sizes(self) -> Option<(f32, f32, f32)> {
        match self {
            Tool::Select | Tool::Spot | Tool::Redact => None,
            t if t.is_effect() => Some((4.0, 28.0, 1.0)),
            _ => Some((1.0, 18.0, 0.5)),
        }
    }

    pub fn has_width(self) -> bool {
        self.sizes().is_some()
    }

    pub fn has_fill(self) -> bool {
        matches!(self, Tool::Rect | Tool::Ellipse | Tool::Text)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Arrow(Point, Point),
    Line(Point, Point),
    Ruler(Point, Point),
    Rect(Rect),
    Ellipse(Rect),
    Pen(Rc<Vec<Point>>),
    Marker(Rc<Vec<Point>>),
    Text(Point, String),
    Step(Point, u32),
    Blur(Rect),
    Pixelate(Rect),
    Redact(Rect),
    Spot(Rect),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: u32,
    pub shape: Shape,
    pub color: Color,
    /// Thickness of a line or strength of an effect, in DIP.
    pub width: f32,
    pub filled: bool,
}

/// Sums up what was painted, to know when an effect over it has to be made again.
struct Trace(DefaultHasher);

impl Trace {
    fn add(&mut self, numbers: &[f32]) {
        numbers.iter().for_each(|n| n.to_bits().hash(&mut self.0));
    }

    fn rect(&mut self, r: Rect) {
        self.add(&[r.x, r.y, r.w, r.h]);
    }

    fn item(&mut self, i: &Item) {
        std::mem::discriminant(&i.shape).hash(&mut self.0);
        self.add(&[i.color.r, i.color.g, i.color.b, i.color.a, i.width, i.filled as u8 as f32]);
        match &i.shape {
            Shape::Arrow(a, b) | Shape::Line(a, b) | Shape::Ruler(a, b) => self.add(&[a.x, a.y, b.x, b.y]),
            Shape::Pen(v) | Shape::Marker(v) => v.iter().for_each(|p| self.add(&[p.x, p.y])),
            Shape::Text(p, s) => {
                self.add(&[p.x, p.y]);
                s.hash(&mut self.0);
            }
            Shape::Step(p, n) => self.add(&[p.x, p.y, *n as f32]),
            Shape::Rect(r)
            | Shape::Ellipse(r)
            | Shape::Blur(r)
            | Shape::Pixelate(r)
            | Shape::Redact(r)
            | Shape::Spot(r) => self.rect(*r),
        }
    }
}

impl Shape {
    pub fn tool(&self) -> Tool {
        match self {
            Shape::Arrow(..) => Tool::Arrow,
            Shape::Line(..) => Tool::Line,
            Shape::Ruler(..) => Tool::Ruler,
            Shape::Rect(_) => Tool::Rect,
            Shape::Ellipse(_) => Tool::Ellipse,
            Shape::Pen(_) => Tool::Pen,
            Shape::Marker(_) => Tool::Marker,
            Shape::Text(..) => Tool::Text,
            Shape::Step(..) => Tool::Step,
            Shape::Blur(_) => Tool::Blur,
            Shape::Pixelate(_) => Tool::Pixelate,
            Shape::Redact(_) => Tool::Redact,
            Shape::Spot(_) => Tool::Spot,
        }
    }

    fn rect(&self) -> Option<Rect> {
        match self {
            Shape::Rect(r)
            | Shape::Ellipse(r)
            | Shape::Blur(r)
            | Shape::Pixelate(r)
            | Shape::Redact(r)
            | Shape::Spot(r) => Some(*r),
            _ => None,
        }
    }

    fn with_rect(&self, n: Rect) -> Shape {
        match self {
            Shape::Rect(_) => Shape::Rect(n),
            Shape::Ellipse(_) => Shape::Ellipse(n),
            Shape::Blur(_) => Shape::Blur(n),
            Shape::Pixelate(_) => Shape::Pixelate(n),
            Shape::Redact(_) => Shape::Redact(n),
            Shape::Spot(_) => Shape::Spot(n),
            s => s.clone(),
        }
    }

    pub fn moved(&self, dx: f32, dy: f32) -> Shape {
        let m = |p: &Point| p.offset(dx, dy);
        match self {
            Shape::Arrow(a, b) => Shape::Arrow(m(a), m(b)),
            Shape::Line(a, b) => Shape::Line(m(a), m(b)),
            Shape::Ruler(a, b) => Shape::Ruler(m(a), m(b)),
            Shape::Pen(v) => Shape::Pen(Rc::new(v.iter().map(m).collect())),
            Shape::Marker(v) => Shape::Marker(Rc::new(v.iter().map(m).collect())),
            Shape::Text(p, s) => Shape::Text(m(p), s.clone()),
            Shape::Step(p, n) => Shape::Step(m(p), *n),
            s => s.with_rect(s.rect().unwrap().offset(dx, dy)),
        }
    }
}

pub fn distance_to_segment(p: Point, a: Point, b: Point) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = dx * dx + dy * dy;
    let t = if len == 0.0 { 0.0 } else { (((p.x - a.x) * dx + (p.y - a.y) * dy) / len).clamp(0.0, 1.0) };
    p.distance(pt(a.x + t * dx, a.y + t * dy))
}

fn bounds_of(points: &[Point]) -> Rect {
    let mut it = points.iter();
    let Some(f) = it.next() else { return Rect::default() };
    let (mut l, mut t, mut r, mut b) = (f.x, f.y, f.x, f.y);
    for p in it {
        l = l.min(p.x);
        t = t.min(p.y);
        r = r.max(p.x);
        b = b.max(p.y);
    }
    rect(l, t, r - l, b - t)
}

/// Radius of the disc of a number, in DIP.
pub fn step_radius(width: f32) -> f32 {
    (9.6 + 1.6 * width).max(11.5)
}

/// A veil of the same color goes this much further than the disc.
const VEIL: f32 = 1.3;

/// A number that was just placed appears with a pulse, only on the screen.
#[derive(Clone, Copy)]
struct Pulse {
    id: u32,
    /// Time of the first frame with it.
    since: Option<f64>,
    /// From 0, just placed, to 1, at rest.
    t: f32,
}

const PULSE: f64 = 0.42;

#[derive(Clone, Debug)]
enum Drag {
    Create { id: u32, start: Point },
    Move { id: u32, start: Point, orig: Shape, moved: bool },
    Handle { id: u32, handle: usize, start: Point, orig: Item, moved: bool },
    Caret,
}

/// The history as it was before a drag, which may still come to nothing.
struct Before {
    steps: usize,
    redo: Vec<Vec<Item>>,
    changes: u64,
}

struct Editing {
    id: u32,
    edit: TextEdit,
    /// The item was created by this edit: an empty text removes it without a trace.
    new: bool,
    before: Vec<Item>,
}

/// What the picture needs to draw any object.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// How dark it gets around a spotlight.
    pub dim: f32,
    /// Pixels of the picture per DIP: 1.5 for a capture made at 150%.
    pub unit: f32,
}

impl Look {
    pub fn of(s: &Settings, unit: f32) -> Look {
        Look { dim: s.dim_opacity as f32, unit }
    }
}

pub struct Markup {
    pub items: Vec<Item>,
    undo: Vec<Vec<Item>>,
    redo: Vec<Vec<Item>>,
    /// How many changes were made. Undoing one of them does not take it back.
    pub changes: u64,
    pub tool: Tool,
    pub style: Style,
    /// The style that the others already know: only what changed since then is remembered.
    pub shared: Style,
    pub first_step: u32,
    pub look: Look,
    pub selected: Option<u32>,
    drag: Option<Drag>,
    before: Option<Before>,
    editing: Option<Editing>,
    next_id: u32,
    /// Last style change, to merge the ones made by dragging a slider into one undo step.
    merging: Option<(u32, u8)>,
    /// Size of each text, measured when it is drawn.
    sizes: RefCell<HashMap<u32, Size>>,
    pulse: Cell<Option<Pulse>>,
}

const MAX_UNDO: usize = 200;

impl Markup {
    pub fn new(look: Look) -> Markup {
        Markup {
            items: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            changes: 0,
            tool: Tool::Select,
            style: Style::default(),
            shared: Style::default(),
            first_step: 1,
            look,
            selected: None,
            drag: None,
            before: None,
            editing: None,
            next_id: 1,
            merging: None,
            sizes: RefCell::new(HashMap::new()),
            pulse: Cell::new(None),
        }
    }

    /// Starts with the tool and the style that were used last time.
    pub fn from_settings(s: &Settings, last: &State, unit: f32) -> Markup {
        let style = Style::new(s, &last.marks);
        Markup {
            tool: Tool::from_name(&last.last_tool).unwrap_or(Tool::Select),
            style,
            shared: style,
            first_step: s.default_step_start_number.max(1) as u32,
            ..Markup::new(Look::of(s, unit))
        }
    }

    /// Goes on over other objects, without a history.
    pub fn continued(&self, items: Vec<Item>) -> Markup {
        let mut m = Markup { first_step: self.first_step, ..Markup::new(self.look) };
        m.take_over(self);
        m.load(items);
        m
    }

    /// The tool and the style are of the person, and not of what is on the table.
    pub fn take_over(&mut self, m: &Markup) {
        (self.tool, self.style, self.shared) = (m.tool, m.style, m.shared);
    }

    /// Starts from objects drawn somewhere else.
    pub fn load(&mut self, items: Vec<Item>) {
        self.next_id = items.iter().map(|i| i.id + 1).max().unwrap_or(1);
        self.items = items;
    }

    pub fn can_undo(&self) -> bool {
        // What is being typed only goes to the history when it ends, and undoing ends it.
        let typed = |e: &Editing| self.items != e.before && !(e.new && e.edit.text().trim().is_empty());
        !self.undo.is_empty() || self.editing.as_ref().is_some_and(typed)
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn is_editing_text(&self) -> bool {
        self.editing.is_some()
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    fn checkpoint(&mut self, before: Vec<Item>) {
        self.merging = None;
        if self.undo.len() == MAX_UNDO {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.changed();
    }

    /// From here on, what was undone cannot be redone.
    pub fn changed(&mut self) {
        self.redo.clear();
        self.changes += 1;
    }

    fn snapshot(&mut self) {
        let now = self.items.clone();
        self.checkpoint(now);
    }

    /// The step of the history of a drag, that `take_back` undoes without a trace.
    fn begin(&mut self, before: Vec<Item>) {
        let steps = self.undo.len().min(MAX_UNDO - 1);
        self.before = Some(Before { steps, redo: std::mem::take(&mut self.redo), changes: self.changes });
        self.checkpoint(before);
    }

    fn take_back(&mut self) {
        let Some(b) = self.before.take() else { return };
        if let Some(old) = self.undo.drain(b.steps.min(self.undo.len())..).next() {
            self.items = old;
        }
        (self.redo, self.changes) = (b.redo, b.changes);
        self.keep_selection();
    }

    pub fn undo(&mut self) {
        self.finish_text();
        self.drag = None;
        if let Some(old) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.items, old));
            self.keep_selection();
        }
        self.merging = None;
    }

    pub fn redo(&mut self) {
        self.finish_text();
        self.drag = None;
        if let Some(new) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.items, new));
            self.keep_selection();
        }
        self.merging = None;
    }

    fn keep_selection(&mut self) {
        if self.selected.is_some_and(|id| self.item(id).is_none()) {
            self.selected = None;
        }
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    fn item_mut(&mut self, id: u32) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn selected_item(&self) -> Option<&Item> {
        self.item(self.selected?)
    }

    /// The tool whose options must be shown: the one of the selected object or the active one.
    pub fn context(&self) -> Tool {
        self.selected_item().map_or(self.tool, |i| i.shape.tool())
    }

    pub fn choose(&mut self, t: Tool) {
        self.finish_text();
        self.tool = t;
        self.selected = None;
    }

    // ---- Style ---------------------------------------------------------------------------------------------------

    pub fn current_color(&self) -> Color {
        let next = self.style.color(self.context());
        self.selected_item().filter(|i| i.shape.tool().has_color()).map_or(next, |i| i.color)
    }

    /// Thickness or strength, whatever the current tool has.
    pub fn current_width(&self) -> f32 {
        let next = self.style.size(self.context());
        self.selected_item().filter(|i| i.shape.tool().has_width()).map_or(next, |i| i.width)
    }

    pub fn current_fill(&self) -> bool {
        let next = self.style.fill(self.context());
        self.selected_item().filter(|i| i.shape.tool().has_fill()).map_or(next, |i| i.filled)
    }

    fn restyle(&mut self, kind: u8, f: impl Fn(&mut Item)) {
        let Some(id) = self.selected else { return };
        let Some(mut new) = self.item(id).cloned() else { return };
        f(&mut new);
        if self.item(id) == Some(&new) {
            return;
        }
        if self.merging != Some((id, kind)) && self.editing.is_none() {
            self.snapshot();
            self.merging = Some((id, kind));
        }
        *self.item_mut(id).unwrap() = new;
    }

    pub fn set_color(&mut self, c: Color) {
        *self.style.color_mut(self.context()) = c;
        self.restyle(0, |i| {
            if i.shape.tool().has_color() {
                i.color = c;
            }
        });
    }

    /// Thicker or thinner, stronger or weaker: one step for each notch of the wheel.
    pub fn grow(&mut self, steps: f32) {
        let now = self.current_width();
        if let Some((min, max, _)) = self.context().sizes() {
            // A text made bigger by its handle may be over the limit already.
            self.set_width((now + steps).clamp(min, max.max(now)));
        }
    }

    pub fn set_width(&mut self, w: f32) {
        *self.style.size_mut(self.context()) = w;
        self.restyle(1, |i| {
            if i.shape.tool().has_width() {
                i.width = w;
            }
        });
    }

    pub fn set_fill(&mut self, f: bool) {
        *self.style.fill_mut(self.context()) = f;
        self.restyle(2, |i| {
            if i.shape.tool().has_fill() {
                i.filled = f;
            }
        });
    }

    /// Number of the next step: continues from the highest one on the picture.
    pub fn next_step(&self) -> u32 {
        let used = self.items.iter().filter_map(|i| if let Shape::Step(_, n) = i.shape { Some(n) } else { None }).max();
        used.map_or(self.first_step, |n| n + 1)
    }

    /// Restarts the count: the steps already placed are renumbered from `n`.
    pub fn set_first_step(&mut self, n: u32) {
        self.first_step = n.clamp(1, 999);
        let mut k = self.first_step;
        if self.items.iter().any(|i| matches!(i.shape, Shape::Step(..))) {
            if self.merging != Some((0, 3)) {
                self.snapshot();
                self.merging = Some((0, 3));
            }
            for i in &mut self.items {
                if let Shape::Step(_, v) = &mut i.shape {
                    *v = k;
                    k += 1;
                }
            }
        }
    }

    // ---- Objects -------------------------------------------------------------------------------------------------

    pub fn delete_selected(&mut self) -> bool {
        let Some(id) = self.selected.take() else { return false };
        if self.item(id).is_none() {
            return false;
        }
        self.snapshot();
        self.items.retain(|i| i.id != id);
        true
    }

    pub fn duplicate_selected(&mut self) -> bool {
        let Some(mut new) = self.selected_item().cloned() else { return false };
        self.snapshot();
        let d = 14.0 * self.look.unit;
        new.id = self.take_id();
        new.shape = new.shape.moved(d, d);
        if let Shape::Step(_, n) = &mut new.shape {
            *n = self.next_step();
        }
        self.selected = Some(new.id);
        self.items.push(new);
        true
    }

    /// Moves the selected object in front of (or behind) all the others.
    pub fn reorder_selected(&mut self, front: bool) -> bool {
        let Some(at) = self.selected.and_then(|id| self.items.iter().position(|i| i.id == id)) else { return false };
        let to = if front { self.items.len() - 1 } else { 0 };
        if at != to {
            self.snapshot();
            let i = self.items.remove(at);
            self.items.insert(to, i);
        }
        true
    }

    fn nudge(&mut self, dx: f32, dy: f32) -> bool {
        let Some(id) = self.selected else { return false };
        if self.merging != Some((id, 9)) {
            self.snapshot();
            self.merging = Some((id, 9));
        }
        if let Some(i) = self.item_mut(id) {
            i.shape = i.shape.moved(dx, dy);
        }
        true
    }

    fn take_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    /// Radius of a number with its veil.
    fn reach(&self, i: &Item) -> f32 {
        step_radius(i.width) * VEIL * self.look.unit
    }

    fn text_style(&self, i: &Item) -> TextStyle {
        TextStyle::new((11.0 + 2.6 * i.width) * self.look.unit, 600)
    }

    /// Box of an object, without the thickness of its line.
    pub fn bounds(&self, i: &Item) -> Rect {
        match &i.shape {
            Shape::Arrow(a, b) | Shape::Line(a, b) | Shape::Ruler(a, b) => Rect::from_points(*a, *b),
            Shape::Pen(v) | Shape::Marker(v) => bounds_of(v),
            Shape::Text(p, _) => {
                let s = self.sizes.borrow().get(&i.id).copied().unwrap_or(size(60.0, 24.0));
                rect(p.x, p.y, s.w, s.h)
            }
            Shape::Step(p, _) => {
                let r = self.reach(i);
                rect(p.x - r, p.y - r, 2.0 * r, 2.0 * r)
            }
            s => s.rect().unwrap(),
        }
    }

    fn hits(&self, i: &Item, p: Point, tol: f32, whole: bool) -> bool {
        let near = tol + i.width * self.look.unit / 2.0;
        match &i.shape {
            Shape::Arrow(a, b) | Shape::Line(a, b) | Shape::Ruler(a, b) => distance_to_segment(p, *a, *b) <= near,
            Shape::Pen(v) => {
                v.windows(2).any(|s| distance_to_segment(p, s[0], s[1]) <= near)
                    || v.len() == 1 && p.distance(v[0]) <= near
            }
            Shape::Marker(v) => {
                let near = tol + i.width * self.look.unit * 2.5;
                v.windows(2).any(|s| distance_to_segment(p, s[0], s[1]) <= near)
            }
            Shape::Rect(r) | Shape::Spot(r) if !i.filled && !(whole && matches!(i.shape, Shape::Spot(_))) => {
                r.inflate(near).contains(p) && (r.w <= 2.0 * near || r.h <= 2.0 * near || !r.inflate(-near).contains(p))
            }
            Shape::Ellipse(r) => {
                let c = r.center();
                let inside = |r: Rect| {
                    r.w > 0.0
                        && r.h > 0.0
                        && ((p.x - c.x) / (r.w / 2.0)).powi(2) + ((p.y - c.y) / (r.h / 2.0)).powi(2) <= 1.0
                };
                inside(r.inflate(near)) && (i.filled || !inside(r.inflate(-near)))
            }
            Shape::Step(c, _) => p.distance(*c) <= self.reach(i),
            _ => self.bounds(i).inflate(tol * 0.6).contains(p),
        }
    }

    pub fn hit(&self, p: Point, tol: f32) -> Option<u32> {
        let whole = self.tool == Tool::Select;
        self.items.iter().rev().find(|i| self.hits(i, p, tol, whole)).map(|i| i.id)
    }

    /// Points that resize an object. Lines have their two ends, the others up to eight around the box.
    pub fn handles(&self, i: &Item, tol: f32) -> Vec<(usize, Point)> {
        match &i.shape {
            Shape::Arrow(a, b) | Shape::Line(a, b) | Shape::Ruler(a, b) => vec![(0, *a), (1, *b)],
            Shape::Text(..) => {
                let b = self.bounds(i);
                vec![(4, pt(b.right(), b.bottom()))]
            }
            Shape::Step(..) => Vec::new(),
            _ => box_handles(self.bounds(i), tol),
        }
    }

    fn handle_at(&self, p: Point, tol: f32) -> Option<usize> {
        let i = self.selected_item()?;
        self.handles(i, tol).into_iter().find(|(_, h)| h.distance(p) <= tol * 1.35).map(|h| h.0)
    }

    // ---- Mouse ---------------------------------------------------------------------------------------------------

    /// Handles a mouse event. `tol` is how many pixels of the picture count as "close". Returns true when it was used.
    pub fn pointer(&mut self, kind: PointerKind, p: Point, mods: Mods, tol: f32) -> bool {
        match kind {
            PointerKind::Down(Button::Left) => self.down(p, mods, tol),
            PointerKind::Double => self.double(p, tol) || self.down(p, mods, tol),
            PointerKind::Move => self.drag_to(p, mods),
            PointerKind::Up(Button::Left) => self.up(tol),
            _ => false,
        }
    }

    fn double(&mut self, p: Point, tol: f32) -> bool {
        if let Some(e) = &mut self.editing {
            e.edit.select_word_at(e.edit.caret);
            return true;
        }
        let Some(id) = self.hit(p, tol) else { return false };
        self.edit_text(id)
    }

    fn edit_text(&mut self, id: u32) -> bool {
        let Some(Item { shape: Shape::Text(_, s), .. }) = self.item(id) else { return false };
        let mut edit = TextEdit::new(s, true);
        edit.select_all();
        self.selected = Some(id);
        self.editing = Some(Editing { id, edit, new: false, before: self.items.clone() });
        true
    }

    /// The selected object can always be moved, without going back to the selection tool. And a number never goes over
    /// another one.
    fn own(&self, p: Point, tol: f32) -> Option<u32> {
        let selected = self.selected_item().filter(|i| self.hits(i, p, tol, false));
        let number = || {
            let mut all = self.items.iter().rev().filter(|i| matches!(i.shape, Shape::Step(..)));
            all.find(|i| self.tool == Tool::Step && self.hits(i, p, tol, false))
        };
        selected.or_else(number).map(|i| i.id)
    }

    /// Where a click would put a new number.
    pub fn next_at(&self, p: Point, tol: f32) -> Option<Point> {
        let free = self.drag.is_none() && self.editing.is_none() && self.handle_at(p, tol).is_none();
        (self.tool == Tool::Step && free && self.own(p, tol).is_none()).then_some(p)
    }

    /// A press where nobody would see a new number or text. It only leaves what was in hand, and tells whether it was that.
    pub fn press_outside(&mut self, p: Point, tol: f32) -> bool {
        let new = matches!(self.tool, Tool::Step | Tool::Text);
        if !new || self.hit(p, tol).is_some() || self.handle_at(p, tol).is_some() {
            return false;
        }
        self.finish_text();
        self.selected = None;
        true
    }

    fn down(&mut self, p: Point, mods: Mods, tol: f32) -> bool {
        self.merging = None;
        if let Some(id) = self.editing.as_ref().map(|e| e.id) {
            let inside = self.item(id).is_some_and(|i| self.bounds(i).inflate(tol).contains(p));
            if inside {
                self.drag = Some(Drag::Caret);
                self.caret_to(p, mods.shift);
                return true;
            }
            self.finish_text();
            self.selected = None;
            if self.tool == Tool::Text {
                return true;
            }
        }
        if let Some(handle) = self.handle_at(p, tol) {
            let orig = self.selected_item().unwrap().clone();
            self.drag = Some(Drag::Handle { id: orig.id, handle, start: p, orig, moved: false });
            return true;
        }
        let target = if self.tool == Tool::Select { self.hit(p, tol) } else { self.own(p, tol) };
        if self.tool == Tool::Text
            && let Some(id) = self.hit(p, tol).filter(|id| matches!(self.item(*id).unwrap().shape, Shape::Text(..)))
        {
            return self.edit_text(id);
        }
        if let Some(id) = target {
            self.selected = Some(id);
            let orig = self.item(id).unwrap().shape.clone();
            self.drag = Some(Drag::Move { id, start: p, orig, moved: false });
            return true;
        }
        self.selected = None;
        let empty = rect(p.x, p.y, 0.0, 0.0);
        let shape = match self.tool {
            Tool::Select => return false,
            Tool::Arrow => Shape::Arrow(p, p),
            Tool::Line => Shape::Line(p, p),
            Tool::Ruler => Shape::Ruler(p, p),
            Tool::Rect => Shape::Rect(empty),
            Tool::Ellipse => Shape::Ellipse(empty),
            Tool::Pen => Shape::Pen(Rc::new(vec![p])),
            Tool::Marker => Shape::Marker(Rc::new(vec![p])),
            Tool::Blur => Shape::Blur(empty),
            Tool::Pixelate => Shape::Pixelate(empty),
            Tool::Redact => Shape::Redact(empty),
            Tool::Spot => Shape::Spot(empty),
            Tool::Step => Shape::Step(p, self.next_step()),
            Tool::Text => {
                let half = (11.0 + 2.6 * self.style.size(Tool::Text)) * self.look.unit * 0.66;
                Shape::Text(p.offset(0.0, -half), String::new())
            }
        };
        let before = self.items.clone();
        let id = self.take_id();
        let orig = shape.clone();
        let (color, width) = (self.style.color(self.tool), self.style.size(self.tool));
        let item = Item { id, shape, color, width, filled: self.style.fill(self.tool) };
        // A spotlight darkens the picture, and not what was drawn over it.
        let under = |i: &Item| i.shape.tool().is_effect() || i.shape.tool() == Tool::Spot;
        let first_drawn = self.items.iter().position(|i| !under(i)).filter(|_| self.tool == Tool::Spot);
        self.items.insert(first_drawn.unwrap_or(self.items.len()), item);
        self.selected = Some(id);
        match self.tool {
            Tool::Text => {
                self.sizes.borrow_mut().insert(id, size(4.0, 24.0));
                self.editing = Some(Editing { id, edit: TextEdit::new("", true), new: true, before });
            }
            Tool::Step => {
                self.begin(before);
                self.pulse.set(Some(Pulse { id, since: None, t: 0.0 }));
                self.drag = Some(Drag::Move { id, start: p, orig, moved: true });
            }
            _ => {
                self.begin(before);
                self.drag = Some(Drag::Create { id, start: p });
            }
        }
        true
    }

    fn drag_to(&mut self, p: Point, mods: Mods) -> bool {
        let unit = self.look.unit;
        match self.drag.clone() {
            None => false,
            Some(Drag::Caret) => {
                self.caret_to(p, true);
                true
            }
            Some(Drag::Create { id, start }) => {
                let Some(i) = self.item_mut(id) else { return false };
                match &mut i.shape {
                    Shape::Arrow(_, b) | Shape::Line(_, b) | Shape::Ruler(_, b) => {
                        *b = if mods.shift { snap_angle(start, p) } else { p };
                    }
                    Shape::Pen(v) | Shape::Marker(v) => {
                        let v = Rc::make_mut(v);
                        if mods.shift {
                            v.truncate(1);
                            v.push(snap_angle(start, p));
                        } else if v.last().is_none_or(|l| l.distance(p) >= 1.5 * unit) {
                            v.push(p);
                        }
                    }
                    s => *s = s.with_rect(drag_rect(start, p, mods.shift, mods.alt)),
                }
                true
            }
            Some(Drag::Move { id, start, orig, moved }) => {
                let (mut dx, mut dy) = (p.x - start.x, p.y - start.y);
                if !moved && dx.hypot(dy) < 2.0 * unit {
                    return true;
                }
                if !moved {
                    self.begin(self.items.clone());
                    self.drag = Some(Drag::Move { id, start, orig: orig.clone(), moved: true });
                }
                if mods.shift {
                    if dx.abs() > dy.abs() { dy = 0.0 } else { dx = 0.0 }
                }
                if let Some(i) = self.item_mut(id) {
                    i.shape = orig.moved(dx, dy);
                }
                true
            }
            Some(Drag::Handle { id, handle, start, orig, moved }) => {
                if !moved {
                    if p.distance(start) < 1.0 {
                        return true;
                    }
                    self.begin(self.items.clone());
                    self.drag = Some(Drag::Handle { id, handle, start, orig: orig.clone(), moved: true });
                }
                let new = self.reshape(&orig, handle, start, p, mods);
                if let Some(i) = self.item_mut(id) {
                    *i = new;
                }
                true
            }
        }
    }

    fn reshape(&self, orig: &Item, handle: usize, start: Point, p: Point, mods: Mods) -> Item {
        let mut n = orig.clone();
        let ends = |a: Point, b: Point| {
            let fixed = if handle == 0 { b } else { a };
            let q = if mods.shift { snap_angle(fixed, p) } else { p };
            if handle == 0 { (q, b) } else { (a, q) }
        };
        match &orig.shape {
            Shape::Arrow(a, b) => {
                let (a, b) = ends(*a, *b);
                n.shape = Shape::Arrow(a, b);
            }
            Shape::Line(a, b) => {
                let (a, b) = ends(*a, *b);
                n.shape = Shape::Line(a, b);
            }
            Shape::Ruler(a, b) => {
                let (a, b) = ends(*a, *b);
                n.shape = Shape::Ruler(a, b);
            }
            Shape::Text(at, _) => {
                let k = p.distance(*at) / start.distance(*at).max(1.0);
                n.width = (((11.0 + 2.6 * orig.width) * k - 11.0) / 2.6).clamp(0.5, 40.0);
            }
            Shape::Pen(v) | Shape::Marker(v) => {
                let from = bounds_of(v);
                let to = resize_box(from, handle, p.x - start.x, p.y - start.y, mods.shift);
                let map = |q: &Point| {
                    let fx = if from.w > 0.5 { (q.x - from.x) / from.w } else { 0.5 };
                    let fy = if from.h > 0.5 { (q.y - from.y) / from.h } else { 0.5 };
                    pt(to.x + fx * to.w, to.y + fy * to.h)
                };
                let v = Rc::new(v.iter().map(map).collect());
                n.shape = if matches!(orig.shape, Shape::Pen(_)) { Shape::Pen(v) } else { Shape::Marker(v) };
            }
            Shape::Step(..) => {}
            s => {
                let r = resize_box(s.rect().unwrap(), handle, p.x - start.x, p.y - start.y, mods.shift);
                n.shape = s.with_rect(r);
            }
        }
        n
    }

    fn up(&mut self, tol: f32) -> bool {
        let Some(d) = self.drag.take() else { return false };
        if let Drag::Create { id, start } = d {
            let Some(i) = self.item(id) else { return true };
            let b = self.bounds(i);
            let free = matches!(i.shape, Shape::Pen(_) | Shape::Marker(_));
            let line = matches!(i.shape, Shape::Arrow(..) | Shape::Line(..) | Shape::Ruler(..));
            let small = tol * 0.7;
            let too_small = if free {
                false
            } else if line {
                b.w.hypot(b.h) < small
            } else {
                b.w < small || b.h < small
            };
            if too_small {
                // A click, not a drawing: forget it and select what is under the pointer.
                self.take_back();
                self.selected = self.hit(start, tol);
            } else if free {
                // Handles over a pen stroke get in the way of the next one.
                self.selected = None;
            }
        }
        true
    }

    /// Forgets a drag in progress.
    pub fn cancel_drag(&mut self) -> bool {
        match self.drag.take() {
            Some(Drag::Create { .. } | Drag::Move { moved: true, .. } | Drag::Handle { moved: true, .. }) => {
                self.take_back();
                true
            }
            d => d.is_some(),
        }
    }

    pub fn cursor(&self, p: Point, tol: f32) -> Cursor {
        match &self.drag {
            Some(Drag::Move { .. }) => return Cursor::Move,
            Some(Drag::Caret) => return Cursor::Text,
            Some(Drag::Handle { handle, orig, .. }) => return handle_cursor(orig, *handle),
            _ => {}
        }
        if let Some(e) = &self.editing
            && self.item(e.id).is_some_and(|i| self.bounds(i).inflate(tol).contains(p))
        {
            return Cursor::Text;
        }
        if let Some(h) = self.handle_at(p, tol) {
            return handle_cursor(self.selected_item().unwrap(), h);
        }
        if self.own(p, tol).is_some() && self.editing.is_none() {
            return Cursor::Move;
        }
        match self.tool {
            Tool::Select if self.hit(p, tol).is_some() => Cursor::Move,
            Tool::Select => Cursor::Arrow,
            Tool::Text => Cursor::Text,
            _ => Cursor::Cross,
        }
    }

    // ---- Text ----------------------------------------------------------------------------------------------------

    fn sync_text(&mut self) {
        if let Some(e) = &self.editing {
            let (id, s) = (e.id, e.edit.text());
            if let Some(Item { shape: Shape::Text(_, t), .. }) = self.item_mut(id) {
                *t = s;
            }
        }
    }

    fn caret_to(&mut self, p: Point, select: bool) {
        let Some(e) = &self.editing else { return };
        let Some(i) = self.item(e.id) else { return };
        let Shape::Text(at, s) = &i.shape else { return };
        let style = self.text_style(i);
        let q = pt(p.x - at.x - self.text_pad(i), p.y - at.y - self.text_pad(i) * 0.5);
        let Ok(g) = window::gfx() else { return };
        let pos = g.text.borrow_mut().block(s, &style, f32::INFINITY).hit(q) as usize;
        self.editing.as_mut().unwrap().edit.go(Move::To(pos), select);
    }

    fn text_pad(&self, i: &Item) -> f32 {
        if i.filled { self.text_style(i).size * 0.4 } else { 2.0 * self.look.unit }
    }

    /// Ends the edition of a text. Empty texts disappear.
    pub fn finish_text(&mut self) {
        let Some(e) = self.editing.take() else { return };
        self.drag = None;
        let s = e.edit.text();
        if s.trim().is_empty() {
            self.items.retain(|i| i.id != e.id);
            self.selected = None;
            if !e.new {
                self.checkpoint(e.before);
            }
        } else if self.items != e.before {
            self.checkpoint(e.before);
        }
    }

    /// Text typed on the keyboard.
    pub fn typed(&mut self, s: &str) -> bool {
        let Some(e) = &mut self.editing else { return false };
        e.edit.insert(s);
        self.sync_text();
        true
    }

    // ---- Keyboard ------------------------------------------------------------------------------------------------

    pub fn key(&mut self, c: Chord, clip: &mut dyn Clipboard) -> bool {
        if self.editing.is_some() {
            return self.text_key(c, clip);
        }
        let m = c.mods;
        let step = self.look.unit * if m.shift { 10.0 } else { 1.0 };
        const D: u16 = b'D' as u16;
        const Y: u16 = b'Y' as u16;
        const Z: u16 = b'Z' as u16;
        if m.ctrl && !m.alt && !m.win {
            match c.vk {
                Z if m.shift => self.redo(),
                Z => self.undo(),
                Y => self.redo(),
                D => return self.duplicate_selected(),
                _ => return false,
            }
            return true;
        }
        if m.alt || m.win {
            return false;
        }
        match c.vk {
            vk::DELETE | vk::BACK => self.delete_selected(),
            vk::ESCAPE if self.drag.is_some() => self.cancel_drag(),
            vk::ESCAPE if self.selected.is_some() => {
                self.selected = None;
                true
            }
            vk::LEFT if self.selected.is_some() => self.nudge(-step, 0.0),
            vk::RIGHT if self.selected.is_some() => self.nudge(step, 0.0),
            vk::UP if self.selected.is_some() => self.nudge(0.0, -step),
            vk::DOWN if self.selected.is_some() => self.nudge(0.0, step),
            vk::PRIOR => self.reorder_selected(true),
            vk::NEXT => self.reorder_selected(false),
            k => match Tool::from_key(k).filter(|_| !m.shift) {
                Some(t) => {
                    self.choose(t);
                    true
                }
                None => false,
            },
        }
    }

    fn text_key(&mut self, c: Chord, clip: &mut dyn Clipboard) -> bool {
        let Some(e) = &mut self.editing else { return false };
        let (ctrl, shift) = (c.mods.ctrl && !c.mods.alt, c.mods.shift);
        let ed = &mut e.edit;
        match c.vk {
            vk::ESCAPE => {
                self.finish_text();
                return true;
            }
            vk::RETURN if !shift => {
                self.finish_text();
                return true;
            }
            vk::RETURN => ed.insert("\n"),
            vk::LEFT => ed.go(if ctrl { Move::WordLeft } else { Move::Left }, shift),
            vk::RIGHT => ed.go(if ctrl { Move::WordRight } else { Move::Right }, shift),
            vk::HOME => ed.go(if ctrl { Move::Start } else { Move::LineStart }, shift),
            vk::END => ed.go(if ctrl { Move::End } else { Move::LineEnd }, shift),
            vk::UP | vk::DOWN => self.caret_line(c.vk == vk::DOWN, shift),
            vk::BACK => ed.backspace(ctrl),
            vk::DELETE => ed.delete(ctrl),
            k if ctrl && k == b'A' as u16 => ed.select_all(),
            k if ctrl && k == b'C' as u16 => clip.set(&ed.selected_text()),
            k if ctrl && k == b'X' as u16 => clip.set(&ed.cut()),
            k if ctrl && k == b'V' as u16 => {
                if let Some(s) = clip.get() {
                    ed.insert(&s.replace("\r\n", "\n"));
                }
            }
            k if ctrl && k == b'Z' as u16 => {
                if shift {
                    ed.redo()
                } else {
                    ed.undo()
                }
            }
            k if ctrl && k == b'Y' as u16 => ed.redo(),
            // Everything else belongs to the text while it is being typed, not to the shortcuts of the window.
            _ => return !ctrl,
        }
        self.sync_text();
        true
    }

    fn caret_line(&mut self, down: bool, select: bool) {
        let Some(c) = self.caret_box() else { return };
        let y = if down { c.bottom() + c.h * 0.5 } else { c.y - c.h * 0.5 };
        self.caret_to(pt(c.x, y), select);
    }

    /// Where the next character appears, in pixels of the picture.
    pub fn caret_box(&self) -> Option<Rect> {
        let e = self.editing.as_ref()?;
        let i = self.item(e.id)?;
        let Shape::Text(at, s) = &i.shape else { return None };
        let g = window::gfx().ok()?;
        let b = g.text.borrow_mut().block(s, &self.text_style(i), f32::INFINITY);
        let c = b.caret(e.edit.caret as u32);
        let pad = self.text_pad(i);
        Some(c.offset(at.x + pad, at.y + pad * 0.5))
    }

    // ---- Drawing -------------------------------------------------------------------------------------------------

    /// Draws every object, in order. `area` is the visible part of the picture: the spotlight darkens only inside it.
    pub fn paint(&self, p: &mut Painter<'_>, area: Rect, picture: &Image) {
        let (u, mut trace) = (self.look.unit, Trace(DefaultHasher::new()));
        picture.id().hash(&mut trace.0);
        trace.rect(area);
        trace.add(&[u, self.look.dim]);
        let spots: Vec<Hole> = self
            .items
            .iter()
            .filter_map(|i| if let Shape::Spot(r) = i.shape { Some(Hole::Rect(r, 8.0 * self.look.unit)) } else { None })
            .collect();
        let mut dimmed = false;
        for i in &self.items {
            let under = Under { area, id: trace.0.finish() };
            match i.shape {
                Shape::Blur(r) => p.filter(r, Filter::Blur(i.width * u), 6.0 * u, under),
                Shape::Pixelate(r) => p.filter(r, Filter::Pixelate(i.width * u), 6.0 * u, under),
                Shape::Spot(_) => {
                    // The first one makes everything darker, except for all of them.
                    if !std::mem::replace(&mut dimmed, true) {
                        let c = Color::rgba(0x05060A, self.look.dim);
                        p.clip_outside(area, &spots, |p| p.fill_rect(area, c));
                        self.items.iter().filter(|i| matches!(i.shape, Shape::Spot(_))).for_each(|i| trace.item(i));
                    }
                }
                _ => self.paint_item(p, i),
            }
            trace.item(i);
            if let Some(x) = self.pulse.get().filter(|x| x.id == i.id) {
                trace.add(&[x.t]);
            }
            if let Some(e) = self.editing.as_ref().filter(|e| e.id == i.id) {
                (e.edit.selection(), e.edit.caret).hash(&mut trace.0);
            }
        }
    }

    fn paint_item(&self, p: &mut Painter<'_>, i: &Item) {
        let u = self.look.unit;
        let w = i.width * u;
        let c = i.color;
        match &i.shape {
            Shape::Arrow(a, b) => arrow(p, *a, *b, w, c),
            Shape::Line(a, b) => p.line(*a, *b, w, c),
            Shape::Ruler(a, b) => self.paint_ruler(p, *a, *b, w, c),
            Shape::Rect(r) => {
                if i.filled {
                    p.fill_round(*r, 4.0 * u, c);
                } else {
                    p.stroke_round(*r, 4.0 * u, w, c);
                }
            }
            Shape::Ellipse(r) => {
                if i.filled {
                    p.fill_ellipse(*r, c);
                } else {
                    p.stroke_ellipse(*r, w, c);
                }
            }
            Shape::Pen(v) => p.curve(v, w, c, false),
            Shape::Marker(v) => p.curve(v, w * 5.0, c.with_alpha(0.38), true),
            Shape::Redact(r) => p.fill_round(*r, 3.0 * u, c),
            // They need to know what is under them: see `paint`.
            Shape::Blur(_) | Shape::Pixelate(_) | Shape::Spot(_) => {}
            Shape::Step(at, n) => {
                let t = self.pulse.get().filter(|x| x.id == i.id).map_or(1.0, |x| x.t);
                paint_step(p, *at, *n, step_radius(i.width) * u, c, t, u);
            }
            Shape::Text(at, s) => self.paint_text(p, i, *at, s),
        }
    }

    fn paint_text(&self, p: &mut Painter<'_>, i: &Item, at: Point, s: &str) {
        let style = self.text_style(i);
        let b = p.block(if s.is_empty() { " " } else { s }, &style, f32::INFINITY);
        let pad = self.text_pad(i);
        let full = size(b.size.w + 2.0 * pad, b.size.h + pad);
        self.sizes.borrow_mut().insert(i.id, full);
        let o = pt(at.x + pad, at.y + pad * 0.5);
        if i.filled {
            p.fill_round(rect(at.x, at.y, full.w, full.h), style.size * 0.32, i.color);
        }
        let ink = if i.filled { i.color.tinted_text() } else { i.color };
        if let Some(e) = self.editing.as_ref().filter(|e| e.id == i.id) {
            let (a, z) = e.edit.selection();
            for r in b.range(a as u32, z as u32) {
                p.fill_rect(r.offset(o.x, o.y), Color::rgba(0x3B82F6, 0.45));
            }
        }
        if !i.filled {
            // Thin halo so the text can be read over any background.
            let halo =
                if i.color.luminance() > 0.35 { Color::rgba(0x05060A, 0.42) } else { Color::rgba(0xFFFFFF, 0.6) };
            let d = (style.size * 0.045).max(0.8 * self.look.unit);
            for (dx, dy) in [
                (-d, 0.0),
                (d, 0.0),
                (0.0, -d),
                (0.0, d),
                (-d * 0.7, -d * 0.7),
                (d * 0.7, d * 0.7),
                (d * 0.7, -d * 0.7),
                (-d * 0.7, d * 0.7),
            ] {
                p.text_block(&b, o.offset(dx, dy), halo.fade(0.5));
            }
        }
        p.text_block(&b, o, ink);
        if let Some(e) = self.editing.as_ref().filter(|e| e.id == i.id) {
            let c = b.caret(e.edit.caret as u32).offset(o.x, o.y);
            let x = (c.x * 1.0).round();
            p.fill_rect(rect(x, c.y, (1.6 * self.look.unit).max(1.0), c.h), ink);
        }
    }

    fn paint_ruler(&self, p: &mut Painter<'_>, a: Point, b: Point, w: f32, c: Color) {
        let u = self.look.unit;
        let len = a.distance(b);
        let w = w.min(4.0 * u);
        p.line(a, b, w, c);
        if len < 1.0 {
            return;
        }
        let n = pt(-(b.y - a.y) / len, (b.x - a.x) / len);
        let t = 6.0 * u + w;
        for e in [a, b] {
            p.line(e.offset(n.x * t, n.y * t), e.offset(-n.x * t, -n.y * t), w, c);
        }
        let label = format!("{} px", len.round());
        let style = TextStyle::new(12.0 * u, 600);
        let k = p.block(&label, &style, f32::INFINITY);
        let m = pt((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let q = rect(
            m.x - k.size.w / 2.0 - 7.0 * u,
            m.y - k.size.h / 2.0 - 3.0 * u,
            k.size.w + 14.0 * u,
            k.size.h + 6.0 * u,
        );
        p.fill_round(q, q.h / 2.0, c);
        p.text_block(&k, pt(q.x + 7.0 * u, q.y + 3.0 * u), c.tinted_text());
    }

    /// Moves what appears little by little to its place at this moment. The picture has to be painted again while this is
    /// true.
    pub fn advance(&self, s: NodeState) -> bool {
        let Some(mut x) = self.pulse.get() else { return false };
        x.t = ((s.time - *x.since.get_or_insert(s.time)) / PULSE) as f32;
        let moving = x.t < 1.0 && !s.still;
        self.pulse.set(moving.then_some(x));
        moving
    }

    /// The next number, seen through, where a click would put it.
    pub fn paint_next(&self, p: &mut Painter<'_>, at: Point) {
        let (u, c, w) = (self.look.unit, self.style.color(Tool::Step), self.style.size(Tool::Step));
        p.group(0.55, |p| paint_step(p, at, self.next_step(), step_radius(w) * u, c, 1.0, u));
    }

    /// Outline and handles of the selected object. `d` is the size of a DIP in pixels of the picture.
    pub fn paint_selection(&self, p: &mut Painter<'_>, d: f32, accent: Color) {
        let Some(i) = self.selected_item() else { return };
        let b = self.bounds(i);
        if matches!(self.drag, Some(Drag::Create { .. })) {
            // A line is seen while it is drawn. An effect over a flat color is not.
            if matches!(i.shape, Shape::Blur(_) | Shape::Pixelate(_) | Shape::Redact(_) | Shape::Spot(_)) {
                p.stroke_round(b, 4.0 * d, 1.4 * d, accent);
            }
            return;
        }
        let lines = matches!(i.shape, Shape::Arrow(..) | Shape::Line(..) | Shape::Ruler(..));
        if !lines {
            let grow = match i.shape {
                Shape::Rect(_) | Shape::Ellipse(_) | Shape::Pen(_) if !i.filled => i.width * self.look.unit / 2.0,
                _ => 0.0,
            } + 3.0 * d;
            p.stroke_round(b.inflate(grow), 3.0 * d, 1.2 * d, accent.with_alpha(0.9));
        }
        if self.editing.is_none() {
            for (_, h) in self.handles(i, 7.0 * d) {
                paint_handle(p, h, d, accent);
            }
        }
    }
}

pub fn paint_handle(p: &mut Painter<'_>, h: Point, d: f32, accent: Color) {
    let r = 4.6 * d;
    let q = rect(h.x - r, h.y - r, 2.0 * r, 2.0 * r);
    p.fill_ellipse(q.inflate(1.0 * d), Color::rgba(0x05060A, 0.25));
    p.fill_ellipse(q, Color::WHITE);
    p.stroke_ellipse(q.inflate(-0.9 * d), 1.8 * d, accent);
}

/// A flat disc inside a veil of its own color. `t` is the progress of its pulse and `u` the size of a DIP.
fn paint_step(p: &mut Painter<'_>, at: Point, n: u32, r: f32, c: Color, t: f32, u: f32) {
    let disc = |r: f32| rect(at.x - r, at.y - r, 2.0 * r, 2.0 * r);
    let mut r = r;
    if t < 1.0 {
        let left = 1.0 - t;
        // A wave goes away while the disc springs from a little under its size to a little over it.
        p.fill_ellipse(disc(r * VEIL * (1.0 + 0.7 * (1.0 - left.powi(3)))), c.with_alpha(0.3 * left * left));
        let b = (1.0 - t * 1.6).max(0.0);
        r *= 1.0 + 0.18 * (3.5 * b * b - 4.5 * b * b * b);
    }
    p.fill_ellipse(disc(r * VEIL), c.with_alpha(0.24));
    p.fill_ellipse(disc(r), c);
    // White over white and black over black need an edge.
    match c.luminance() {
        l if l > 0.8 => p.stroke_ellipse(disc(r - 0.5 * u), u, Color::rgba(0x05060A, 0.2)),
        l if l < 0.02 => p.stroke_ellipse(disc(r - 0.5 * u), u, Color::WHITE.with_alpha(0.24)),
        _ => {}
    }
    let s = n.to_string();
    let size = r * [1.16, 1.04, 0.8][s.len().clamp(1, 3) - 1];
    let b = p.block(&s, &TextStyle::new(size, 600), f32::INFINITY);
    let ink = b.ink().center();
    p.text_block(&b, pt(at.x - ink.x, at.y - ink.y), c.tinted_text());
}

/// Arrow with a body that gets thicker towards the head.
fn arrow(p: &mut Painter<'_>, a: Point, b: Point, w: f32, c: Color) {
    let len = a.distance(b);
    if len < 0.5 {
        return;
    }
    let (dx, dy) = ((b.x - a.x) / len, (b.y - a.y) / len);
    let head = (w * 4.6).max(9.0).min(len * 0.75);
    let half = head * 0.44;
    let neck = head * 0.8;
    let at = |along: f32, side: f32| pt(a.x + dx * along - dy * side, a.y + dy * along + dx * side);
    let (t0, t1) = (w * 0.28, w * 0.62);
    let shape = [
        at(0.0, t0),
        at(len - neck, t1),
        at(len - head, half),
        at(len, 0.0),
        at(len - head, -half),
        at(len - neck, -t1),
        at(0.0, -t0),
    ];
    p.fill_polygon(&shape, c);
    // Rounded corners.
    p.polyline(&shape, true, w * 0.42, c);
}

/// Handles around a box: 0 is the top left corner, then clockwise.
pub fn box_handles(r: Rect, tol: f32) -> Vec<(usize, Point)> {
    let c = r.center();
    let all = [
        pt(r.x, r.y),
        pt(c.x, r.y),
        pt(r.right(), r.y),
        pt(r.right(), c.y),
        pt(r.right(), r.bottom()),
        pt(c.x, r.bottom()),
        pt(r.x, r.bottom()),
        pt(r.x, c.y),
    ];
    let (wide, tall) = (r.w > tol * 6.0, r.h > tol * 6.0);
    all.into_iter()
        .enumerate()
        .filter(|(i, _)| match i {
            1 | 5 => wide,
            3 | 7 => tall,
            _ => true,
        })
        .collect()
}

/// New box after dragging one of its handles.
pub fn resize_box(r: Rect, handle: usize, dx: f32, dy: f32, keep_ratio: bool) -> Rect {
    let (mut l, mut t, mut rr, mut b) = (r.x, r.y, r.right(), r.bottom());
    if matches!(handle, 0 | 6 | 7) {
        l += dx;
    }
    if matches!(handle, 2..=4) {
        rr += dx;
    }
    if matches!(handle, 0..=2) {
        t += dy;
    }
    if matches!(handle, 4..=6) {
        b += dy;
    }
    if keep_ratio && handle.is_multiple_of(2) && r.w > 1.0 && r.h > 1.0 {
        let k = ((rr - l) / r.w).abs().max(((b - t) / r.h).abs());
        let (w, h) = (r.w * k, r.h * k);
        if handle == 0 || handle == 6 {
            l = rr - w
        } else {
            rr = l + w
        }
        if handle == 0 || handle == 2 { t = b - h } else { b = t + h }
    }
    Rect::from_points(pt(l, t), pt(rr, b))
}

pub fn resize_cursor(handle: usize) -> Cursor {
    match handle % 4 {
        0 => Cursor::SizeNWSE,
        1 => Cursor::SizeNS,
        2 => Cursor::SizeNESW,
        _ => Cursor::SizeWE,
    }
}

fn handle_cursor(i: &Item, handle: usize) -> Cursor {
    match i.shape {
        Shape::Arrow(..) | Shape::Line(..) | Shape::Ruler(..) => Cursor::Cross,
        _ => resize_cursor(handle),
    }
}

/// Box drawn by the mouse: square with Shift, from the center with Alt.
pub fn drag_rect(a: Point, b: Point, square: bool, centered: bool) -> Rect {
    let (mut dx, mut dy) = (b.x - a.x, b.y - a.y);
    if square {
        let m = dx.abs().max(dy.abs());
        dx = m.copysign(dx);
        dy = m.copysign(dy);
    }
    let from = if centered { pt(a.x - dx, a.y - dy) } else { a };
    Rect::from_points(from, pt(a.x + dx, a.y + dy))
}

/// Closest point at a multiple of 45 degrees.
pub fn snap_angle(a: Point, b: Point) -> Point {
    let len = a.distance(b);
    let step = std::f32::consts::FRAC_PI_4;
    let angle = ((b.y - a.y).atan2(b.x - a.x) / step).round() * step;
    pt(a.x + len * angle.cos(), a.y + len * angle.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    const L: PointerKind = PointerKind::Down(Button::Left);
    const U: PointerKind = PointerKind::Up(Button::Left);

    fn new(tool: Tool) -> Markup {
        let mut m = Markup::new(Look { dim: 0.55, unit: 1.0 });
        m.choose(tool);
        m
    }

    fn drag(m: &mut Markup, a: (f32, f32), b: (f32, f32), mods: Mods) {
        let (a, b) = (pt(a.0, a.1), pt(b.0, b.1));
        m.pointer(L, a, mods, 7.0);
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            m.pointer(PointerKind::Move, pt(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t), mods, 7.0);
        }
        m.pointer(U, b, mods, 7.0);
    }

    fn click(m: &mut Markup, x: f32, y: f32) {
        m.pointer(L, pt(x, y), Mods::NONE, 7.0);
        m.pointer(U, pt(x, y), Mods::NONE, 7.0);
    }

    fn key(m: &mut Markup, vk: u16, mods: Mods) -> bool {
        m.key(Chord { vk, mods }, &mut MemoryClipboard::default())
    }

    #[test]
    fn draws_each_shape_and_undoes_it() {
        for tool in Tool::ALL {
            if matches!(tool, Tool::Select | Tool::Text) {
                continue;
            }
            let mut m = new(tool);
            drag(&mut m, (10.0, 10.0), (110.0, 90.0), Mods::NONE);
            assert_eq!(m.items.len(), 1, "{tool:?}");
            assert_eq!(m.items[0].shape.tool(), tool);
            m.undo();
            assert!(m.items.is_empty() && !m.can_undo(), "{tool:?}");
            m.redo();
            assert_eq!(m.items.len(), 1);
        }
    }

    #[test]
    fn a_click_leaves_no_trace() {
        let mut m = new(Tool::Rect);
        click(&mut m, 50.0, 50.0);
        assert!(m.items.is_empty() && !m.can_undo());
        // Not even in what was undone, which can still be redone.
        drag(&mut m, (10.0, 10.0), (110.0, 90.0), Mods::NONE);
        m.undo();
        let changes = m.changes;
        click(&mut m, 50.0, 50.0);
        assert!(m.items.is_empty() && !m.can_undo() && m.can_redo());
        m.pointer(L, pt(10.0, 10.0), Mods::NONE, 7.0);
        m.pointer(PointerKind::Move, pt(60.0, 60.0), Mods::NONE, 7.0);
        m.cancel_drag();
        assert!(m.items.is_empty() && !m.can_undo() && m.can_redo(), "given up in the middle");
        assert_eq!(m.changes, changes);
        m.redo();
        assert_eq!(m.items.len(), 1);
    }

    #[test]
    fn selecting_does_not_fill_the_undo_history() {
        let mut m = new(Tool::Rect);
        drag(&mut m, (10.0, 10.0), (110.0, 90.0), Mods::NONE);
        m.choose(Tool::Select);
        for _ in 0..5 {
            click(&mut m, 10.0, 50.0);
        }
        assert!(m.selected.is_some());
        m.undo();
        assert!(m.items.is_empty(), "one undo removes the rectangle");
    }

    #[test]
    fn moves_and_resizes() {
        let mut m = new(Tool::Rect);
        drag(&mut m, (100.0, 100.0), (200.0, 160.0), Mods::NONE);
        // The new object is selected and can be moved right away by its border.
        drag(&mut m, (150.0, 100.0 + 1.0), (170.0, 111.0), Mods::NONE);
        // The top middle handle is there, so only the top edge moved.
        assert_eq!(m.items[0].shape, Shape::Rect(rect(100.0, 110.0, 100.0, 50.0)));
        drag(&mut m, (120.0, 110.0), (140.0, 130.0), Mods::NONE);
        assert_eq!(m.items[0].shape, Shape::Rect(rect(120.0, 130.0, 100.0, 50.0)));
        drag(&mut m, (220.0, 180.0), (260.0, 200.0), Mods::NONE);
        assert_eq!(m.items[0].shape, Shape::Rect(rect(120.0, 130.0, 140.0, 70.0)));
        for _ in 0..4 {
            m.undo();
        }
        assert!(m.items.is_empty());
    }

    #[test]
    fn modifiers_constrain_the_drawing() {
        let mut m = new(Tool::Ellipse);
        drag(&mut m, (0.0, 0.0), (80.0, 50.0), Mods::SHIFT);
        assert_eq!(m.items[0].shape, Shape::Ellipse(rect(0.0, 0.0, 80.0, 80.0)));
        let mut m = new(Tool::Arrow);
        drag(&mut m, (0.0, 0.0), (100.0, 8.0), Mods::SHIFT);
        let Shape::Arrow(_, b) = m.items[0].shape else { panic!() };
        assert!(b.y.abs() < 0.01 && b.x > 100.0);
        let mut m = new(Tool::Rect);
        drag(&mut m, (50.0, 50.0), (70.0, 60.0), Mods { alt: true, ..Mods::NONE });
        assert_eq!(m.items[0].shape, Shape::Rect(rect(30.0, 40.0, 40.0, 20.0)));
    }

    #[test]
    fn a_number_is_moved_instead_of_covered_by_another() {
        let mut m = new(Tool::Step);
        click(&mut m, 50.0, 50.0);
        click(&mut m, 150.0, 50.0);
        assert_eq!(m.next_at(pt(54.0, 52.0), 7.0), None);
        assert_eq!(m.cursor(pt(54.0, 52.0), 7.0), Cursor::Move);
        drag(&mut m, (54.0, 52.0), (54.0, 92.0), Mods::NONE);
        assert_eq!(m.items.len(), 2);
        assert_eq!(m.items[0].shape, Shape::Step(pt(50.0, 90.0), 1));
        assert_eq!(m.next_at(pt(250.0, 50.0), 7.0), Some(pt(250.0, 50.0)));
        m.choose(Tool::Line);
        assert_eq!(m.next_at(pt(250.0, 50.0), 7.0), None);
    }

    #[test]
    fn steps_count_and_renumber() {
        let mut m = new(Tool::Step);
        m.set_first_step(4);
        for i in 0..3 {
            click(&mut m, 50.0 + 100.0 * i as f32, 50.0);
        }
        let numbers = |m: &Markup| -> Vec<u32> {
            m.items.iter().map(|i| if let Shape::Step(_, n) = i.shape { n } else { 0 }).collect()
        };
        assert_eq!(numbers(&m), [4, 5, 6]);
        m.undo();
        assert_eq!(m.next_step(), 6);
        m.set_first_step(1);
        assert_eq!(numbers(&m), [1, 2]);
        m.undo();
        assert_eq!(numbers(&m), [4, 5]);
    }

    #[test]
    fn slider_changes_are_one_undo_step() {
        let mut m = new(Tool::Line);
        drag(&mut m, (0.0, 0.0), (100.0, 0.0), Mods::NONE);
        for w in [4.0, 5.0, 6.0, 7.0] {
            m.set_width(w);
        }
        m.set_color(Color::rgb(0x00FF00));
        m.undo();
        assert_eq!((m.items[0].width, m.items[0].color), (7.0, Color::rgb(0xEF4444)));
        m.undo();
        assert_eq!(m.items[0].width, 3.0);
        assert_eq!(m.items.len(), 1);
    }

    /// Whoever points at something with an arrow and then lights the place still wants to see the arrow.
    #[test]
    fn a_spotlight_goes_under_what_is_already_drawn() {
        let mut m = new(Tool::Blur);
        for (i, tool) in [Tool::Blur, Tool::Arrow, Tool::Spot, Tool::Text, Tool::Spot].into_iter().enumerate() {
            let x = i as f32 * 200.0;
            m.choose(tool);
            if tool == Tool::Text {
                click(&mut m, x, 50.0);
                m.typed("here");
                m.finish_text();
            } else {
                drag(&mut m, (x, 10.0), (x + 100.0, 90.0), Mods::NONE);
                assert_eq!(m.selected_item().unwrap().shape.tool(), tool);
            }
        }
        let order = |m: &Markup| m.items.iter().map(|i| i.shape.tool()).collect::<Vec<_>>();
        assert_eq!(order(&m), [Tool::Blur, Tool::Spot, Tool::Spot, Tool::Arrow, Tool::Text]);
        m.undo();
        assert_eq!(order(&m), [Tool::Blur, Tool::Spot, Tool::Arrow, Tool::Text]);
    }

    #[test]
    fn an_effect_has_its_own_strength() {
        let mut m = new(Tool::Pixelate);
        m.set_width(12.0);
        drag(&mut m, (10.0, 10.0), (110.0, 90.0), Mods::NONE);
        assert_eq!((m.current_width(), m.items[0].width), (12.0, 12.0));
        m.set_width(20.0);
        assert_eq!(m.items[0].width, 20.0);
        m.choose(Tool::Blur);
        assert_eq!(m.current_width(), 20.0, "blur and pixelate share it");
        m.choose(Tool::Rect);
        assert_eq!(m.current_width(), 3.0, "the lines keep their thickness");
        m.undo();
        assert_eq!(m.items[0].width, 12.0);
    }

    #[test]
    fn the_wheel_stays_inside_the_limits_of_the_tool() {
        let mut m = new(Tool::Line);
        let sizes = |m: &Markup| (m.style.size(Tool::Line), m.style.size(Tool::Pixelate));
        m.grow(-9.0);
        assert_eq!(sizes(&m), (1.0, 14.0));
        m.grow(40.0);
        assert_eq!(sizes(&m), (18.0, 14.0));
        m.choose(Tool::Pixelate);
        m.grow(-40.0);
        assert_eq!(sizes(&m), (18.0, 4.0));
        m.grow(40.0);
        assert_eq!(sizes(&m), (18.0, 28.0));
        m.choose(Tool::Redact);
        m.grow(-1.0);
        assert_eq!(sizes(&m), (18.0, 28.0), "nothing to change in a bar");
    }

    #[test]
    fn text_can_be_typed_edited_again_and_removed() {
        let mut m = new(Tool::Text);
        click(&mut m, 40.0, 40.0);
        assert!(m.is_editing_text());
        for c in "Olá".chars() {
            m.typed(&c.to_string());
        }
        key(&mut m, vk::RETURN, Mods::SHIFT);
        m.typed("mundo");
        assert!(key(&mut m, vk::RETURN, Mods::NONE));
        assert!(!m.is_editing_text());
        let text = |m: &Markup| if let Shape::Text(_, s) = &m.items[0].shape { s.clone() } else { panic!() };
        assert_eq!(text(&m), "Olá\nmundo");

        let id = m.items[0].id;
        assert!(m.edit_text(id));
        m.typed("Novo");
        key(&mut m, vk::ESCAPE, Mods::NONE);
        assert_eq!(text(&m), "Novo");
        m.undo();
        assert_eq!(text(&m), "Olá\nmundo");
        m.undo();
        assert!(m.items.is_empty());

        // A text left empty is not an object.
        m.choose(Tool::Text);
        click(&mut m, 300.0, 40.0);
        m.finish_text();
        assert!(m.items.is_empty() && !m.can_undo());
    }

    #[test]
    fn what_is_being_typed_can_be_undone() {
        let mut m = new(Tool::Text);
        click(&mut m, 50.0, 50.0);
        assert!(!m.can_undo(), "there is nothing yet");
        m.typed("Atlas");
        assert!(m.can_undo());
        m.undo();
        assert!(m.items.is_empty() && !m.can_undo() && m.can_redo());
        m.redo();
        assert!(matches!(&m.items[0].shape, Shape::Text(_, s) if s == "Atlas"));
    }

    #[test]
    fn letters_choose_tools_except_while_typing() {
        let mut m = new(Tool::Select);
        assert!(key(&mut m, b'A' as u16, Mods::NONE));
        assert_eq!(m.tool, Tool::Arrow);
        assert!(!key(&mut m, b'C' as u16, Mods::CTRL), "Ctrl+C belongs to the window");
        m.choose(Tool::Text);
        click(&mut m, 40.0, 40.0);
        assert!(key(&mut m, b'R' as u16, Mods::NONE));
        assert_eq!(m.tool, Tool::Text);
        // Every tool has its own letter.
        let mut letters: Vec<char> = Tool::ALL.iter().map(|t| t.info().2).collect();
        letters.sort_unstable();
        letters.dedup();
        assert_eq!(letters.len(), Tool::ALL.len());
    }

    #[test]
    fn keyboard_moves_duplicates_and_deletes() {
        let mut m = new(Tool::Redact);
        drag(&mut m, (10.0, 10.0), (60.0, 40.0), Mods::NONE);
        key(&mut m, vk::RIGHT, Mods::NONE);
        key(&mut m, vk::DOWN, Mods::SHIFT);
        assert_eq!(m.items[0].shape, Shape::Redact(rect(11.0, 20.0, 50.0, 30.0)));
        assert!(key(&mut m, b'D' as u16, Mods::CTRL));
        assert_eq!(m.items.len(), 2);
        key(&mut m, vk::NEXT, Mods::NONE);
        assert_eq!(m.selected, Some(m.items[0].id), "sent to the back");
        assert!(key(&mut m, vk::DELETE, Mods::NONE));
        assert_eq!(m.items.len(), 1);
        assert!(!key(&mut m, vk::DELETE, Mods::NONE), "nothing selected: the window may use the key");
    }

    #[test]
    fn escape_cancels_the_drag_in_progress() {
        let mut m = new(Tool::Arrow);
        m.pointer(L, pt(0.0, 0.0), Mods::NONE, 7.0);
        m.pointer(PointerKind::Move, pt(90.0, 50.0), Mods::NONE, 7.0);
        assert!(key(&mut m, vk::ESCAPE, Mods::NONE));
        assert!(m.items.is_empty() && !m.can_undo() && !m.is_dragging());
    }

    #[test]
    fn hit_testing_is_precise() {
        let mut m = new(Tool::Ellipse);
        drag(&mut m, (0.0, 0.0), (200.0, 100.0), Mods::NONE);
        m.choose(Tool::Select);
        assert!(m.hit(pt(100.0, 50.0), 5.0).is_none(), "the inside of a hollow shape is not the shape");
        assert!(m.hit(pt(2.0, 2.0), 5.0).is_none(), "neither is the corner of its box");
        assert!(m.hit(pt(200.0, 50.0), 5.0).is_some());
        m.items[0].filled = true;
        assert!(m.hit(pt(100.0, 50.0), 5.0).is_some());
    }

    #[test]
    fn handles_flip_and_keep_the_ratio() {
        let r = rect(10.0, 10.0, 100.0, 50.0);
        assert_eq!(resize_box(r, 0, 150.0, 0.0, false), rect(110.0, 10.0, 50.0, 50.0));
        assert_eq!(resize_box(r, 4, 100.0, 0.0, true), rect(10.0, 10.0, 200.0, 100.0));
        assert_eq!(box_handles(rect(0.0, 0.0, 20.0, 20.0), 7.0).len(), 4);
        assert_eq!(box_handles(r, 7.0).len(), 8);
    }
}
