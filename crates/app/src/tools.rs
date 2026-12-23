//! Markup toolbar shared by the capture overlay and the editor.

use atlas_ui::*;

use crate::hub::STROKES;
use crate::markup::{Markup, Tool};
use crate::strings::{T, t, tf};
use crate::widgets::*;

/// Change to the markup asked by a toolbar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    Tool(Tool),
    Color(Color),
    Width(f32),
    Fill(bool),
    FirstStep(u32),
    Undo,
    Redo,
    Clear,
    Delete,
    Duplicate,
    Front,
    Back,
}

pub fn apply(m: &mut Markup, e: Edit) {
    match e {
        Edit::Tool(x) => m.choose(x),
        Edit::Color(c) => m.set_color(c),
        Edit::Width(w) => m.set_width(w),
        Edit::Fill(f) => m.set_fill(f),
        Edit::FirstStep(n) => m.set_first_step(n),
        Edit::Undo => m.undo(),
        Edit::Redo => m.redo(),
        Edit::Clear => m.clear(),
        Edit::Delete => {
            m.delete_selected();
        }
        Edit::Duplicate => {
            m.duplicate_selected();
        }
        Edit::Front => {
            m.reorder_selected(true);
        }
        Edit::Back => {
            m.reorder_selected(false);
        }
    }
}

/// Side of a toolbar button and space around separators.
pub const TOOL: f32 = 34.0;
pub const GAP: f32 = 2.0;
pub const SEP: f32 = 13.0;

/// Toolbar button. It does not take the keyboard focus: the keys belong to the picture.
pub fn tool<M: Message>(t: &Theme, ic: Icon, tip: &str, active: bool, msg: M) -> Node<M> {
    let c = if active { t.on_accent } else { t.text2 };
    let n = row()
        .size(TOOL, TOOL)
        .main(Main::Center)
        .radius(9.0)
        .child(icon(ic, 17.0, c).hover_color(if active { t.on_accent } else { t.text }))
        .on_click(msg)
        .no_focus()
        .tip(tip)
        .label(tip)
        .role(Role::Button)
        .selected(active);
    if active {
        n.bg(t.accent_fill()).bg_states(Color::WHITE.with_alpha(0.1), Color::BLACK.with_alpha(0.12))
    } else {
        n.bg_states(t.text.with_alpha(0.09), t.text.with_alpha(0.15))
    }
}

pub fn separator<M>(t: &Theme) -> Node<M> {
    row().size(SEP, 20.0).main(Main::Center).child(col().size(1.0, 20.0).bg(t.line_strong))
}

/// "Name (key)".
pub fn with_key(name: &str, key: &str) -> String {
    format!("{name}  ({key})")
}

const GROUPS: [&[Tool]; 3] = [
    &[Tool::Select],
    &[Tool::Arrow, Tool::Rect, Tool::Ellipse, Tool::Line, Tool::Pen, Tool::Marker, Tool::Text, Tool::Step],
    &[Tool::Redact, Tool::Blur, Tool::Pixelate, Tool::Spot, Tool::Ruler],
];

/// Every tool, in groups.
pub fn palette<M: Message>(th: &Theme, m: &Markup, wrap: impl Fn(Edit) -> M) -> Node<M> {
    let mut r = row().gap(GAP);
    for (i, g) in GROUPS.iter().enumerate() {
        if i > 0 {
            r = r.child(separator(th));
        }
        for x in *g {
            let (ic, name, key) = x.info();
            let b = tool(th, ic, &with_key(t(name), &key.to_string()), m.tool == *x, wrap(Edit::Tool(*x)));
            r = r.child(b.label(t(name)).role(Role::Radio));
        }
    }
    r
}

/// Width of [`palette`], so the overlay knows where it fits.
pub fn palette_width() -> f32 {
    let n = Tool::ALL.len() as f32;
    n * TOOL + 2.0 * SEP + (n + 1.0) * GAP
}

/// True when there is something to adjust or to say about the current tool or object.
pub fn has_style(m: &Markup) -> bool {
    let x = m.context();
    x.has_color() || x.has_width() || x.has_fill() || hint(m).is_some()
}

/// How to use a tool that has to be dragged over something, until there is an example of it.
fn hint(m: &Markup) -> Option<&'static str> {
    let x = m.context();
    let how = match x {
        Tool::Redact | Tool::Blur | Tool::Pixelate => T::DragToHide,
        Tool::Spot => T::DragToHighlight,
        _ => return None,
    };
    (!m.items.iter().any(|i| i.shape.tool() == x)).then(|| t(how))
}

