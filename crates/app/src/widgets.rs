//! Building blocks shared by every window, so that all of them speak the same visual language.

use std::rc::Rc;

use atlas_ui::node::{FieldLook, FieldSpec, Kind, SelectLook, SliderLook, ToggleLook};
use atlas_ui::*;

use crate::strings::{T, t};

pub const R_CARD: f32 = 14.0;
pub const R_CTRL: f32 = 9.0;

pub trait Message: Clone + 'static {}
impl<M: Clone + 'static> Message for M {}

// ---- Text ---------------------------------------------------------------------------------------------------------

pub fn h1<M>(t: &Theme, s: &str) -> Node<M> {
    text(s, 27.0, t.text).weight(620).face(Face::Display).role(Role::Heading)
}

pub fn h2<M>(t: &Theme, s: &str) -> Node<M> {
    text(s, 15.0, t.text).weight(600).role(Role::Heading)
}

pub fn body<M>(t: &Theme, s: impl Into<String>) -> Node<M> {
    text(s, 13.5, t.text2).leading(1.45)
}

pub fn small<M>(t: &Theme, s: impl Into<String>) -> Node<M> {
    text(s, 12.5, t.text2).leading(1.4)
}

// ---- Buttons ------------------------------------------------------------------------------------------------------

fn button<M: Message>(label: &str, ic: Option<Icon>, color: Color, msg: M) -> Node<M> {
    row()
        .h(36.0)
        .pad_xy(if label.is_empty() { 10.0 } else { 15.0 }, 0.0)
        .gap(8.0)
        .main(Main::Center)
        .radius(R_CTRL)
        .child_opt(ic.map(|i| icon(i, 16.0, color)))
        .child_if(!label.is_empty(), || text(label, 13.5, color).weight(600).one_line())
        .on_click(msg)
        .role(Role::Button)
}

/// Main action of a page.
pub fn primary<M: Message>(t: &Theme, label: &str, ic: Option<Icon>, msg: M) -> Node<M> {
    let veil = if t.on_accent.luminance() > 0.5 { Color::WHITE } else { Color::BLACK };
    button(label, ic, t.on_accent, msg)
        .bg(t.accent_fill())
        .bg_states(veil.with_alpha(0.12), Color::BLACK.with_alpha(0.14))
        .shadow(Shadow { blur: 14.0, dy: 4.0, color: t.accent.with_alpha(if t.dark { 0.32 } else { 0.26 }) })
}

pub fn secondary<M: Message>(t: &Theme, label: &str, ic: Option<Icon>, msg: M) -> Node<M> {
    button(label, ic, t.text, msg)
        .bg(t.surface)
        .bg_states(t.surface_hover, t.surface_press)
        .border(1.0, t.line)
        .border_hover(t.line_strong)
}

pub fn danger<M: Message>(t: &Theme, label: &str, ic: Option<Icon>, msg: M) -> Node<M> {
    let on = t.danger.readable_text();
    button(label, ic, on, msg)
        .bg(t.danger)
        .bg_states(t.danger.mix(Color::WHITE, 0.12), t.danger.mix(Color::BLACK, 0.12))
}

/// Text-only action.
pub fn link<M: Message>(t: &Theme, label: &str, ic: Option<Icon>, msg: M) -> Node<M> {
    row()
        .h(30.0)
        .pad_xy(9.0, 0.0)
        .gap(6.0)
        .radius(7.0)
        .child(text(label, 13.0, t.accent_text).weight(600).one_line())
        .child_opt(ic.map(|i| icon(i, 15.0, t.accent_text)))
        .bg_states(t.accent_soft, t.accent_soft.fade(1.4))
        .on_click(msg)
        .role(Role::Button)
}

