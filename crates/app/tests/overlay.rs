//! Behaviour of the selection layer, over an invented desktop.

mod common;

use std::rc::Rc;

use atlas_app::markup::{Shape, Tool};
use atlas_app::model::*;
use atlas_app::overlay::{Found, Msg, Overlay, Purpose};
use atlas_app::render::{Cut, Finish, flatten_with};
use atlas_core::settings::*;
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
    b.s.send(Msg::Found(Found { codes: false, text: Err("Nenhum texto".into()) }));
    b.s.settle();
    assert!(b.s.find("Nenhum texto").is_some());
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(!b.s.closed, "Esc closes the panel first");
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

#[test]
fn full_screen_opens_ready_to_annotate() {
    let g = software();
    let b = bench(&g, Purpose::Capture, Mode::FullScreen, |_| ());
    assert!(b.s.view.locked);
    assert_eq!(b.s.view.sel, Some(rect(0.0, 0.0, 1920.0, 1080.0)));
}
