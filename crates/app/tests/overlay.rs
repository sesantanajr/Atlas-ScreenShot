//! Behaviour of the selection layer, over an invented desktop.

mod common;

use std::rc::Rc;

use atlas_app::markup::{Shape, Tool};
use atlas_app::model::*;
use atlas_app::overlay::{Found, Msg, Overlay, Purpose};
use atlas_app::render::{Cut, Finish, flatten_with};
use atlas_app::tools::Edit;
use atlas_core::settings::*;
use atlas_core::state::{Marks, State};
use atlas_ui::headless::Stage;
use atlas_ui::*;
use common::*;

struct Bench {
    s: Stage<Overlay>,
    shared: Shared,
}

fn bench(g: &Rc<Gfx>, purpose: Purpose, mode: Mode, f: impl FnOnce(&mut Model)) -> Bench {
    let shared = model(f);
    let mut s = layer(g, &shared, purpose, mode);
    s.settle();
    Bench { s, shared }
}

impl Bench {
    /// What the overlay handed over when it closed.
    fn taken(&self) -> Option<Taken> {
        let mut m = self.shared.edit();
        assert_eq!(m.asks.len(), 1, "one answer, always");
        match m.asks.pop() {
            Some(Ask::Captured(t)) => t.map(|t| *t),
            other => panic!("{other:?}"),
        }
    }
}

/// Pixels to DIP of the overlay.
fn px(x: f32, y: f32) -> Point {
    pt(x / K, y / K)
}

#[test]
fn a_click_takes_the_window_and_a_drag_takes_an_area() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.click(px(1400.0, 600.0));
    assert!(b.s.view.locked);
    let window = b.s.view.sel.unwrap();
    assert!(window.x > 1255.0 && window.w > 500.0, "{window:?}");
    b.s.key(vk::RETURN, Mods::NONE);
    let t = b.taken().unwrap();
    assert_eq!((t.act, t.doc.image.size().w, t.doc.image.size().h), (Act::Copy, window.w, window.h));

    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(100.0, 200.0), px(499.0, 449.0), Mods::NONE);
    assert_eq!(b.s.view.sel, Some(rect(100.0, 200.0, 400.0, 250.0)));
    assert!(b.shared.get().asks.is_empty(), "stays open to annotate");
    b.s.key(vk::RETURN, Mods::NONE);
    assert!(b.s.closed);
    assert_eq!(b.taken().unwrap().doc.image.size(), size(400.0, 250.0));
    assert_eq!(b.shared.get().state.last_region, Some([100, 200, 400, 250]));
}

#[test]
fn the_bar_of_modes_hides_what_follows_the_pointer() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.hover(px(1400.0, 600.0));
    assert!(b.s.view.target().is_some(), "the window under the pointer");
    let name = b.s.labels().remove(0);
    let button = b.s.find(&name).unwrap().rect.center();
    b.s.hover(button);
    assert!(b.s.view.target().is_none(), "over the buttons there is nothing to capture");
    b.s.hover(px(1400.0, 600.0));
    assert!(b.s.view.target().is_some());
}

#[test]
fn every_tool_shows_on_the_screen_what_goes_to_the_file() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.ui.set_reduced_motion(true);
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    let sel = b.s.view.sel.unwrap();
    let away = px(1500.0, 1000.0);
    b.s.hover(away);
    let bare = b.s.settle();
    for tool in Tool::ALL.into_iter().filter(|t| *t != Tool::Select) {
        use_tool(&mut b.s, tool, px(350.0, 140.0), px(710.0, 290.0), |v| v.markup.clone());
        b.s.hover(away);
        let screen = b.s.settle();
        keep(&format!("captura-{tool:?}"), &screen);
        let (doc, now) = (b.s.view.document().unwrap(), b.shared.get().now.clone());
        let file = flatten_with(&g, &doc, &now, &Finish::nothing()).unwrap();
        let area = rect(16.0, 16.0, sel.w - 32.0, sel.h - 32.0);
        same_picture(&screen, &file, (sel.x as u32, sel.y as u32), area, &format!("{tool:?}"));
        let changed = |x: u32, y: u32| screen.get(x, y) != bare.get(x, y);
        assert!((350..710).any(|x| (140..290).any(|y| changed(x, y))), "{tool:?} draws something");
        b.s.key(b'Z' as u16, Mods::CTRL);
        assert!(b.s.view.markup.borrow().items.is_empty());
    }
}

#[test]
fn a_monitor_with_another_scale_shows_what_goes_to_the_file() {
    across_monitors("segundo", 2100.0, 1.0);
}

#[test]
fn an_area_in_two_monitors_is_one_picture() {
    across_monitors("entre", 1660.0, K);
}

