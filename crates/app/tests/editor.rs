//! Behaviour of the editor, over an invented capture.

mod common;

use std::rc::Rc;

use atlas_app::editor::{Editor, Msg};
use atlas_app::markup::{Shape, Tool};
use atlas_app::model::*;
use atlas_app::overlay;
use atlas_app::render::{Cut, Document};
use atlas_app::tools::Edit;
use atlas_ui::headless::Stage;
use atlas_ui::*;
use common::*;

struct Bench {
    s: Stage<Editor>,
    shared: Shared,
}

fn bench(g: &Rc<Gfx>, cut: Cut, f: impl FnOnce(&mut Model)) -> Bench {
    bench_with(g, model(f), cut)
}

fn bench_with(g: &Rc<Gfx>, shared: Shared, cut: Cut) -> Bench {
    let doc: Document = overlay::cut_out(&desktop(g, false), rect(330.0, 370.0, 826.0, 430.0), &cut);
    let mut s = Stage::new(g, Editor::new(shared.clone(), 7, doc, false), size(1240.0, 800.0), 1.0);
    s.settle();
    Bench { s, shared }
}

impl Bench {
    fn drag(&mut self, a: (f32, f32), b: (f32, f32)) {
        self.s.settle();
        let (a, b) = (self.s.view.on_screen(pt(a.0, a.1)), self.s.view.on_screen(pt(b.0, b.1)));
        self.s.drag(a, b, Mods::NONE);
    }

    fn picture(&self) -> (f32, f32) {
        let s = self.s.view.doc.image.size();
        (s.w, s.h)
    }

    fn boxes(&self) -> Vec<Rect> {
        let m = self.s.view.markup.borrow();
        m.items.iter().map(|i| if let Shape::Rect(r) = i.shape { r.round() } else { panic!("{i:?}") }).collect()
    }

    fn draw(&mut self, a: (f32, f32), b: (f32, f32)) {
        self.s.send(Msg::Edit(Edit::Tool(Tool::Rect)));
        self.drag(a, b);
        self.s.send(Msg::Edit(Edit::Tool(Tool::Select)));
        self.s.settle();
    }
}

#[test]
fn a_crop_moves_the_markup_and_can_be_undone() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    b.draw((200.0, 150.0), (400.0, 250.0));
    assert_eq!(b.boxes(), [rect(200.0, 150.0, 200.0, 100.0)]);

    b.s.key(b'C' as u16, Mods::NONE);
    assert!(b.s.view.crop.is_some());
    b.drag((100.0, 50.0), (600.0, 350.0));
    b.s.key(vk::RETURN, Mods::NONE);
    assert_eq!((b.picture(), b.boxes()), ((500.0, 300.0), vec![rect(100.0, 100.0, 200.0, 100.0)]));

    // What is drawn after the crop is undone before it.
    b.draw((10.0, 10.0), (60.0, 60.0));
    assert_eq!(b.boxes().len(), 2);
    b.s.key(b'Z' as u16, Mods::CTRL);
    assert_eq!((b.picture(), b.boxes().len()), ((500.0, 300.0), 1));
    b.s.key(b'Z' as u16, Mods::CTRL);
    assert_eq!((b.picture(), b.boxes()), ((826.0, 430.0), vec![rect(200.0, 150.0, 200.0, 100.0)]));
    b.s.key(b'Z' as u16, Mods::CTRL);
    assert!(b.boxes().is_empty());

    // Giving up a crop changes nothing.
    b.s.key(b'C' as u16, Mods::NONE);
    b.drag((100.0, 50.0), (600.0, 350.0));
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert_eq!((b.picture(), b.s.view.crop, b.s.closed), ((826.0, 430.0), None, false));
}