/// Square button with only an icon. The tip is also its accessible name.
pub fn icon_button<M: Message>(t: &Theme, ic: Icon, tip: &str, msg: M) -> Node<M> {
    row()
        .size(32.0, 32.0)
        .main(Main::Center)
        .radius(8.0)
        .child(icon(ic, 16.5, t.text2).hover_color(t.text))
        .bg_states(t.text.with_alpha(0.08), t.text.with_alpha(0.13))
        .on_click(msg)
        .tip(tip)
        .label(tip)
        .role(Role::Button)
}

// ---- Controls -----------------------------------------------------------------------------------------------------

pub fn toggle_look(t: &Theme) -> ToggleLook {
    ToggleLook {
        on: t.accent,
        off: t.field,
        knob: if t.dark { Color::rgb(0xB9C0CF) } else { Color::rgb(0x6A7387) },
        knob_on: t.on_accent,
        line: t.line_strong,
    }
}

pub fn field_look(t: &Theme) -> FieldLook {
    FieldLook {
        bg: t.field,
        bg_focus: if t.dark { Color::rgb(0x14161D) } else { Color::WHITE },
        line: t.line,
        line_focus: t.accent_text,
        text: t.text,
        hint: t.text3,
        selection: t.accent.with_alpha(0.35),
    }
}

pub fn select_look(t: &Theme) -> SelectLook {
    SelectLook {
        field: FieldLook { bg: t.surface, ..field_look(t) },
        menu: t.raised,
        menu_line: t.line_strong,
        hover: t.surface_hover,
        check: t.accent_text,
        shadow: t.shadow_big,
    }
}

pub fn select<M: Message>(t: &Theme, options: Vec<(String, M)>, selected: usize) -> Node<M> {
    Node::new(Kind::Select { options, selected, look: select_look(t) }).min_w(150.0)
}

pub fn slider<M: Message>(t: &Theme, v: (f32, f32, f32, f32), f: impl Fn(f32) -> M + 'static) -> Node<M> {
    let (value, min, max, step) = v;
    let look = SliderLook {
        fill: t.accent,
        track: t.text.with_alpha(0.16),
        knob: if t.dark { Color::rgb(0x2A2E39) } else { Color::WHITE },
        line: t.line_strong,
    };
    Node::new(Kind::Slider { value, min, max, step, change: Rc::new(f), look }).w(150.0)
}

pub fn field<M: Message>(
    t: &Theme,
    value: &str,
    hint: &str,
    change: impl Fn(String) -> M + 'static,
    commit: Option<Rc<dyn Fn(String) -> M>>,
) -> Node<M> {
    Node::new(Kind::Field(FieldSpec {
        value: value.into(),
        hint: hint.into(),
        change: Rc::new(change),
        commit,
        style: TextStyle::new(13.5, 400),
        look: field_look(t),
        max_len: 400,
    }))
}

pub fn hotkey<M: Message>(t: &Theme, value: &str, prompt: &str, f: impl Fn(Chord) -> Option<M> + 'static) -> Node<M> {
    Node::new(Kind::Hotkey { value: value.into(), record: Rc::new(f), look: field_look(t), prompt: prompt.into() })
}

/// Row of equal options with a sliding highlight.
pub fn segmented<M: Message>(t: &Theme, options: Vec<(String, Option<Icon>, M)>, selected: usize) -> Node<M> {
    let thumb = if t.dark { Color::rgb(0x2C313E) } else { Color::WHITE };
    let mut n = Node::new(Kind::Segments { selected, thumb: thumb.into(), line: t.line, radius: 7.0 });
    n.style.dir = Dir::Row;
    n.pad(3.0).gap(2.0).bg(t.field).border(1.0, t.line).radius(10.0).children(options.into_iter().enumerate().map(
        |(i, (label, ic, msg))| {
            let on = i == selected;
            let c = if on { t.text } else { t.text2 };
            row()
                .h(28.0)
                .pad_xy(12.0, 0.0)
                .gap(7.0)
                .radius(7.0)
                .main(Main::Center)
                .child_opt(ic.map(|i| icon(i, 15.0, if on { t.accent_text } else { t.text2 }).hover_color(t.text)))
                .child(text(label, 13.0, c).weight(if on { 600 } else { 500 }).hover_color(t.text).one_line())
                .on_click(msg)
                .role(Role::Radio)
                .selected(on)
        },
    ))
}