/// The first monitor is at 125% and the second one, at its right, at 100%. The scale changes in the middle of the way from
/// one to the other, and what is seen is still what goes to the file. `x` is where the area starts, in pixels.
fn across_monitors(name: &str, x: f32, unit: f32) {
    let g = software();
    let (shared, d) = (model(|_| ()), desktop(&g, true));
    let all = size(d.area().w / K, d.area().h / K);
    let mut s = Stage::new(&g, Overlay::new(shared.clone(), 7, d, Purpose::Capture, Mode::Region), all, K);
    s.opaque = true;
    s.event(Event::Shown);
    s.ui.set_reduced_motion(true);
    // The mouse says pixels, and each point is in the scale of that moment.
    let to = |s: &mut Stage<Overlay>, kind: PointerKind, x: f32, y: f32| {
        let k = s.scale();
        s.pointer(kind, pt(x / k, y / k), Mods::NONE);
        s.frame(0.016);
    };
    let pull = |s: &mut Stage<Overlay>, a: (f32, f32), b: (f32, f32)| {
        to(s, PointerKind::Move, a.0, a.1);
        to(s, PointerKind::Down(Button::Left), a.0, a.1);
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            to(s, PointerKind::Move, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        }
        to(s, PointerKind::Up(Button::Left), b.0, b.1);
        s.settle();
    };
    pull(&mut s, (x, 200.0), (x + 479.0, 439.0));
    assert_eq!(s.view.sel, Some(rect(x, 200.0, 480.0, 240.0)), "{name}");
    assert_eq!(s.scale(), unit, "{name}: the bar has the size of the monitor where most of the area is");
    to(&mut s, PointerKind::Move, 60.0, 1000.0);
    let bare = s.settle();
    for tool in [Tool::Pixelate, Tool::Blur, Tool::Spot, Tool::Arrow, Tool::Step, Tool::Redact] {
        s.key(tool.info().2 as u16, Mods::NONE);
        pull(&mut s, (x + 60.0, 250.0), if tool == Tool::Step { (x + 60.0, 250.0) } else { (x + 420.0, 390.0) });
        s.view.markup.borrow_mut().selected = None;
        to(&mut s, PointerKind::Move, 60.0, 1000.0);
        let screen = s.settle();
        keep(&format!("monitores-{name}-{tool:?}"), &screen);
        let (doc, now) = (s.view.document().unwrap(), shared.get().now.clone());
        let file = flatten_with(&g, &doc, &now, &Finish::nothing()).unwrap();
        assert_eq!((file.w, file.h), (480, 240));
        let what = format!("{name}-{tool:?}");
        same_picture(&screen, &file, (x as u32, 200), rect(16.0, 16.0, 448.0, 208.0), &what);
        let changed = |x: u32, y: u32| screen.get(x, y) != bare.get(x, y);
        let x = x as u32;
        assert!((x + 40..x + 420).any(|x| (230..390).any(|y| changed(x, y))), "{what} draws something");
        s.key(b'Z' as u16, Mods::CTRL);
        assert!(s.view.markup.borrow().items.is_empty());
    }
}

/// With something drawn, the mode that reads text takes another area and stays open. The bar goes to the monitor where
/// most of it is, even if it began in the other one.
#[test]
fn an_area_of_another_monitor_to_read_text_also_brings_the_bar() {
    let g = software();
    let mut s = Stage::new(
        &g,
        Overlay::new(model(|_| ()), 7, desktop(&g, true), Purpose::Capture, Mode::Region),
        size(2560.0, 864.0),
        K,
    );
    s.event(Event::Shown);
    s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    s.key(Tool::Rect.info().2 as u16, Mods::NONE);
    s.drag(px(350.0, 260.0), px(500.0, 360.0), Mods::NONE);
    s.key(vk::ESCAPE, Mods::NONE);
    s.key(b'R' as u16, Mods::CTRL);
    s.key(b'O' as u16, Mods::NONE);
    s.drag(px(1850.0, 300.0), px(2600.0, 600.0), Mods::NONE);
    assert!(s.view.locked);
    assert_eq!(s.scale(), 1.0);
}

/// What was drawn at 125% keeps its size when the area goes to a monitor at 100%, on the screen and in the file.
#[test]
fn an_area_taken_to_another_monitor_keeps_the_size_of_the_lines() {
    let g = software();
    for draw in [true, false] {
        let mut s = Stage::new(
            &g,
            Overlay::new(model(|_| ()), 7, desktop(&g, true), Purpose::Capture, Mode::Region),
            size(2560.0, 864.0),
            K,
        );
        s.event(Event::Shown);
        s.drag(px(1500.0, 300.0), px(1799.0, 599.0), Mods::NONE);
        let units = |s: &Stage<Overlay>| (s.view.markup.borrow().look.unit, s.view.document().unwrap().unit, s.scale());
        assert_eq!(units(&s), (K, K, K));
        if draw {
            s.key(Tool::Rect.info().2 as u16, Mods::NONE);
            s.drag(px(1530.0, 340.0), px(1650.0, 440.0), Mods::NONE);
        }
        s.drag(px(1600.0, 500.0), px(2300.0, 500.0), Mods { alt: true, ..Mods::NONE });
        assert_eq!(s.view.sel.unwrap().x, 2200.0);
        let kept = if draw { K } else { 1.0 };
        assert_eq!(units(&s), (kept, kept, 1.0), "drawn: {draw}");
        // With the keyboard too: at the end most of the area is in the other one. The window has the scale of this one now.
        s.drag(pt(2350.0, 500.0), pt(1960.0, 500.0), Mods { alt: true, ..Mods::NONE });
        for _ in 0..12 {
            s.key(vk::LEFT, Mods::CTRL);
        }
        assert_eq!((s.view.sel.unwrap().x, units(&s)), (1690.0, (K, K, K)), "drawn: {draw}");
    }
}

#[test]
fn the_region_of_an_effect_is_outlined_while_it_is_drawn() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.ui.set_reduced_motion(true);
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    let accent = b.s.view.theme().accent_text;
    let near = |p: [u8; 4]| {
        [accent.r, accent.g, accent.b].iter().zip(p).all(|(a, v)| ((a * 255.0) as i32 - v as i32).abs() < 40)
    };
    for tool in [Tool::Blur, Tool::Pixelate, Tool::Redact, Tool::Spot] {
        b.s.key(tool.info().2 as u16, Mods::NONE);
        b.s.pointer(PointerKind::Down(Button::Left), px(350.0, 140.0), Mods::NONE);
        b.s.pointer(PointerKind::Move, px(500.0, 200.0), Mods::NONE);
        b.s.pointer(PointerKind::Move, px(710.0, 290.0), Mods::NONE);
        let screen = b.s.settle();
        keep(&format!("captura-arrastando-{tool:?}"), &screen);
        assert!((134..=144).any(|y| near(screen.get(530, y).unwrap())), "{tool:?}: the top side");
        assert!((284..=294).any(|y| near(screen.get(530, y).unwrap())), "{tool:?}: the bottom side");
        b.s.pointer(PointerKind::Up(Button::Left), px(710.0, 290.0), Mods::NONE);
        b.s.key(b'Z' as u16, Mods::CTRL);
    }
}