#[test]
fn a_crop_that_was_undone_can_be_redone() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    let (undo, redo) = ("Desfazer  (Ctrl+Z)", "Refazer  (Ctrl+Y)");
    b.draw((200.0, 150.0), (400.0, 250.0));
    // What was given up before the crop does not come back in its place.
    b.draw((500.0, 150.0), (600.0, 250.0));
    b.s.key(b'Z' as u16, Mods::CTRL);
    b.s.key(b'C' as u16, Mods::NONE);
    b.drag((100.0, 50.0), (600.0, 350.0));
    b.s.key(vk::RETURN, Mods::NONE);
    b.draw((10.0, 10.0), (60.0, 60.0));
    let walk = |b: &mut Bench, button: &str| {
        b.s.settle();
        b.s.press(button);
        (b.picture().0, b.boxes().len())
    };
    assert_eq!([0; 3].map(|_| walk(&mut b, undo)), [(500.0, 1), (826.0, 1), (826.0, 0)]);
    assert_eq!([0; 3].map(|_| walk(&mut b, redo)), [(826.0, 1), (500.0, 1), (500.0, 2)]);

    // With the keyboard too. And something new takes the place of what was undone.
    b.s.key(b'Z' as u16, Mods::CTRL);
    b.s.key(b'Z' as u16, Mods::CTRL);
    b.s.key(b'Y' as u16, Mods::CTRL);
    assert_eq!(b.picture(), (500.0, 300.0));
    b.s.key(b'Z' as u16, Mods::CTRL);
    // A click that draws nothing is not something new.
    b.s.send(Msg::Edit(Edit::Tool(Tool::Rect)));
    b.s.settle();
    let nowhere = b.s.view.on_screen(pt(700.0, 50.0));
    b.s.click(nowhere);
    b.s.key(b'Y' as u16, Mods::CTRL);
    assert_eq!(b.picture(), (500.0, 300.0));
    b.s.key(b'Z' as u16, Mods::CTRL);
    b.draw((10.0, 10.0), (60.0, 60.0));
    b.s.key(b'Y' as u16, Mods::CTRL);
    b.s.key(b'Z' as u16, Mods { shift: true, ..Mods::CTRL });
    assert_eq!((b.picture().0, b.boxes().len()), (826.0, 2));
}

/// The first text after a crop is only in the history when it ends.
#[test]
fn the_button_undoes_the_text_and_not_the_crop() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    b.s.key(b'C' as u16, Mods::NONE);
    b.drag((100.0, 50.0), (600.0, 350.0));
    b.s.key(vk::RETURN, Mods::NONE);
    b.s.send(Msg::Edit(Edit::Tool(Tool::Text)));
    b.s.settle();
    let at = b.s.view.on_screen(pt(100.0, 100.0));
    b.s.click(at);
    b.s.type_text("Atlas");
    let state = |b: &Bench| {
        let m = b.s.view.markup.borrow();
        (b.picture().0, m.items.len(), m.is_editing_text())
    };
    assert_eq!(state(&b), (500.0, 1, true));
    b.s.press("Desfazer  (Ctrl+Z)");
    assert_eq!(state(&b), (500.0, 0, false));
    b.s.press("Refazer  (Ctrl+Y)");
    assert_eq!(state(&b), (500.0, 1, false));
}

/// Beside it nobody would see them.
#[test]
fn numbers_and_texts_begin_on_the_picture() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    for tool in [Tool::Step, Tool::Text] {
        b.s.send(Msg::Edit(Edit::Tool(tool)));
        b.s.settle();
        let beside = b.s.view.on_screen(pt(-20.0, 200.0));
        b.s.click(beside);
        let m = b.s.view.markup.borrow();
        assert!(m.items.is_empty() && !m.is_editing_text(), "{tool:?}: {:?}", m.items);
    }
}