/// Options of the current tool, or of the selected object.
pub fn style<M: Message>(th: &Theme, m: &Markup, wrap: impl Fn(Edit) -> M + Clone + 'static) -> Node<M> {
    let x = m.context();
    // Groups of options, with a line between them.
    let mut groups: Vec<Node<M>> = Vec::new();
    let group = || row().gap(4.0).h(TOOL);
    if x.has_color() {
        let now = m.current_color();
        groups.push(group().children(STROKES.iter().chain(&["#111318"]).map(|c| {
            let c = Color::parse_hex(c).unwrap();
            let on = c.to_hex() == now.to_hex();
            swatch(th, c, on, &tf(T::ColorName, &[("c", &c.to_hex())]), wrap(Edit::Color(c)))
                .size(28.0, 30.0)
                .no_focus()
        })));
    }
    if let Some((min, max, step)) = x.sizes() {
        let w = m.current_width();
        let (c, name) = (if x.is_effect() { th.text2 } else { m.current_color() }, t(size_name(x)));
        let wrap = wrap.clone();
        groups.push(
            group()
                .child(canvas(move |p, r, _| size_sample(p, r, x, w, c)).size(24.0, 24.0).tip(name))
                .child(slider(th, (w, min, max, step), move |v| wrap(Edit::Width(v))).w(112.0).label(name)),
        );
    }
    if x.has_fill() {
        let on = m.current_fill();
        let name = t(if x == Tool::Text { T::FillText } else { T::Fill });
        groups.push(group().child(chip(th, name, on, wrap(Edit::Fill(!on)))));
    }
    if x == Tool::Step {
        let n = first_step(m);
        groups.push(
            group()
                .child(text(t(T::StartAt), 12.5, th.text2).one_line())
                .child(
                    tool(th, Icon::Minus, "−1", false, wrap(Edit::FirstStep(n.saturating_sub(1).max(1))))
                        .size(26.0, 28.0),
                )
                .child(text(n.to_string(), 13.5, th.text).weight(650).align(Align::Center).w(26.0))
                .child(tool(th, Icon::Plus, "+1", false, wrap(Edit::FirstStep(n + 1))).size(26.0, 28.0)),
        );
    }
    if let Some(s) = hint(m) {
        groups.push(group().pad_xy(6.0, 0.0).child(text(s, 12.5, th.text2).one_line()));
    }
    let mut r = row().gap(4.0).h(TOOL);
    for (i, g) in groups.into_iter().enumerate() {
        r = r.child_if(i > 0, || separator(th)).child(g);
    }
    r
}

/// What the size of a tool is called.
fn size_name(x: Tool) -> T {
    if x.is_effect() { T::Strength } else { T::Thickness }
}

/// Shows how big a size is: a dot as thick as the line, a mosaic with blocks as big as the ones of the picture or a spot
/// as soft as the blur.
fn size_sample(p: &mut Painter<'_>, r: Rect, x: Tool, w: f32, c: Color) {
    let m = r.center();
    match x {
        Tool::Pixelate => {
            let q = rect(m.x - 10.0, m.y - 10.0, 20.0, 20.0);
            let side = 2.5 + w * 0.27;
            p.clip_round(q, 5.0, |p| {
                p.fill_rect(q, c.fade(0.3));
                let n = (20.0 / side).ceil() as i32;
                for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).filter(|(i, j)| (i + j) % 2 == 0) {
                    p.fill_rect(rect(q.x + i as f32 * side, q.y + j as f32 * side, side, side), c);
                }
            });
        }
        Tool::Blur => {
            let (edge, d) = ((w / 28.0).min(1.0), 20.0);
            let soft = vec![(0.0, c), (1.0 - edge * 0.95, c), (1.0, c.with_alpha(0.0))];
            p.fill_ellipse(rect(m.x - d / 2.0, m.y - d / 2.0, d, d), Fill::Radial(pt(0.5, 0.5), 0.5, soft));
        }
        _ => {
            let d = (3.0 + w * 0.95).min(20.0);
            p.fill_ellipse(rect(m.x - d / 2.0, m.y - d / 2.0, d, d), c);
        }
    }
}

const OBJECT_BAR: Size = Size { w: 4.0 * TOOL + 3.0 * GAP + 8.0, h: TOOL + 8.0 };

/// Actions of the selected object, floating next to it. Everything is in DIP: `object` is where it is, `area` where the
/// bar may be and `avoid` the place of the main toolbar.
pub fn object_bar<M: Message>(th: &Theme, object: Rect, area: Rect, avoid: Rect, wrap: impl Fn(Edit) -> M) -> Node<M> {
    let (w, h) = (OBJECT_BAR.w, OBJECT_BAR.h);
    let x = object.center().x - w / 2.0;
    let place = |y: f32| rect(x, y, w, h).clamp_into(area.inflate(-8.0));
    let spots = [object.y - h - 16.0, object.bottom() + 16.0, object.y + 8.0];
    let free = |y: &f32| {
        let r = place(*y);
        (r.y - y).abs() < 1.0 && r.intersect(avoid.inflate(6.0)).is_empty()
    };
    let r = place(spots.iter().copied().find(free).unwrap_or(spots[0]));
    row()
        .size(w, h)
        .pad(4.0)
        .gap(GAP)
        .child(tool(th, Icon::Copy, &with_key(t(T::DuplicateItem), "Ctrl+D"), false, wrap(Edit::Duplicate)))
        .child(tool(th, Icon::BringToFront, &with_key(t(T::ToFront), "Page Up"), false, wrap(Edit::Front)))
        .child(tool(th, Icon::SendToBack, &with_key(t(T::ToBack), "Page Down"), false, wrap(Edit::Back)))
        .child(tool(th, Icon::Trash2, &with_key(t(T::DeleteItem), "Del"), false, wrap(Edit::Delete)))
        .bg(th.raised)
        .border(1.0, th.line_strong)
        .radius(12.0)
        .shadow(th.shadow_big)
        .block()
        .cursor(Cursor::Arrow)
        .offset(r.x, r.y)
        .key("object")
        .enter(4.0)
}