#[test]
fn the_strength_of_an_effect_is_changed_where_it_is_used() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| m.user.blur_strength = 10);
    b.s.ui.set_reduced_motion(true);
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    b.s.key(Tool::Pixelate.info().2 as u16, Mods::NONE);
    assert!(b.s.find("Intensidade").is_some(), "before drawing: {:?}", b.s.labels());
    b.s.drag(px(350.0, 140.0), px(710.0, 290.0), Mods::NONE);
    assert!(b.s.find("Intensidade").is_some(), "for the region just drawn");
    let strength = |b: &Bench| b.s.view.markup.borrow().items[0].width;
    assert_eq!(strength(&b), 10.0);
    let thin = b.s.settle();
    for _ in 0..12 {
        b.s.wheel(px(530.0, 200.0), 1.0, Mods::NONE);
    }
    assert_eq!(strength(&b), 22.0);
    assert!(b.s.settle() != thin);
}

/// As on paper: the highlighter is yellow and the bar that hides is black, whatever the color of the arrows. A bigger text
/// does not make the lines thicker, and a text with a background does not fill the boxes.
#[test]
fn each_kind_of_mark_has_its_own_look() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.ui.set_reduced_motion(true);
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    // Draws with the tool and tells how it looks.
    let look = |b: &mut Bench, tool: Tool| {
        use_tool(&mut b.s, tool, px(350.0, 140.0), px(710.0, 290.0), |v| v.markup.clone());
        let i = b.s.view.markup.borrow().items.last().unwrap().clone();
        assert_eq!(i.shape.tool(), tool);
        b.s.key(b'Z' as u16, Mods::CTRL);
        (i.color.to_hex(), i.width, i.filled)
    };
    let change = |b: &mut Bench, tool: Tool, e: Edit| {
        b.s.send(Msg::Edit(Edit::Tool(tool)));
        b.s.send(Msg::Edit(e));
    };
    let (red, yellow, black) = ("#EF4444".to_owned(), "#FACC15".to_owned(), "#111318".to_owned());
    for tool in [Tool::Arrow, Tool::Rect, Tool::Pen, Tool::Text, Tool::Step, Tool::Ruler] {
        assert_eq!(look(&mut b, tool), (red.clone(), 3.0, false), "{tool:?}");
    }
    assert_eq!(look(&mut b, Tool::Marker), (yellow.clone(), 3.0, false));
    assert_eq!(look(&mut b, Tool::Redact).0, black);

    let (blue, green) = (Color::rgb(0x3B82F6), Color::rgb(0x22C55E));
    change(&mut b, Tool::Arrow, Edit::Color(blue));
    change(&mut b, Tool::Text, Edit::Width(9.0));
    change(&mut b, Tool::Text, Edit::Fill(true));
    assert_eq!(look(&mut b, Tool::Rect), (blue.to_hex(), 3.0, false), "one color for what is drawn with a pen");
    assert_eq!(look(&mut b, Tool::Text), (blue.to_hex(), 9.0, true));
    assert_eq!(look(&mut b, Tool::Marker).0, yellow);
    assert_eq!(look(&mut b, Tool::Redact).0, black);
    change(&mut b, Tool::Marker, Edit::Color(green));
    change(&mut b, Tool::Marker, Edit::Width(6.0));
    assert_eq!(look(&mut b, Tool::Marker), (green.to_hex(), 6.0, false));
    assert_eq!(look(&mut b, Tool::Arrow), (blue.to_hex(), 3.0, false));
}

/// Nobody chooses the same color again in every capture. What belongs to the preferences changes there too.
#[test]
fn the_next_capture_starts_with_the_last_look() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    let (blue, green) = (Color::rgb(0x3B82F6), Color::rgb(0x22C55E));
    let changes = [
        (Tool::Arrow, vec![Edit::Color(blue), Edit::Width(6.0)]),
        (Tool::Marker, vec![Edit::Color(green), Edit::Width(4.0)]),
        (Tool::Text, vec![Edit::Width(8.0), Edit::Fill(true)]),
        (Tool::Step, vec![Edit::Width(5.0), Edit::FirstStep(7)]),
        (Tool::Pixelate, vec![Edit::Width(20.0)]),
    ];
    for (tool, edits) in changes {
        b.s.send(Msg::Edit(Edit::Tool(tool)));
        edits.into_iter().for_each(|e| b.s.send(Msg::Edit(e)));
    }
    // Even when the capture is given up.
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(b.s.closed && b.taken().is_none());

    let next = layer(&g, &b.shared, Purpose::Capture, Mode::Region);
    let (last, now) = (b.s.view.markup.borrow().style, next.view.markup.borrow().style);
    assert_eq!(now, last);
    assert_eq!((now.color(Tool::Rect).to_hex(), now.size(Tool::Rect)), (blue.to_hex(), 6.0));
    assert_eq!(next.view.markup.borrow().tool, Tool::Pixelate);
    assert_eq!(next.view.markup.borrow().first_step, 1, "each capture counts from the beginning");
    let m = b.shared.get();
    assert_eq!((m.user.stroke_color.as_str(), m.user.stroke_thickness, m.user.blur_strength), ("#3B82F6", 6.0, 20));
    assert!(m.queue.contains(&Cmd::Apply), "it is saved");
}

/// The color of the company is the one of every capture, whatever somebody tried in one of them.
#[test]
fn a_look_that_the_company_decided_is_not_remembered() {
    let g = software();
    let policy = [("DefaultStrokeColor", atlas_core::reg::Value::Str("#22C55E".into()))];
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| {
        m.policies = atlas_core::policy::Policies::new(policy.into_iter().collect(), Default::default());
    });
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    b.s.send(Msg::Edit(Edit::Tool(Tool::Arrow)));
    b.s.send(Msg::Edit(Edit::Color(Color::rgb(0x3B82F6))));
    b.s.send(Msg::Edit(Edit::Width(6.0)));
    b.s.key(vk::RETURN, Mods::NONE);
    let next = layer(&g, &b.shared, Purpose::Capture, Mode::Region);
    let now = next.view.markup.borrow().style;
    assert_eq!((now.color(Tool::Arrow).to_hex(), now.size(Tool::Arrow)), ("#22C55E".to_owned(), 6.0));
    assert_eq!(b.shared.get().user.stroke_color, "#EF4444");
}