// ---- Containers ---------------------------------------------------------------------------------------------------

pub fn card<M>(t: &Theme) -> Node<M> {
    col().bg(t.surface).border(1.0, t.line).radius(R_CARD)
}

pub fn divider<M>(t: &Theme) -> Node<M> {
    col().h(1.0).fill_w().bg(t.line)
}

/// Rounded square with an icon, used to give each setting a visual anchor.
pub fn tile<M>(t: &Theme, ic: Icon) -> Node<M> {
    row().size(36.0, 36.0).main(Main::Center).radius(10.0).bg(t.accent_soft).child(icon(ic, 17.5, t.accent_text))
}

/// One line of a settings group: icon, title and explanation on the left, control on the right.
pub fn setting<M>(t: &Theme, ic: Icon, title: &str, about: &str, control: Node<M>) -> Node<M> {
    row()
        .fill_w()
        .min_h(64.0)
        .pad_xy(16.0, 12.0)
        .gap(14.0)
        .child(tile(t, ic))
        .child(
            col()
                .fill_w()
                .gap(2.0)
                .child(text(title, 14.0, t.text).weight(550))
                .child_if(!about.is_empty(), || small(t, about)),
        )
        .child(control.name_controls(title))
}

/// Setting with an on/off switch. The whole line can be clicked.
pub fn switch<M: Message>(t: &Theme, ic: Icon, title: &str, about: &str, on: bool, msg: M) -> Node<M> {
    let toggle = Node::new(Kind::Toggle { on, look: toggle_look(t) });
    setting(t, ic, title, about, toggle)
        .bg_states(t.text.with_alpha(0.025), t.text.with_alpha(0.05))
        .on_click(msg)
        .role(Role::Toggle)
        .label(title)
}

/// Replaces the control of a setting that an administrator decided.
pub fn managed<M>(t: &Theme, tip: &str, control: Node<M>) -> Node<M> {
    row()
        .gap(10.0)
        .child(row().size(26.0, 26.0).main(Main::Center).child(icon(Icon::Lock, 14.0, t.text3)).tip(tip).label(tip))
        .child(control.disabled(true))
}

/// Settings inside one card, separated by lines.
pub fn group<M>(t: &Theme, title: &str, rows: Vec<Node<M>>) -> Node<M> {
    let mut c = card(t).clip();
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            c = c.child(divider(t));
        }
        c = c.child(r);
    }
    col()
        .gap(8.0)
        .child_if(!title.is_empty(), || text(title, 13.0, t.text2).weight(600).pad_xy(4.0, 0.0).role(Role::Heading))
        .child(c)
}

pub fn badge<M>(label: &str, color: Color, bg: Color) -> Node<M> {
    row().h(22.0).pad_xy(9.0, 0.0).radius(11.0).bg(bg).child(text(label, 11.5, color).weight(600).one_line())
}

/// Shortcut drawn as keyboard keys.
pub fn keys<M>(binding: &str, text_color: Color, key_bg: Color, line: Color) -> Node<M> {
    let parts: Vec<String> = binding.split('+').filter(|p| !p.is_empty()).map(key_label).collect();
    row().gap(4.0).label(binding).children(parts.into_iter().map(|p| {
        row()
            .h(23.0)
            .min_w(23.0)
            .pad_xy(7.0, 0.0)
            .main(Main::Center)
            .radius(6.0)
            .bg(key_bg)
            .border(1.0, line)
            .child(text(p, 11.5, text_color).weight(600).one_line())
    }))
}