/// Same options of [`style`], stacked for a side panel.
pub fn style_panel<M: Message>(th: &Theme, m: &Markup, wrap: impl Fn(Edit) -> M + Clone + 'static) -> Node<M> {
    let x = m.context();
    let mut c = col().fill_w().gap(12.0);
    if x.has_color() {
        let now = m.current_color();
        c = c.child(col().fill_w().grid(30.0).gap(6.0).children(STROKES.iter().chain(&["#111318"]).map(|v| {
            let v = Color::parse_hex(v).unwrap();
            swatch(th, v, v.to_hex() == now.to_hex(), &tf(T::ColorName, &[("c", &v.to_hex())]), wrap(Edit::Color(v)))
                .size(30.0, 30.0)
                .no_focus()
        })));
    }
    if let Some((min, max, step)) = x.sizes() {
        let w = m.current_width();
        let wrap = wrap.clone();
        c = c.child(labelled(
            th,
            t(size_name(x)),
            &format!("{w:.0}"),
            slider(th, (w, min, max, step), move |v| wrap(Edit::Width(v))),
        ));
    }
    if x.has_fill() {
        let on = m.current_fill();
        let name = t(if x == Tool::Text { T::FillText } else { T::Fill });
        c = c.child(option(th, name, on, wrap(Edit::Fill(!on))));
    }
    if x == Tool::Step {
        let n = first_step(m);
        c = c.child(
            row()
                .fill_w()
                .child(text(t(T::StartAt), 13.0, th.text2).one_line().fill_w())
                .child(
                    tool(th, Icon::Minus, "−1", false, wrap(Edit::FirstStep(n.saturating_sub(1).max(1))))
                        .size(28.0, 28.0),
                )
                .child(text(n.to_string(), 13.5, th.text).weight(650).align(Align::Center).w(30.0))
                .child(tool(th, Icon::Plus, "+1", false, wrap(Edit::FirstStep(n + 1))).size(28.0, 28.0)),
        );
    }
    c.child_opt(hint(m).map(|s| text(s, 12.5, th.text3)))
}

fn first_step(m: &Markup) -> u32 {
    let drawn =
        m.items.iter().filter_map(|i| if let crate::markup::Shape::Step(_, n) = i.shape { Some(n) } else { None });
    drawn.min().unwrap_or(m.first_step)
}

/// Slider with its name and value above.
pub fn labelled<M: Message>(th: &Theme, name: &str, value: &str, slider: Node<M>) -> Node<M> {
    col()
        .fill_w()
        .gap(5.0)
        .child(
            row()
                .fill_w()
                .child(text(name, 13.0, th.text2).one_line().fill_w())
                .child(text(value, 12.5, th.text3).weight(550).one_line()),
        )
        .child(slider.fill_w().label(name).no_focus())
}

/// Line with a name and a switch.
pub fn option<M: Message>(th: &Theme, name: &str, on: bool, msg: M) -> Node<M> {
    row()
        .fill_w()
        .h(32.0)
        .pad_xy(8.0, 0.0)
        .radius(8.0)
        .bg_states(th.text.with_alpha(0.04), th.text.with_alpha(0.08))
        .child(text(name, 13.0, th.text2).one_line().fill_w().hover_color(th.text))
        .child(Node::new(Kind::Toggle { on, look: toggle_look(th) }))
        .on_click(msg)
        .no_focus()
        .role(Role::Toggle)
        .label(name)
}

/// Small on/off button with a word.
pub fn chip<M: Message>(th: &Theme, name: &str, on: bool, msg: M) -> Node<M> {
    let c = if on { th.text } else { th.text2 };
    row()
        .h(28.0)
        .pad_xy(11.0, 0.0)
        .gap(6.0)
        .radius(8.0)
        .bg(if on { th.accent_soft } else { Color::TRANSPARENT })
        .border(1.0, if on { th.accent_line } else { th.line_strong })
        .bg_states(th.text.with_alpha(0.08), th.text.with_alpha(0.14))
        .child_if(on, || icon(Icon::Check, 14.0, th.accent_text))
        .child(text(name, 12.5, c).weight(600).one_line())
        .on_click(msg)
        .no_focus()
        .role(Role::Toggle)
        .label(name)
        .selected(on)
}