/// Sizes of the tools in the next capture: arrow, highlighter, text and number.
fn next_sizes(g: &Rc<Gfx>, shared: &Shared) -> [f32; 4] {
    let next = layer(g, shared, Purpose::Capture, Mode::Region);
    let style = next.view.markup.borrow().style;
    [Tool::Arrow, Tool::Marker, Tool::Text, Tool::Step].map(|t| style.size(t))
}

/// A capture where somebody changes these and then gives up.
fn try_out(g: &Rc<Gfx>, shared: &Shared, tool: Tool, edits: &[Edit]) {
    let mut s = layer(g, shared, Purpose::Capture, Mode::Region);
    s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    s.send(Msg::Edit(Edit::Tool(tool)));
    edits.iter().for_each(|e| s.send(Msg::Edit(*e)));
    s.key(vk::ESCAPE, Mods::NONE);
    assert!(s.closed);
}

/// The preference says how thick everything begins. A capture only changes the tool that is being used.
#[test]
fn a_thickness_chosen_in_the_preferences_is_for_every_tool() {
    let g = software();
    let shared = model(|_| ());
    try_out(&g, &shared, Tool::Text, &[Edit::Width(8.0)]);
    assert_eq!(next_sizes(&g, &shared), [3.0, 3.0, 8.0, 3.0]);
    shared.set("DefaultStrokeThickness", |s| s.stroke_thickness = 5.0);
    assert_eq!(next_sizes(&g, &shared), [5.0; 4]);
    try_out(&g, &shared, Tool::Arrow, &[Edit::Width(7.0)]);
    assert_eq!(next_sizes(&g, &shared), [7.0, 5.0, 5.0, 5.0], "a thicker arrow does not make the texts bigger");
}

/// While the file is out of reach, what is seen here is not how the tools of this person look.
#[test]
fn a_capture_only_leaves_what_changed_in_it() {
    let g = software();
    let file = State {
        sequence: 41,
        last_tool: "Pen".into(),
        marks: Marks {
            marker_color: "#22C55E".into(),
            bar_color: "#3B82F6".into(),
            marker_size: Some(6.0),
            text_size: Some(9.0),
            number_size: None,
            filled: true,
            text_filled: true,
        },
        ..Default::default()
    };
    let after = |tool: Tool, edits: &[Edit]| {
        let shared = model(|m| m.stand_in(false, true));
        try_out(&g, &shared, tool, edits);
        shared.edit().found_state(&file);
        shared.get().state.clone()
    };
    assert_eq!(after(Tool::Select, &[]), file, "somebody opened it and gave up");

    let mut expected = State { last_tool: "Marker".into(), ..file.clone() };
    expected.marks.marker_color = "#A855F7".into();
    assert_eq!(after(Tool::Marker, &[Edit::Color(Color::rgb(0xA855F7))]), expected);

    let mut expected = State { last_tool: "Arrow".into(), ..file.clone() };
    expected.marks.number_size = Some(3.0);
    expected.chosen.add(["StrokeThickness"]);
    assert_eq!(after(Tool::Arrow, &[Edit::Width(7.0)]), expected, "the others do not become thicker");
}

#[test]
fn a_thickness_that_the_company_decided_is_the_one_of_every_capture() {
    let g = software();
    let policy = [("DefaultStrokeThickness", atlas_core::reg::Value::Int(4))];
    let shared = model(|m| {
        m.policies = atlas_core::policy::Policies::new(policy.into_iter().collect(), Default::default());
    });
    for (tool, size) in [(Tool::Text, 8.0), (Tool::Arrow, 7.0), (Tool::Step, 2.0)] {
        try_out(&g, &shared, tool, &[Edit::Width(size)]);
        assert_eq!(next_sizes(&g, &shared), [4.0; 4], "after {tool:?}");
    }
}

/// Also what is not in the preferences, such as the color of the highlighter.
#[test]
fn after_restoring_everything_a_capture_starts_like_the_first_one() {
    let g = software();
    // The language is of the whole process, and the other tests are reading it.
    let policy = [("AppLanguage", atlas_core::reg::Value::Str("pt-BR".into()))];
    let shared = model(|m| {
        m.policies = atlas_core::policy::Policies::new(policy.into_iter().collect(), Default::default());
    });
    let start = || {
        let s = layer(&g, &shared, Purpose::Capture, Mode::Region);
        let m = s.view.markup.borrow();
        (m.tool, m.style)
    };
    let first = start();
    let green = Color::rgb(0x22C55E);
    try_out(&g, &shared, Tool::Marker, &[Edit::Color(green), Edit::Width(6.0)]);
    try_out(&g, &shared, Tool::Arrow, &[Edit::Color(green), Edit::Fill(true)]);
    assert_ne!(start(), first);
    shared.edit().user.previous_windows_snipping_setting = Some(-1);
    shared.reset();
    assert_eq!(start(), first);
    let kept = shared.get().user.previous_windows_snipping_setting;
    assert_eq!(kept, Some(-1), "what Windows had before Atlas is not a preference");
}

/// A button with a mosaic does not say that one has to drag. Whoever already did it does not need the hint.
#[test]
fn what_hides_or_highlights_says_how_until_it_is_used() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.ui.set_reduced_motion(true);
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    let hide = "Arraste sobre o que quer esconder";
    let highlight = "Arraste sobre o que quer destacar";
    for (tool, hint) in
        [(Tool::Pixelate, hide), (Tool::Blur, hide), (Tool::Redact, hide), (Tool::Spot, highlight), (Tool::Arrow, "")]
    {
        let shown = |b: &mut Bench| [hide, highlight].into_iter().filter(|t| b.s.find(t).is_some()).collect::<String>();
        b.s.key(tool.info().2 as u16, Mods::NONE);
        assert_eq!(shown(&mut b), hint, "{tool:?}");
        keep(&format!("captura-dica-{tool:?}"), &b.s.settle());
        assert_eq!(b.s.ui.misfits(), [""; 0], "{tool:?}");
        b.s.drag(px(350.0, 140.0), px(710.0, 290.0), Mods::NONE);
        assert_eq!(shown(&mut b), "", "{tool:?} was used");
        b.s.key(vk::ESCAPE, Mods::NONE);
        assert_eq!(shown(&mut b), "", "{tool:?} was used, and what it drew is not selected anymore");
        b.s.key(b'Z' as u16, Mods::CTRL);
    }
}