/// Short name of a key, in the language of the interface.
pub fn key_label(k: &str) -> String {
    match k {
        "PrintScreen" => "Print Screen".into(),
        k => k.into(),
    }
}

/// Round color sample.
pub fn swatch<M: Message>(t: &Theme, c: Color, selected: bool, name: &str, msg: M) -> Node<M> {
    let ring = if selected { t.text } else { Color::TRANSPARENT };
    let line = t.line_strong;
    canvas(move |p, r, s| {
        let m = r.center();
        let d = 20.0 + 2.0 * s.hover;
        p.fill_ellipse(rect(m.x - d / 2.0, m.y - d / 2.0, d, d), c);
        p.stroke_ellipse(rect(m.x - d / 2.0, m.y - d / 2.0, d, d), 1.0, line);
        p.stroke_ellipse(rect(m.x - 14.0, m.y - 14.0, 28.0, 28.0), 2.0, ring);
    })
    .size(32.0, 32.0)
    .on_click(msg)
    .label(name)
    .role(Role::Radio)
    .selected(selected)
}

/// Dialog over the whole window. The scrim blocks everything behind it.
pub fn dialog<M: Message>(t: &Theme, title: &str, about: &str, buttons: Vec<Node<M>>) -> Node<M> {
    let panel = col()
        .w(420.0)
        .pad(24.0)
        .gap(10.0)
        .bg(t.raised)
        .border(1.0, t.line_strong)
        .radius(18.0)
        .shadow(t.shadow_big)
        .enter(14.0)
        .role(Role::Dialog)
        .label(title)
        .child(text(title, 18.0, t.text).weight(620).face(Face::Display))
        .child(body(t, about))
        .child(row().fill_w().gap(10.0).pad_ltrb(0.0, 12.0, 0.0, 0.0).main(Main::End).children(buttons))
        .place(0.5, 0.46);
    stack().fill().child(col().fill().bg(t.scrim).block()).child(panel)
}

/// Minimize, maximize and close, in this order.
pub fn window_buttons<M: Message>(th: &Theme, maximized: bool, msgs: [M; 3]) -> Node<M> {
    let b = |ic: Icon, tip: T, msg: M, close: bool| {
        let (hover, press, over) = if close {
            (Color::rgb(0xC42B1C), Color::rgb(0xB3261A), Color::WHITE)
        } else {
            (th.text.with_alpha(0.08), th.text.with_alpha(0.05), th.text)
        };
        row()
            .size(46.0, 34.0)
            .main(Main::Center)
            .bg_states(hover, press)
            .child(icon(ic, 14.0, th.text2).hover_color(over))
            .on_click(msg)
            .no_focus()
            .label(t(tip))
            .role(Role::Button)
    };
    let max = if maximized { (Icon::Copy, T::Restore) } else { (Icon::Square, T::Maximize) };
    let [minimize, maximize, close] = msgs;
    row()
        .child(b(Icon::Minus, T::Minimize, minimize, false))
        .child(b(max.0, max.1, maximize, false).key("window-maximize"))
        .child(b(Icon::X, T::Close, close, true))
}

/// Time to notice a message and read it, in milliseconds.
pub fn reading_time(s: &str) -> u32 {
    3000 + 45 * s.chars().count().min(120) as u32
}

/// Short message over the window.
pub fn toast<M>(th: &Theme, s: &str, ok: bool) -> Node<M> {
    let (ic, c) = if ok { (Icon::CircleCheck, th.success) } else { (Icon::CircleAlert, th.danger) };
    row()
        .key("notice")
        .pad_xy(16.0, 11.0)
        .gap(10.0)
        .max_w(520.0)
        .bg(th.raised)
        .border(1.0, th.line_strong)
        .radius(12.0)
        .shadow(th.shadow_big)
        .enter(14.0)
        .child(icon(ic, 17.0, c))
        .child(text(s, 13.5, th.text).weight(550).role(Role::Message))
}