#[test]
fn asks_before_losing_changes() {
    let g = software();
    // Nothing changed: closes at once.
    let mut b = bench(&g, Cut::Rect, |_| ());
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(b.s.closed);

    let mut b = bench(&g, Cut::Rect, |_| ());
    b.draw((200.0, 150.0), (400.0, 250.0));
    for repeat in [false, true, true] {
        b.s.event(Event::Key { chord: Chord { vk: vk::ESCAPE, mods: Mods::NONE }, repeat });
        assert!(!b.s.closed && b.s.find("Copiar e fechar").is_some(), "the key was held down");
    }
    b.s.key(vk::ESCAPE, Mods::NONE);
    assert!(!b.s.closed && b.s.find("Copiar e fechar").is_none());
    b.s.event(Event::Close);
    b.s.event(Event::Close);
    assert!(!b.s.closed && b.s.find("Copiar e fechar").is_some());
    keep("studio-pergunta", &b.s.settle());
    b.s.press("Cancelar");
    assert!(!b.s.closed && b.s.find("Copiar e fechar").is_none());
    b.s.event(Event::Close);
    b.s.press("Copiar e fechar");
    assert!(b.s.closed);
    let m = b.shared.get();
    let [Ask::Edited { window: 7, act: Act::Copy, px, bare: None, path: None }] = &m.asks[..] else {
        panic!("{:?}", m.asks)
    };
    assert_eq!((px.w, px.h), (826, 430));
    drop(m);

    // What came from a capture that was interrupted is nowhere else, even if nobody touches it here.
    let doc = b.s.view.doc.clone();
    let late = Editor::new(model(|_| ()), 8, doc, false).unsaved();
    let mut s = Stage::new(&g, late, size(1240.0, 800.0), 1.0);
    s.settle();
    s.event(Event::Close);
    assert!(!s.closed && s.find("Copiar e fechar").is_some());

    // Once copied there is nothing to lose.
    let mut b = bench(&g, Cut::Rect, |_| ());
    b.draw((200.0, 150.0), (400.0, 250.0));
    assert!(b.s.view.is_dirty());
    b.s.key(b'C' as u16, Mods::CTRL);
    assert!(!b.s.view.is_dirty());
    b.s.event(Event::Close);
    assert!(b.s.closed);

    // One that was pinned is also among the recent captures. Whoever keeps none has it only on the screen.
    for (recent, asks) in [(24, false), (0, true)] {
        let mut b = bench(&g, Cut::Rect, |m| m.user.max_history_items = recent);
        b.draw((200.0, 150.0), (400.0, 250.0));
        b.s.press("Fixar na tela");
        assert!(matches!(&b.shared.get().asks[..], [Ask::Edited { act: Act::Pin, .. }]));
        assert_eq!(b.s.view.is_dirty(), asks, "{recent} recent captures");
    }
}

/// Asking for a copy is not having it. The recent captures are another place, and not everybody has them.
#[test]
fn what_could_not_be_copied_is_still_only_here() {
    let g = software();
    let drawn = |recent| {
        let mut b = bench(&g, Cut::Rect, |m| m.user.max_history_items = recent);
        b.draw((200.0, 150.0), (400.0, 250.0));
        b
    };
    let failed = || Msg::Told(Some("A área de transferência está em uso por outro programa.".into()), false);
    let done = || Msg::Told(Some("Captura copiada".into()), true);
    let asks = |b: &mut Bench| b.s.find("Copiar e fechar").is_some();
    for recent in [24, 0] {
        let mut b = drawn(recent);
        b.s.key(b'C' as u16, Mods::CTRL);
        b.s.send(failed());
        b.s.event(Event::Close);
        assert!(!b.s.closed && asks(&mut b), "{recent} recent captures");
    }

    // Without another place, the window waits for the answer.
    let mut b = drawn(0);
    b.s.event(Event::Close);
    b.s.press("Copiar e fechar");
    assert!(!b.s.closed && !asks(&mut b));
    b.s.send(failed());
    assert!(!b.s.closed && asks(&mut b));
    keep("studio-copia-falhou", &b.s.settle());
    b.s.press("Copiar e fechar");
    b.s.send(done());
    assert!(b.s.closed);

    // It may take long, and whoever insists does not have to wait.
    let mut b = drawn(0);
    b.s.key(b'C' as u16, Mods::CTRL);
    b.s.event(Event::Close);
    assert!(!b.s.closed && !asks(&mut b));
    for _ in 0..2 {
        b.s.event(Event::Close);
        assert!(!b.s.closed && asks(&mut b));
    }
    b.s.send(done());
    assert!(b.s.closed);

    // What was drawn after the copy is not in it.
    let mut b = drawn(0);
    b.s.key(b'C' as u16, Mods::CTRL);
    b.draw((420.0, 150.0), (600.0, 250.0));
    b.s.send(done());
    b.s.event(Event::Close);
    assert!(!b.s.closed && asks(&mut b));

    // Two at the same time: one of them failed.
    let mut b = drawn(0);
    b.s.key(b'C' as u16, Mods::CTRL);
    b.s.key(b'C' as u16, Mods::CTRL);
    b.s.send(done());
    b.s.event(Event::Close);
    assert!(!b.s.closed && !asks(&mut b));
    b.s.send(failed());
    assert!(!b.s.closed && asks(&mut b));
}