/// Whether two screens are different around a pixel.
fn differ(a: &Pixels, b: &Pixels, x: u32, y: u32) -> bool {
    (x - 12..x + 12).any(|x| (y - 12..y + 12).any(|y| a.get(x, y) != b.get(x, y)))
}

#[test]
fn the_next_number_is_seen_before_it_is_placed() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.ui.set_reduced_motion(true);
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    let away = px(1500.0, 1000.0);
    b.s.hover(away);
    b.s.key(Tool::Step.info().2 as u16, Mods::NONE);
    let bare = b.s.settle();
    b.s.hover(px(400.0, 200.0));
    let seen = b.s.settle();
    keep("captura-proximo-numero", &seen);
    assert!(differ(&seen, &bare, 400, 200));
    assert!(b.s.view.markup.borrow().items.is_empty() && !b.s.view.markup.borrow().can_undo(), "nothing drawn yet");
    let (doc, now) = (b.s.view.document().unwrap(), b.shared.get().now.clone());
    let file = flatten_with(&g, &doc, &now, &Finish::nothing()).unwrap();
    assert_eq!(file.get(100, 100), bare.get(400, 200), "nor in the file");

    b.s.hover(away);
    assert!(!differ(&b.s.settle(), &bare, 400, 200), "it does not stay behind");
    b.s.click(px(400.0, 200.0));
    let placed = b.s.settle();
    b.s.hover(px(404.0, 202.0));
    assert!(!differ(&b.s.settle(), &placed, 400, 200), "over a number the pointer moves it: there is no next one");
    b.s.key(Tool::Arrow.info().2 as u16, Mods::NONE);
    b.s.hover(px(600.0, 200.0));
    assert!(!differ(&b.s.settle(), &bare, 600, 200), "the other tools show nothing");
}

#[test]
fn a_new_number_appears_with_a_pulse_and_rests() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(300.0, 100.0), px(779.0, 339.0), Mods::NONE);
    b.s.key(Tool::Step.info().2 as u16, Mods::NONE);
    b.s.hover(px(400.0, 200.0));
    b.s.pointer(PointerKind::Down(Button::Left), px(400.0, 200.0), Mods::NONE);
    b.s.frame(0.016);
    let first = b.s.frame(0.033);
    b.s.pointer(PointerKind::Up(Button::Left), px(400.0, 200.0), Mods::NONE);
    let rest = b.s.settle();
    assert!(differ(&first, &rest, 400, 200));
    assert!(!b.s.ui.animating(), "it does not move for ever");
    // Who asked Windows for less movement sees the number at once.
    b.s.ui.set_reduced_motion(true);
    b.s.pointer(PointerKind::Down(Button::Left), px(500.0, 200.0), Mods::NONE);
    let first = b.s.frame(0.016);
    assert!(!b.s.ui.animating());
    assert!(!differ(&first, &b.s.frame(0.1), 500, 200));
}

#[test]
fn quick_flows_finish_on_release() {
    let g = software();
    for (flow, act) in
        [(Workflow::Copy, Act::Copy), (Workflow::SaveAndCopy, Act::SaveAndCopy), (Workflow::Editor, Act::Edit)]
    {
        let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| m.user.post_capture_workflow = flow);
        b.s.drag(px(100.0, 200.0), px(400.0, 400.0), Mods::NONE);
        assert!(b.s.closed);
        assert_eq!(b.taken().unwrap().act, act);
    }
    // Alt always stops to annotate, Ctrl always copies.
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| m.user.post_capture_workflow = Workflow::Copy);
    b.s.drag(px(100.0, 200.0), px(400.0, 400.0), Mods { alt: true, ..Mods::NONE });
    assert!(!b.s.closed && b.s.view.locked);
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(100.0, 200.0), px(400.0, 400.0), Mods::CTRL);
    assert_eq!(b.taken().unwrap().act, Act::Copy);
}

#[test]
fn escape_and_right_click_give_up() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(b.s.closed && b.taken().is_none());
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.pointer(PointerKind::Down(Button::Right), px(300.0, 300.0), Mods::NONE);
    assert!(b.s.closed && b.taken().is_none());
    // While dragging, Esc only cancels the drag.
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.pointer(PointerKind::Down(Button::Left), px(100.0, 300.0), Mods::NONE);
    b.s.pointer(PointerKind::Move, px(300.0, 500.0), Mods::NONE);
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(!b.s.closed && b.s.view.sel.is_none());
}

const WARNING: &str = "Mais uma vez para descartar as anotações";

