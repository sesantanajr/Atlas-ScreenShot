//! Declarative view tree.

use std::rc::Rc;

use crate::geom::*;
use crate::gfx::Image;
use crate::icons::Icon;
use crate::painter::{Fill, Painter, Shadow};
use crate::text::{Align, Face, TextStyle};

pub type Id = u64;

/// Stable identifier from a name (FNV-1a).
pub const fn id(name: &str) -> Id {
    let bytes = name.as_bytes();
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut i = 0;
    while i < bytes.len() {
        h = (h ^ bytes[i] as u64).wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    h
}

pub(crate) fn child_id(parent: Id, index: usize) -> Id {
    (parent ^ (index as u64 + 1)).wrapping_mul(0x0100_0000_01b3).rotate_left(23)
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Len {
    /// As big as the content.
    #[default]
    Auto,
    Px(f32),
    /// Share of the space left in the parent.
    Fill(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Dir {
    #[default]
    Col,
    Row,
    /// Children on top of each other, placed with [`Node::place`].
    Stack,
}

/// Position on the axis across the direction of the container.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cross {
    Start,
    Center,
    End,
    Stretch,
}

/// Distribution along the direction of the container.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Main {
    #[default]
    Start,
    Center,
    End,
    Between,
}

#[derive(Clone, Debug)]
pub struct Style {
    pub dir: Dir,
    pub w: Len,
    pub h: Len,
    pub min_w: f32,
    pub max_w: f32,
    pub min_h: f32,
    pub max_h: f32,
    pub pad: Edges,
    pub gap: f32,
    pub cross: Option<Cross>,
    pub main: Main,
    pub align_self: Option<Cross>,
    pub grid: Option<f32>,
    pub wrap: Option<f32>,
    pub scroll: bool,
    pub clip: bool,
    pub place: Point,
    pub offset: Point,
    pub bg: Fill,
    pub bg_hover: Option<Color>,
    pub bg_press: Option<Color>,
    pub border: f32,
    pub border_fill: Fill,
    pub border_hover: Option<Color>,
    pub radius: f32,
    pub shadow: Option<Shadow>,
    pub opacity: f32,
    /// Moves the element up when hovered, in DIP.
    pub lift: f32,
    /// Blocks input to everything painted before (dialogs).
    pub block: bool,
    /// Fades in and slides this distance (DIP) when it appears.
    pub enter: f32,
}

impl Default for Style {
    fn default() -> Style {
        Style {
            dir: Dir::Col,
            w: Len::Auto,
            h: Len::Auto,
            min_w: 0.0,
            max_w: f32::INFINITY,
            min_h: 0.0,
            max_h: f32::INFINITY,
            pad: Edges::default(),
            gap: 0.0,
            cross: None,
            main: Main::Start,
            align_self: None,
            grid: None,
            wrap: None,
            scroll: false,
            clip: false,
            place: pt(0.0, 0.0),
            offset: pt(0.0, 0.0),
            bg: Fill::None,
            bg_hover: None,
            bg_press: None,
            border: 0.0,
            border_fill: Fill::None,
            border_hover: None,
            radius: 0.0,
            shadow: None,
            opacity: 1.0,
            lift: 0.0,
            block: false,
            enter: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    Arrow,
    Hand,
    Text,
    Cross,
    Move,
    SizeWE,
    SizeNS,
    SizeNWSE,
    SizeNESW,
    No,
    Hidden,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub win: bool,
}

impl Mods {
    pub const NONE: Mods = Mods { ctrl: false, shift: false, alt: false, win: false };
    pub const CTRL: Mods = Mods { ctrl: true, shift: false, alt: false, win: false };
    pub const SHIFT: Mods = Mods { ctrl: false, shift: true, alt: false, win: false };

    pub fn none(self) -> bool {
        self == Mods::NONE
    }
}

/// Key press: a Windows virtual key code and the modifiers held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub vk: u16,
    pub mods: Mods,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointerKind {
    Down(Button),
    /// Second press of a double click.
    Double,
    Move,
    Up(Button),
    Wheel(f32),
    Leave,
}

/// Pointer event delivered to a custom canvas. Positions are relative to the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasEvent {
    pub kind: PointerKind,
    pub pos: Point,
    pub size: Size,
    pub mods: Mods,
}

/// Animated state handed to custom painters.
#[derive(Clone, Copy, Debug, Default)]
pub struct NodeState {
    pub hover: f32,
    pub press: f32,
    pub focus: bool,
    /// Seconds, always growing.
    pub time: f64,
    /// The person asked Windows for no animations.
    pub still: bool,
}

pub type PaintFn = Rc<dyn Fn(&mut Painter<'_>, Rect, NodeState)>;
pub type CanvasFn<M> = Rc<dyn Fn(CanvasEvent) -> Option<M>>;

/// What assistive technologies announce.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Role {
    #[default]
    None,
    Button,
    Toggle,
    Radio,
    Slider,
    Field,
    Select,
    Tab,
    Heading,
    Label,
    /// Text that comes and goes by itself, and is read out loud when it comes.
    Message,
    Image,
    Dialog,
}

pub enum Kind<M> {
    Box,
    /// Takes the space left along the direction of the container and nothing across it.
    Space,
    Text {
        text: String,
        style: TextStyle,
        color: Color,
        hover: Option<Color>,
    },
    Icon {
        icon: Icon,
        size: f32,
        color: Color,
        hover: Option<Color>,
        weight: f32,
    },
    Picture {
        image: Image,
        cover: bool,
        radius: f32,
    },
    Canvas {
        paint: PaintFn,
        pointer: Option<CanvasFn<M>>,
    },
    Toggle {
        on: bool,
        look: ToggleLook,
    },
    /// Row of equal options with a highlight that slides to the selected one.
    Segments {
        selected: usize,
        thumb: Fill,
        line: Color,
        radius: f32,
    },
    Slider {
        value: f32,
        min: f32,
        max: f32,
        step: f32,
        change: Rc<dyn Fn(f32) -> M>,
        look: SliderLook,
    },
    Field(FieldSpec<M>),
    /// Drop-down. With children, they are what the closed control shows, instead of a field with the chosen option.
    Select {
        options: Vec<(String, M)>,
        selected: usize,
        look: SelectLook,
    },
    Hotkey {
        value: String,
        record: Rc<dyn Fn(Chord) -> Option<M>>,
        look: FieldLook,
        prompt: String,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct ToggleLook {
    pub on: Color,
    pub off: Color,
    pub knob: Color,
    pub knob_on: Color,
    pub line: Color,
}

#[derive(Clone, Copy, Debug)]
pub struct SliderLook {
    pub fill: Color,
    pub track: Color,
    pub knob: Color,
    pub line: Color,
}

#[derive(Clone, Copy, Debug)]
pub struct FieldLook {
    pub bg: Color,
    pub bg_focus: Color,
    pub line: Color,
    pub line_focus: Color,
    pub text: Color,
    pub hint: Color,
    pub selection: Color,
}

#[derive(Clone, Debug)]
pub struct SelectLook {
    pub field: FieldLook,
    pub menu: Color,
    pub menu_line: Color,
    pub hover: Color,
    pub check: Color,
    pub shadow: Shadow,
}

pub struct FieldSpec<M> {
    pub value: String,
    pub hint: String,
    pub change: Rc<dyn Fn(String) -> M>,
    /// Sent when Enter is pressed or the field loses the focus after an edit.
    pub commit: Option<Rc<dyn Fn(String) -> M>>,
    pub style: TextStyle,
    pub look: FieldLook,
    pub max_len: usize,
}

pub struct Actions<M> {
    pub click: Option<M>,
    /// The second press of a double click is not another click.
    pub once: bool,
    pub right: Option<M>,
    /// The pointer moved away with the button held: start of a drag and drop.
    pub drag: Option<M>,
    pub hover: Option<Rc<dyn Fn(bool) -> M>>,
    pub disabled: bool,
    pub focusable: bool,
    pub cursor: Option<Cursor>,
    pub tip: Option<String>,
    /// Behaves as a title bar: dragging moves the window.
    pub caption: bool,
}

impl<M> Default for Actions<M> {
    fn default() -> Self {
        Actions {
            click: None,
            once: false,
            right: None,
            drag: None,
            hover: None,
            disabled: false,
            focusable: false,
            cursor: None,
            tip: None,
            caption: false,
        }
    }
}

pub struct Node<M> {
    pub key: Option<Id>,
    pub kind: Kind<M>,
    pub style: Style,
    pub kids: Vec<Node<M>>,
    pub act: Actions<M>,
    pub role: Role,
    pub label: Option<String>,
    /// Current option of a group (navigation item, segment).
    pub selected: bool,
}

impl<M> Node<M> {
    pub fn new(kind: Kind<M>) -> Node<M> {
        Node {
            key: None,
            kind,
            style: Style::default(),
            kids: Vec::new(),
            act: Actions::default(),
            role: Role::None,
            label: None,
            selected: false,
        }
    }

    pub fn key(mut self, name: &str) -> Self {
        self.key = Some(id(name));
        self
    }

    pub fn child(mut self, n: Node<M>) -> Self {
        self.kids.push(n);
        self
    }

    pub fn child_if(self, cond: bool, n: impl FnOnce() -> Node<M>) -> Self {
        if cond { self.child(n()) } else { self }
    }

    pub fn child_opt(self, n: Option<Node<M>>) -> Self {
        match n {
            Some(n) => self.child(n),
            None => self,
        }
    }

    pub fn children(mut self, n: impl IntoIterator<Item = Node<M>>) -> Self {
        self.kids.extend(n);
        self
    }

    // Size
    pub fn w(mut self, v: f32) -> Self {
        self.style.w = Len::Px(v);
        self
    }
    pub fn h(mut self, v: f32) -> Self {
        self.style.h = Len::Px(v);
        self
    }
    pub fn size(self, w: f32, h: f32) -> Self {
        self.w(w).h(h)
    }
    pub fn fill_w(mut self) -> Self {
        self.style.w = Len::Fill(1.0);
        self
    }
    pub fn fill_h(mut self) -> Self {
        self.style.h = Len::Fill(1.0);
        self
    }
    pub fn fill(self) -> Self {
        self.fill_w().fill_h()
    }
    pub fn weight_w(mut self, v: f32) -> Self {
        self.style.w = Len::Fill(v);
        self
    }
    pub fn min_w(mut self, v: f32) -> Self {
        self.style.min_w = v;
        self
    }
    pub fn max_w(mut self, v: f32) -> Self {
        self.style.max_w = v;
        self
    }
    pub fn min_h(mut self, v: f32) -> Self {
        self.style.min_h = v;
        self
    }
    pub fn max_h(mut self, v: f32) -> Self {
        self.style.max_h = v;
        self
    }

    // Spacing and alignment
    pub fn pad(mut self, v: f32) -> Self {
        self.style.pad = Edges::all(v);
        self
    }
    pub fn pad_xy(mut self, x: f32, y: f32) -> Self {
        self.style.pad = Edges::xy(x, y);
        self
    }
    pub fn pad_ltrb(mut self, l: f32, t: f32, r: f32, b: f32) -> Self {
        self.style.pad = Edges::new(l, t, r, b);
        self
    }
    pub fn gap(mut self, v: f32) -> Self {
        self.style.gap = v;
        self
    }
    pub fn cross(mut self, v: Cross) -> Self {
        self.style.cross = Some(v);
        self
    }
    pub fn main(mut self, v: Main) -> Self {
        self.style.main = v;
        self
    }
    pub fn align_self(mut self, v: Cross) -> Self {
        self.style.align_self = Some(v);
        self
    }
    /// Centers the children on both axes.
    pub fn center(self) -> Self {
        self.cross(Cross::Center).main(Main::Center)
    }
    /// Lays the children out in equal columns at least `min_col` wide.
    pub fn grid(mut self, min_col: f32) -> Self {
        self.style.grid = Some(min_col);
        self
    }
    /// For rows: when the children do not fit side by side, the ones left over go to the next line and the flexible
    /// spaces disappear.
    pub fn wrap(mut self, line_gap: f32) -> Self {
        self.style.wrap = Some(line_gap);
        self
    }
    pub fn scroll(mut self) -> Self {
        self.style.scroll = true;
        self
    }
    pub fn clip(mut self) -> Self {
        self.style.clip = true;
        self
    }
    /// Position inside a stack, as fractions of the free space, plus an offset.
    pub fn place(mut self, fx: f32, fy: f32) -> Self {
        self.style.place = pt(fx, fy);
        self
    }
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.style.offset = pt(x, y);
        self
    }

    // Look
    pub fn bg(mut self, f: impl Into<Fill>) -> Self {
        self.style.bg = f.into();
        self
    }
    pub fn bg_states(mut self, hover: Color, press: Color) -> Self {
        self.style.bg_hover = Some(hover);
        self.style.bg_press = Some(press);
        self
    }
    pub fn border(mut self, width: f32, f: impl Into<Fill>) -> Self {
        self.style.border = width;
        self.style.border_fill = f.into();
        self
    }
    pub fn border_hover(mut self, c: Color) -> Self {
        self.style.border_hover = Some(c);
        self
    }
    pub fn radius(mut self, v: f32) -> Self {
        self.style.radius = v;
        self
    }
    pub fn shadow(mut self, s: Shadow) -> Self {
        self.style.shadow = Some(s);
        self
    }
    pub fn opacity(mut self, v: f32) -> Self {
        self.style.opacity = v;
        self
    }
    pub fn lift(mut self, v: f32) -> Self {
        self.style.lift = v;
        self
    }
    pub fn enter(mut self, slide: f32) -> Self {
        self.style.enter = slide;
        self
    }
    pub fn selected(mut self, v: bool) -> Self {
        self.selected = v;
        self
    }
    pub fn block(mut self) -> Self {
        self.style.block = true;
        self
    }

    // Behaviour
    pub fn on_click(mut self, m: M) -> Self {
        self.act.click = Some(m);
        self.act.focusable = true;
        self.act.cursor.get_or_insert(Cursor::Hand);
        if self.role == Role::None {
            self.role = Role::Button;
        }
        self
    }
    /// A double click counts as one. For a button that asks to be clicked again, which would answer by itself.
    pub fn once(mut self) -> Self {
        self.act.once = true;
        self
    }
    pub fn on_right(mut self, m: M) -> Self {
        self.act.right = Some(m);
        self
    }
    pub fn on_drag(mut self, m: M) -> Self {
        self.act.drag = Some(m);
        self
    }
    pub fn on_hover(mut self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.act.hover = Some(Rc::new(f));
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.act.disabled = v;
        self
    }
    pub fn no_focus(mut self) -> Self {
        self.act.focusable = false;
        self
    }
    pub fn cursor(mut self, c: Cursor) -> Self {
        self.act.cursor = Some(c);
        self
    }
    pub fn tip(mut self, s: impl Into<String>) -> Self {
        self.act.tip = Some(s.into());
        self
    }
    pub fn caption(mut self) -> Self {
        self.act.caption = true;
        self
    }
    pub fn role(mut self, r: Role) -> Self {
        self.role = r;
        self
    }
    pub fn label(mut self, s: impl Into<String>) -> Self {
        self.label = Some(s.into());
        self
    }

    /// Gives a name to the fields, sliders and choices inside that have none: usually the text beside them.
    pub fn name_controls(mut self, s: &str) -> Self {
        let bare =
            matches!(self.kind, Kind::Slider { .. } | Kind::Field(_) | Kind::Select { .. } | Kind::Hotkey { .. });
        if bare && self.label.is_none() {
            self.label = Some(s.into());
        }
        self.kids = self.kids.into_iter().map(|k| k.name_controls(s)).collect();
        self
    }

    // Text shortcuts (no effect on other nodes)
    fn text_style(mut self, f: impl FnOnce(&mut TextStyle)) -> Self {
        match &mut self.kind {
            Kind::Text { style, .. } => f(style),
            Kind::Field(s) => f(&mut s.style),
            _ => {}
        }
        self
    }
    pub fn weight(self, v: u16) -> Self {
        self.text_style(|s| s.weight = v)
    }
    pub fn font_size(self, v: f32) -> Self {
        self.text_style(|s| s.size = v)
    }
    pub fn face(self, v: Face) -> Self {
        self.text_style(|s| s.face = v)
    }
    pub fn align(self, v: Align) -> Self {
        self.text_style(|s| s.align = v)
    }
    pub fn leading(self, v: f32) -> Self {
        self.text_style(|s| s.leading = v)
    }
    pub fn one_line(self) -> Self {
        self.text_style(|s| s.max_lines = 1)
    }
    pub fn max_lines(self, v: u32) -> Self {
        self.text_style(|s| s.max_lines = v)
    }
    pub fn color(mut self, c: Color) -> Self {
        match &mut self.kind {
            Kind::Text { color, .. } | Kind::Icon { color, .. } => *color = c,
            _ => {}
        }
        self
    }
    /// Color taken when the closest clickable ancestor is hovered.
    pub fn hover_color(mut self, c: Color) -> Self {
        match &mut self.kind {
            Kind::Text { hover, .. } | Kind::Icon { hover, .. } => *hover = Some(c),
            _ => {}
        }
        self
    }

    /// First text found in the subtree: default name for assistive technologies.
    pub fn text_content(&self) -> Option<&str> {
        if let Some(l) = &self.label {
            return Some(l);
        }
        if let Kind::Text { text, .. } = &self.kind {
            return Some(text);
        }
        self.kids.iter().find_map(|k| k.text_content()).or(self.act.tip.as_deref())
    }
}

pub fn col<M>() -> Node<M> {
    Node::new(Kind::Box)
}

pub fn row<M>() -> Node<M> {
    let mut n = Node::new(Kind::Box);
    n.style.dir = Dir::Row;
    n
}

pub fn stack<M>() -> Node<M> {
    let mut n = Node::new(Kind::Box);
    n.style.dir = Dir::Stack;
    n
}

/// Flexible empty space.
pub fn spacer<M>() -> Node<M> {
    Node::new(Kind::Space).fill()
}

pub fn text<M>(s: impl Into<String>, size: f32, color: Color) -> Node<M> {
    Node::new(Kind::Text { text: s.into(), style: TextStyle::new(size, 400), color, hover: None })
}

pub fn icon<M>(icon: Icon, size: f32, color: Color) -> Node<M> {
    Node::new(Kind::Icon { icon, size, color, hover: None, weight: 1.9 })
}

pub fn picture<M>(image: Image) -> Node<M> {
    Node::new(Kind::Picture { image, cover: true, radius: 0.0 })
}

pub fn canvas<M>(paint: impl Fn(&mut Painter<'_>, Rect, NodeState) + 'static) -> Node<M> {
    Node::new(Kind::Canvas { paint: Rc::new(paint), pointer: None })
}