#[test]
fn what_is_exported_is_what_is_seen() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    let bare = b.s.view.finished().unwrap();
    b.s.press("Aurora");
    assert!(b.s.view.is_dirty(), "a frame is a change");
    let framed = b.s.view.finished().unwrap();
    assert!(framed.w > bare.w && framed.h > bare.h);
    // The capture is whole inside the frame, pixel by pixel.
    let (dx, dy) = ((framed.w - bare.w) / 2, (framed.h - bare.h) / 2);
    let at = |p: &Pixels, x: u32, y: u32| p.data[((y * p.w + x) * 4) as usize..][..4].to_vec();
    for (x, y) in [(100, 40), (413, 215), (700, 400)] {
        assert_eq!(at(&bare, x, y), at(&framed, x + dx, y + dy), "{x},{y}");
    }
    keep("studio-moldura", &b.s.settle());

    // A circular capture keeps its transparent corners.
    let b = bench(&g, Cut::Ellipse, |_| ());
    let round = b.s.view.finished().unwrap();
    assert_eq!((at(&round, 2, 2)[3], at(&round, 413, 215)[3]), (0, 255));
}

#[test]
fn every_tool_shows_on_the_screen_what_goes_to_the_file() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    b.s.ui.set_reduced_motion(true);
    let on = |x, y| b.s.view.on_screen(pt(x, y));
    let (from, a, z) = (on(0.0, 0.0), on(60.0, 40.0), on(420.0, 260.0));
    assert_eq!(z.x - a.x, 360.0, "shown in its real size");
    b.s.hover(pt(4.0, 4.0));
    let bare = b.s.settle();
    for tool in Tool::ALL.into_iter().filter(|t| *t != Tool::Select) {
        use_tool(&mut b.s, tool, a, z, |v| v.markup.clone());
        b.s.hover(pt(4.0, 4.0));
        let screen = b.s.settle();
        keep(&format!("studio-{tool:?}"), &screen);
        let file = b.s.view.finished().unwrap();
        let area = rect(4.0, 4.0, 480.0, 300.0);
        same_picture(&screen, &file, (from.x as u32, from.y as u32), area, &format!("{tool:?}"));
        let (x0, y0) = (a.x as u32, a.y as u32);
        let changed = |x: u32, y: u32| screen.get(x, y) != bare.get(x, y);
        assert!((x0..x0 + 360).any(|x| (y0..y0 + 220).any(|y| changed(x, y))), "{tool:?} draws something");
        b.s.key(b'Z' as u16, Mods::CTRL);
        assert!(b.s.view.markup.borrow().items.is_empty());
    }
}

#[test]
fn what_hides_says_how_until_it_is_used() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    let hint = "Arraste sobre o que quer esconder";
    b.s.key(Tool::Pixelate.info().2 as u16, Mods::NONE);
    assert!(b.s.find(hint).is_some());
    keep("studio-dica", &b.s.settle());
    b.drag((200.0, 150.0), (400.0, 250.0));
    assert!(b.s.find(hint).is_none());
}

#[test]
fn a_crop_keeps_the_style_in_hand() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    b.s.key(Tool::Pixelate.info().2 as u16, Mods::NONE);
    b.s.send(Msg::Edit(Edit::Width(25.0)));
    b.s.key(b'C' as u16, Mods::NONE);
    b.drag((100.0, 50.0), (600.0, 350.0));
    b.s.key(vk::RETURN, Mods::NONE);
    let in_hand = |b: &Bench| {
        let m = b.s.view.markup.borrow();
        (b.picture().0, m.tool, m.current_width())
    };
    assert_eq!(in_hand(&b), (500.0, Tool::Pixelate, 25.0));
    // Also when it is undone and redone: these are not part of the picture.
    b.s.send(Msg::Edit(Edit::Width(12.0)));
    b.s.key(b'Z' as u16, Mods::CTRL);
    assert_eq!(in_hand(&b), (826.0, Tool::Pixelate, 12.0));
    b.s.send(Msg::Edit(Edit::Width(9.0)));
    b.s.key(b'Y' as u16, Mods::CTRL);
    assert_eq!(in_hand(&b), (500.0, Tool::Pixelate, 9.0));
}