/// A capture with something drawn on it and nothing selected.
fn drawn(g: &Rc<Gfx>) -> Bench {
    let mut b = bench(g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    b.s.key(Tool::Rect.info().2 as u16, Mods::NONE);
    b.s.drag(px(350.0, 260.0), px(500.0, 360.0), Mods::NONE);
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(b.s.view.markup.borrow().selected.is_none(), "the first one leaves the object, as always");
    b
}

/// One key does not throw away what somebody took minutes to draw. The editor asks too.
#[test]
fn what_was_drawn_is_not_lost_with_one_key() {
    let g = software();
    let drawn = || drawn(&g);
    let warning = WARNING;
    let mut b = drawn();
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(!b.s.closed && b.s.find(warning).is_some());
    keep("captura-aviso", &b.s.settle());
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(b.s.closed && b.taken().is_none());

    // Who changed their mind goes on, and is warned again the next time.
    let mut b = drawn();
    b.s.key(vk::ESCAPE, Mods::NONE);
    b.s.event(Event::Timer(1));
    assert!(b.s.find(warning).is_none());
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(!b.s.closed && b.s.find(warning).is_some());

    // The button that closes is beside the one that saves.
    let mut b = drawn();
    b.s.press("Cancelar  (Esc)");
    assert!(!b.s.closed && b.s.find(warning).is_some());
    b.s.press("Cancelar  (Esc)");
    assert!(b.s.closed && b.taken().is_none());
}

/// When Windows is locked or the monitors change, there is nobody to ask and no screen to draw on.
#[test]
fn what_was_drawn_goes_on_in_the_editor_when_windows_takes_the_screen() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    b.s.send(Msg::Interrupt);
    assert!(b.s.closed && b.taken().is_none(), "nothing was drawn");

    for (hide, again) in [(false, false), (true, false), (true, true)] {
        let mut b = drawn(&g);
        // What is still being typed counts too.
        b.s.key(Tool::Text.info().2 as u16, Mods::NONE);
        b.s.click(px(400.0, 450.0));
        b.s.type_text("Atlas");
        if hide {
            b.s.key(vk::RETURN, Mods::NONE);
            b.s.key(vk::ESCAPE, Mods::NONE);
            b.s.key(b'R' as u16, Mods::CTRL);
            assert!(!b.s.view.locked);
        }
        if again {
            // The next area is still being dragged.
            b.s.pointer(PointerKind::Move, px(1200.0, 700.0), Mods::NONE);
            b.s.pointer(PointerKind::Down(Button::Left), px(1200.0, 700.0), Mods::NONE);
            b.s.pointer(PointerKind::Move, px(1230.0, 720.0), Mods::NONE);
        }
        b.s.send(Msg::Interrupt);
        assert!(b.s.closed);
        let asks = std::mem::take(&mut b.shared.edit().asks);
        let [Ask::Interrupted(t)] = asks.as_slice() else { panic!("{asks:?}") };
        assert_eq!(t.doc.items.len(), 2, "hidden: {hide}");
        // Between two areas there is only the whole screen.
        let (corner, all) =
            if hide { (pt(0.0, 0.0), size(1920.0, 1080.0)) } else { (pt(300.0, 200.0), size(500.0, 400.0)) };
        assert_eq!(t.doc.image.size(), all);
        let Shape::Rect(r) = t.doc.items[0].shape else { panic!("{:?}", t.doc.items) };
        assert_eq!((r.x + corner.x, r.y + corner.y), (350.0, 260.0), "it is where it was drawn");
    }
}

#[test]
fn the_gesture_that_brings_the_warning_does_not_answer_it() {
    let g = software();
    let mut b = drawn(&g);
    for repeat in [false, true, true, true] {
        b.s.event(Event::Key { chord: Chord { vk: vk::ESCAPE, mods: Mods::NONE }, repeat });
    }
    assert!(!b.s.closed && b.s.find(WARNING).is_some(), "the key was held down");

    let mut b = drawn(&g);
    let x = b.s.find("Cancelar  (Esc)").unwrap().rect.center();
    b.s.click(x);
    b.s.pointer(PointerKind::Double, x, Mods::NONE);
    b.s.pointer(PointerKind::Up(Button::Left), x, Mods::NONE);
    assert!(!b.s.closed && b.s.find(WARNING).is_some(), "a double click");

    // Whoever goes on drawing is warned again the next time, even if it is right after.
    b.s.drag(px(550.0, 260.0), px(700.0, 360.0), Mods::NONE);
    assert!(b.s.find(WARNING).is_none());
    b.s.key(vk::ESCAPE, Mods::NONE);
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(!b.s.closed && b.s.find(WARNING).is_some());
    b.s.key(b'Z' as u16, Mods::CTRL);
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(!b.s.closed && b.s.find(WARNING).is_some());
}

/// With Ctrl+R the drawing waits, hidden, for the next area.
#[test]
fn what_is_hidden_is_not_lost_either() {
    let g = software();
    type Way = (&'static str, fn(&mut Bench));
    let anywhere: [Way; 5] = [
        ("Esc", |b| {
            b.s.key(vk::ESCAPE, Mods::NONE);
        }),
        ("the button", |b| b.s.press("Cancelar  (Esc)")),
        ("Alt+F4", |b| {
            b.s.event(Event::Close);
        }),
        ("the delayed capture", |b| b.s.send(Msg::Delay)),
        ("a link that was read", |b| b.s.send(Msg::Note("https://example.com".into()))),
    ];
    let hidden: [Way; 1] = [("the right button", |b| {
        b.s.pointer(PointerKind::Down(Button::Right), px(1000.0, 800.0), Mods::NONE);
        b.s.pointer(PointerKind::Up(Button::Right), px(1000.0, 800.0), Mods::NONE);
    })];
    for (hide, (name, leave)) in anywhere.iter().flat_map(|w| [(false, w), (true, w)]).chain([(true, &hidden[0])]) {
        let mut b = drawn(&g);
        if hide {
            b.s.key(b'R' as u16, Mods::CTRL);
            assert!(!b.s.view.locked);
        }
        leave(&mut b);
        assert!(!b.s.closed && b.s.find(WARNING).is_some(), "{name}, hidden: {hide}");
        leave(&mut b);
        assert!(b.s.closed && b.taken().is_none(), "{name}, hidden: {hide}: the second time is on purpose");
    }
}

/// Out of the area nobody would see them.
#[test]
fn numbers_and_texts_begin_inside_the_area() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    b.s.key(Tool::Step.info().2 as u16, Mods::NONE);
    for (x, y) in [(400.0, 300.0), (1000.0, 900.0), (600.0, 400.0)] {
        b.s.click(px(x, y));
    }
    let numbers = |b: &Bench| -> Vec<u32> {
        let m = b.s.view.markup.borrow();
        m.items.iter().filter_map(|i| if let Shape::Step(_, n) = i.shape { Some(n) } else { None }).collect()
    };
    assert_eq!(numbers(&b), [1, 2]);

    b.s.key(Tool::Text.info().2 as u16, Mods::NONE);
    b.s.click(px(350.0, 500.0));
    b.s.type_text("Atlas");
    b.s.key(vk::RETURN, Mods::NONE);
    b.s.click(px(1000.0, 900.0));
    assert!(!b.s.view.markup.borrow().is_editing_text(), "the letters are for the tools again");
    assert!(b.s.view.markup.borrow().selected.is_none(), "and the text was left");
    assert_eq!(b.s.view.markup.borrow().items.len(), 3);

    // The corners of a round capture and of one made by hand are not part of it.
    let mut round = bench(&g, Purpose::Capture, Mode::Circular, |_| ());
    round.s.drag(px(300.0, 200.0), px(599.0, 499.0), Mods::NONE);
    let mut by_hand = bench(&g, Purpose::Capture, Mode::Freeform, |_| ());
    by_hand.s.pointer(PointerKind::Down(Button::Left), px(300.0, 499.0), Mods::NONE);
    for (x, y) in [(450.0, 200.0), (599.0, 499.0)] {
        by_hand.s.pointer(PointerKind::Move, px(x, y), Mods::NONE);
    }
    by_hand.s.pointer(PointerKind::Up(Button::Left), px(599.0, 499.0), Mods::NONE);
    for (name, b) in [("round", &mut round), ("by hand", &mut by_hand)] {
        assert!(b.s.view.locked, "{name}");
        b.s.key(Tool::Step.info().2 as u16, Mods::NONE);
        for (x, y) in [(318.0, 218.0), (582.0, 218.0), (450.0, 400.0)] {
            b.s.click(px(x, y));
        }
        assert_eq!(numbers(b), [1], "{name}");
        let at = b.s.view.markup.borrow().items[0].shape.clone();
        assert!(matches!(at, Shape::Step(p, _) if p == pt(450.0, 400.0)), "{name}: {at:?}");
    }
}

/// Whoever goes round something twice by hand has all of it in the capture, and may write in the middle.
#[test]
fn an_outline_that_crosses_itself_has_no_hole_in_the_middle() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Freeform, |_| ());
    let corners = [(300.0, 200.0), (700.0, 200.0), (700.0, 600.0), (300.0, 600.0)];
    let twice = corners.iter().chain(&[(340.0, 240.0), (660.0, 240.0), (660.0, 560.0), (340.0, 560.0)]);
    b.s.pointer(PointerKind::Down(Button::Left), px(300.0, 200.0), Mods::NONE);
    for (x, y) in twice {
        b.s.pointer(PointerKind::Move, px(*x, *y), Mods::NONE);
    }
    b.s.pointer(PointerKind::Up(Button::Left), px(340.0, 560.0), Mods::NONE);
    assert!(b.s.view.locked);
    let doc = b.s.view.document().unwrap();
    let file = flatten_with(&g, &doc, &b.shared.get().now, &Finish::nothing()).unwrap();
    assert_eq!(file.get(200, 200).unwrap()[3], 255, "the middle is in the file");
    b.s.key(Tool::Step.info().2 as u16, Mods::NONE);
    b.s.click(px(500.0, 400.0));
    assert_eq!(b.s.view.markup.borrow().items.len(), 1, "and it can be marked");
}

#[test]
fn moving_the_selection_keeps_the_drawing_and_its_history() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    b.s.view.markup.borrow_mut().choose(Tool::Rect);
    b.s.drag(px(350.0, 260.0), px(500.0, 360.0), Mods::NONE);
    b.s.settle();
    let before = b.s.view.markup.borrow().items[0].shape.clone();
    assert_eq!(b.s.view.markup.borrow().items.len(), 1);
    // Alt moves the selection with any tool in hand.
    b.s.drag(px(600.0, 500.0), px(640.0, 520.0), Mods { alt: true, ..Mods::NONE });
    assert_eq!(b.s.view.sel, Some(rect(340.0, 220.0, 500.0, 400.0)));
    assert_eq!(b.s.view.markup.borrow().items[0].shape, before);
    assert!(b.s.view.markup.borrow().can_undo() && !b.s.view.markup.borrow().can_redo());
    b.s.key(b'Z' as u16, Mods::CTRL);
    assert!(b.s.view.markup.borrow().items.is_empty());
    b.s.key(b'Y' as u16, Mods::CTRL);
    // In the result, the drawing is relative to the capture.
    b.s.key(b'C' as u16, Mods::CTRL);
    let t = b.taken().unwrap();
    let (Shape::Rect(a), Shape::Rect(o)) = (&t.doc.items[0].shape, &before) else { panic!() };
    assert_eq!((a.x, a.y), (o.x - 340.0, o.y - 220.0));
}

#[test]
fn handles_and_arrows_adjust_the_selection() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    b.s.settle();
    b.s.drag(px(300.0, 200.0), px(250.0, 150.0), Mods::NONE);
    assert_eq!(b.s.view.sel, Some(rect(250.0, 150.0, 550.0, 450.0)));
    b.s.key(vk::RIGHT, Mods::NONE);
    b.s.key(vk::DOWN, Mods::CTRL);
    assert_eq!(b.s.view.sel, Some(rect(251.0, 160.0, 550.0, 450.0)));
    b.s.key(vk::RIGHT, Mods::SHIFT);
    assert_eq!(b.s.view.sel, Some(rect(251.0, 160.0, 551.0, 450.0)));
}

#[test]
fn starting_over_never_loses_a_drawing() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    b.s.settle();
    b.s.drag(px(1000.0, 400.0), px(1200.0, 500.0), Mods::NONE);
    assert_eq!(b.s.view.sel, Some(rect(1000.0, 400.0, 201.0, 101.0)), "a new area from outside");
    b.s.settle();
    b.s.view.markup.borrow_mut().choose(Tool::Rect);
    b.s.drag(px(1030.0, 420.0), px(1100.0, 460.0), Mods::NONE);
    assert_eq!(b.s.view.markup.borrow().items.len(), 1);
    b.s.settle();
    b.s.key(vk::ESCAPE, Mods::NONE); // leaves the object
    b.s.drag(px(200.0, 700.0), px(400.0, 900.0), Mods::NONE);
    assert_eq!(b.s.view.sel, Some(rect(1000.0, 400.0, 201.0, 101.0)));
}