/// An editor may stay open for hours, and the preferences may change meanwhile in another window.
#[test]
fn only_the_look_that_changed_here_is_remembered() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    let (blue, green) = (Color::rgb(0x3B82F6), Color::rgb(0x22C55E));
    b.s.send(Msg::Edit(Edit::Tool(Tool::Marker)));
    b.s.send(Msg::Edit(Edit::Color(green)));
    b.shared.set("DefaultStrokeColor", move |s| s.stroke_color = blue.to_hex());
    b.s.key(b'C' as u16, Mods::CTRL);
    assert!(!b.s.closed, "what was copied is already remembered");
    let next = |b: &Bench| {
        let e = bench_with(&g, b.shared.clone(), Cut::Rect);
        let m = e.s.view.markup.borrow();
        (m.tool, m.style.color(Tool::Marker).to_hex(), m.style.color(Tool::Arrow).to_hex(), m.style.size(Tool::Text))
    };
    assert_eq!(next(&b), (Tool::Marker, green.to_hex(), blue.to_hex(), 3.0));

    b.s.send(Msg::Edit(Edit::Tool(Tool::Text)));
    b.s.send(Msg::Edit(Edit::Width(9.0)));
    b.s.event(Event::Close);
    assert!(b.s.closed);
    assert_eq!(next(&b), (Tool::Text, green.to_hex(), blue.to_hex(), 9.0));
}

#[test]
fn zoom_keeps_the_point_under_the_pointer() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |_| ());
    let before = b.s.view.on_screen(pt(600.0, 300.0));
    for _ in 0..6 {
        b.s.wheel(before, 1.0, Mods::CTRL);
    }
    let after = b.s.view.on_screen(pt(600.0, 300.0));
    let zoomed = b.s.view.on_screen(pt(700.0, 300.0)).x - after.x;
    assert!(zoomed > 150.0, "{zoomed}");
    assert!((after.x - before.x).abs() < 1.0 && (after.y - before.y).abs() < 1.0, "{before:?} {after:?}");
    b.s.key(b'0' as u16, Mods::CTRL);
    assert_eq!(b.s.view.on_screen(pt(600.0, 300.0)), before);
}

/// The company decides whether captures have the watermark, and here too nobody changes it.
#[test]
fn a_watermark_that_the_company_decided_stays_as_it_is() {
    let g = software();
    for required in [true, false] {
        let policy = [("EnforceWatermark", atlas_core::reg::Value::Int(required as i64))];
        let mut b = bench(&g, Cut::Rect, |m| {
            m.policies = atlas_core::policy::Policies::new(policy.into_iter().collect(), Default::default());
        });
        // Not even what is drawn over it hides it.
        b.s.send(Msg::Edit(Edit::Tool(Tool::Redact)));
        b.drag((500.0, 370.0), (825.0, 429.0));
        for _ in 0..2 {
            assert_eq!(b.s.view.bare().is_some_and(|bare| bare != b.s.view.finished().unwrap()), required);
            b.s.send(Msg::Signed);
            b.s.settle();
            assert!(b.s.ui.accessible().iter().any(|a| a.label == "Marca d'água" && a.disabled));
        }
    }
}

/// A second one, with another time, would go over the first. And whoever takes a part of the picture may leave it out.
#[test]
fn the_next_edition_starts_without_the_watermark() {
    let g = software();
    let picture = |on: bool| {
        let mut b = bench(&g, Cut::Rect, |m| m.user.enable_watermark = on);
        b.s.press("Aurora");
        b.draw((200.0, 150.0), (400.0, 250.0));
        (b.s.view.finished().unwrap(), b.s.view.bare())
    };
    let ((plain, none), (signed, bare)) = (picture(false), picture(true));
    assert!(none.is_none(), "it is the same one");
    assert!(signed != plain && bare.unwrap() == plain);
}

#[test]
fn policies_remove_what_is_not_allowed() {
    let g = software();
    let mut b = bench(&g, Cut::Rect, |m| {
        m.user.disable_save_to_disk = true;
        m.user.disable_ocr = true;
        m.user.disable_qr_scanner = true;
        m.user.disable_pin_to_screen = true;
    });
    for gone in ["Salvar", "Copiar texto (OCR)", "Ler QR Code", "Fixar na tela"] {
        assert!(b.s.find(gone).is_none(), "{gone}");
    }
    b.s.key(b'S' as u16, Mods { ctrl: true, shift: true, ..Mods::NONE });
    b.s.key(b'P' as u16, Mods::CTRL);
    b.s.key(b'O' as u16, Mods::NONE);
    b.s.key(b'Q' as u16, Mods::NONE);
    assert!(b.shared.get().asks.is_empty(), "{:?}", b.shared.get().asks);
}