#[test]
fn round_and_free_shapes() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Circular, |_| ());
    b.s.drag(px(300.0, 200.0), px(599.0, 399.0), Mods::SHIFT);
    assert_eq!(b.s.view.cut, Cut::Ellipse);
    let r = b.s.view.sel.unwrap();
    assert_eq!(r.w, r.h);
    let mut b = bench(&g, Purpose::Capture, Mode::Freeform, |_| ());
    b.s.pointer(PointerKind::Down(Button::Left), px(300.0, 300.0), Mods::NONE);
    for (x, y) in [(500.0, 280.0), (560.0, 500.0), (320.0, 520.0)] {
        b.s.pointer(PointerKind::Move, px(x, y), Mods::NONE);
    }
    b.s.pointer(PointerKind::Up(Button::Left), px(320.0, 520.0), Mods::NONE);
    assert!(matches!(&b.s.view.cut, Cut::Free(v) if v.len() == 4));
    b.s.key(vk::RETURN, Mods::NONE);
    let t = b.taken().unwrap();
    let Cut::Free(v) = &t.doc.cut else { panic!() };
    assert_eq!(v[0], pt(0.0, 20.0), "relative to the capture");
    assert!(b.shared.get().state.last_region == Some([0, 0, 10, 10]), "only rectangles are repeated");
}

#[test]
fn keyboard_modes_and_last_region() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| m.state.last_region = Some([10, 20, 300, 200]));
    b.s.key(b'4' as u16, Mods::NONE);
    assert_eq!(b.s.view.mode, Mode::Window);
    b.s.key(b'R' as u16, Mods::NONE);
    assert_eq!(b.s.view.sel, Some(rect(10.0, 20.0, 300.0, 200.0)));
    // An area of a monitor that is gone is ignored.
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| m.state.last_region = Some([-3000, 0, 300, 200]));
    b.s.key(b'R' as u16, Mods::NONE);
    assert!(b.s.view.sel.is_none());
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |_| ());
    b.s.key(b'6' as u16, Mods::NONE);
    assert_eq!(b.s.view.sel, Some(rect(0.0, 0.0, 1920.0, 1080.0)));
}

#[test]
fn reading_text_and_codes() {
    let g = software();
    let mut b = bench(&g, Purpose::Text, Mode::Region, |_| ());
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    assert_eq!(b.taken().unwrap().act, Act::Text);

    // It ends the capture. With a drawing that waits for its next area, it would be lost.
    let mut b = drawn(&g);
    b.s.key(b'R' as u16, Mods::CTRL);
    b.s.key(b'O' as u16, Mods::NONE);
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    assert!(!b.s.closed && b.s.view.locked);
    assert_eq!(b.s.view.markup.borrow().items.len(), 1);
    assert!(
        matches!(b.shared.edit().asks.drain(..).as_slice(), [Ask::Read { codes: false, window: 7, .. }]),
        "the text is read here"
    );

    let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| m.user.disable_qr_scanner = true);
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    b.s.key(b'Q' as u16, Mods::NONE);
    assert!(b.shared.get().asks.is_empty(), "blocked by policy");
    b.s.key(b'O' as u16, Mods::NONE);
    b.s.key(b'O' as u16, Mods::NONE);
    assert!(
        matches!(b.shared.edit().asks.drain(..).as_slice(), [Ask::Read { codes: false, window: 7, .. }]),
        "once at a time"
    );
    b.s.send(Msg::Found(Found::new(false, Err("Nenhum texto".into()))));
    b.s.settle();
    assert!(b.s.find("Nenhum texto").is_some());
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(!b.s.closed, "Esc closes the panel first");

    // Another program may be holding the clipboard, and the text can still be read here.
    let found = Found::new(false, Ok("Conta 0001-9".into()));
    b.s.send(Msg::Found(Found { copied: true, ..found.clone() }));
    b.s.settle();
    assert!(b.s.find("Texto copiado").is_some() && b.s.find("Conta 0001-9").is_some());
    b.s.send(Msg::Found(found));
    b.s.settle();
    assert!(b.s.find("Texto copiado").is_none() && b.s.find("Conta 0001-9").is_some());
    assert!(b.s.find("A área de transferência está em uso por outro programa. Tente de novo.").is_some());
    keep("overlay-texto-nao-copiado", &b.s.settle());
}

#[test]
fn policies_remove_the_buttons() {
    let g = software();
    let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| {
        m.user.disable_save_to_disk = true;
        m.user.disable_ocr = true;
        m.user.disable_pin_to_screen = true;
    });
    b.s.drag(px(300.0, 200.0), px(799.0, 599.0), Mods::NONE);
    b.s.settle();
    let all = b.s.labels().join("|");
    for gone in ["Salvar", "Fixar", "Copiar texto"] {
        assert!(!all.contains(gone), "{gone} in {all}");
    }
    b.s.key(b'S' as u16, Mods::CTRL);
    b.s.key(b'S' as u16, Mods { shift: true, ..Mods::CTRL });
    b.s.key(b'P' as u16, Mods::CTRL);
    assert!(!b.s.closed && b.shared.get().asks.is_empty());
}

/// L and G change the loupe and the guide lines of one capture, unless the company decided.
#[test]
fn a_key_does_not_change_what_the_company_decided() {
    let g = software();
    for decided in [false, true] {
        let mut b = bench(&g, Purpose::Capture, Mode::Region, |m| {
            if decided {
                let on = || atlas_core::reg::Value::Int(1);
                let policy = [("ShowMagnifierLoupe", on()), ("ShowCrosshairGuides", on())];
                m.policies = atlas_core::policy::Policies::new(policy.into_iter().collect(), Default::default());
            }
        });
        b.s.ui.set_reduced_motion(true);
        b.s.hover(px(600.0, 500.0));
        let mut before = b.s.settle();
        for key in *b"LG" {
            b.s.key(key as u16, Mods::NONE);
            let after = b.s.settle();
            assert_eq!(after == before, decided, "{}", key as char);
            before = after;
        }
    }
}

#[test]
fn full_screen_opens_ready_to_annotate() {
    let g = software();
    let b = bench(&g, Purpose::Capture, Mode::FullScreen, |_| ());
    assert!(b.s.view.locked);
    assert_eq!(b.s.view.sel, Some(rect(0.0, 0.0, 1920.0, 1080.0)));
}
