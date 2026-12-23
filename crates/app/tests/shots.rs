//! Renders the interface without opening windows. Set ATLAS_SHOTS to a folder to keep the pictures.

mod common;

use atlas_app::card::{self, Card, Content};
use atlas_app::countdown::{self, Countdown};
use atlas_app::editor::Editor;
use atlas_app::hub::{Hub, Page, Tab};
use atlas_app::markup::Tool;
use atlas_app::model::*;
use atlas_app::overlay::{self, Found, Overlay, Purpose};
use atlas_app::pin::Pin;
use atlas_app::render::{Cut, Document};
use atlas_core::settings::*;
use atlas_ui::headless::Stage;
use atlas_ui::*;
use common::*;

#[test]
fn hub_pages() {
    let g = software();
    for (theme, tag) in [(ThemeMode::Dark, "escuro"), (ThemeMode::Light, "claro")] {
        let shared = model(|m| m.user.theme_mode = theme);
        let mut s = Stage::new(&g, Hub::new(shared), size(1120.0, 740.0), 1.0);
        for page in [Page::Capture, Page::Recent, Page::Hotkeys, Page::Preferences, Page::Updates, Page::Organization, Page::About] {
            s.view.page = page;
            s.event(Event::Resized);
            keep(&format!("hub-{page:?}-{tag}"), &s.settle());
        }
        for tab in [Tab::Files, Tab::Markup, Tab::Look, Tab::System] {
            s.view.page = Page::Preferences;
            s.view.tab = tab;
            s.event(Event::Resized);
            keep(&format!("hub-pref-{tab:?}-{tag}"), &s.settle());
        }
    }
}

const K: f32 = 1.25;

fn stage(g: &std::rc::Rc<Gfx>, shared: &Shared, purpose: Purpose, mode: Mode) -> Stage<Overlay> {
    let d = desktop(g, false);
    let area = d.area();
    let mut s = Stage::new(g, Overlay::new(shared.clone(), d, purpose, mode), size(area.w / K, area.h / K), K);
    s.event(Event::Shown);
    s
}

/// Point of the picture, in DIP of the overlay.
fn at(x: f32, y: f32) -> Point {
    pt(x, y)
}

#[test]
fn overlay_choosing() {
    let g = software();
    let shared = model(|m| m.user.show_magnifier_loupe = true);
    let mut s = stage(&g, &shared, Purpose::Capture, Mode::Region);
    s.settle();
    s.hover(at(620.0, 420.0));
    keep("overlay-1-escolher", &s.settle());
    s.pointer(PointerKind::Down(Button::Left), at(262.0, 180.0), Mods::NONE);
    s.pointer(PointerKind::Move, at(500.0, 300.0), Mods::NONE);
    s.pointer(PointerKind::Move, at(926.0, 640.0), Mods::NONE);
    keep("overlay-2-arrastar", &s.settle());
    let mut s = stage(&g, &shared, Purpose::Capture, Mode::Window);
    s.settle();
    s.hover(at(1200.0, 420.0));
    keep("overlay-3-janela", &s.settle());
    let mut s = stage(&g, &shared, Purpose::Color, Mode::Region);
    s.settle();
    s.hover(at(1048.0, 224.0));
    keep("overlay-4-cor", &s.settle());
}

#[test]
fn overlay_drawing() {
    let g = software();
    let shared = model(|_| ());
    let mut s = stage(&g, &shared, Purpose::Capture, Mode::Region);
    s.settle();
    s.drag(at(262.0, 100.0), at(938.0, 560.0), Mods::NONE);
    assert!(s.view.locked);
    keep("overlay-5-selecionado", &s.settle());
    let draw = |s: &mut Stage<Overlay>, tool: Tool, a: Point, b: Point| {
        s.view.markup.borrow_mut().choose(tool);
        s.drag(a, b, Mods::NONE);
    };
    draw(&mut s, Tool::Arrow, at(700.0, 420.0), at(858.0, 338.0));
    draw(&mut s, Tool::Rect, at(262.0 + 8.0, 178.0), at(472.0, 286.0));
    draw(&mut s, Tool::Blur, at(488.0, 180.0), at(694.0, 284.0));
    draw(&mut s, Tool::Step, at(300.0, 320.0), at(300.0, 320.0));
    draw(&mut s, Tool::Step, at(560.0, 330.0), at(560.0, 330.0));
    s.view.markup.borrow_mut().choose(Tool::Text);
    s.click(at(600.0, 440.0));
    s.type_text("Recorde do ano!");
    keep("overlay-6-anotado", &s.settle());
    s.key(vk::ESCAPE, Mods::NONE);
    s.send(overlay::Msg::Found(Found { codes: true, text: Ok("https://jornada365.cloud/captura?id=42".into()) }));
    keep("overlay-7-codigo", &s.settle());
}

fn capture(g: &std::rc::Rc<Gfx>) -> Document {
    let d = desktop(g, false);
    overlay::cut_out(&d, rect(88.0, 80.0, 1100.0, 750.0), &Cut::Rect)
}

#[test]
fn studio() {
    let g = software();
    for (theme, tag) in [(ThemeMode::Dark, "escuro"), (ThemeMode::Light, "claro")] {
        let shared = model(|m| {
            m.user.theme_mode = theme;
            m.user.default_studio_backdrop = Backdrop::Aurora;
        });
        let mut s = Stage::new(&g, Editor::new(shared, 1, capture(&g), false), size(1240.0, 800.0), 1.0);
        s.settle();
        {
            use atlas_app::markup::{Item, Shape};
            let red = Color::rgb(0xEF4444);
            let item = |id, shape, color, width| Item { id, shape, color, width, filled: false };
            s.view.markup.borrow_mut().load(vec![
                item(1, Shape::Rect(rect(800.0, 146.0, 272.0, 126.0)), red, 4.0),
                item(2, Shape::Arrow(pt(690.0, 480.0), pt(940.0, 330.0)), red, 5.0),
                item(3, Shape::Redact(rect(524.0, 146.0, 266.0, 126.0)), Color::rgb(0x111318), 4.0),
                item(4, Shape::Step(pt(270.0, 170.0), 1), Color::rgb(0x3B82F6), 4.0),
            ]);
            s.view.markup.borrow_mut().selected = Some(2);
        }
        s.event(Event::Resized);
        keep(&format!("studio-1-{tag}"), &s.settle());
        s.key(vk::ESCAPE, Mods::NONE);
        s.key(b'C' as u16, Mods::NONE);
        s.settle();
        s.view.crop = Some(rect(210.0, 60.0, 880.0, 500.0));
        s.event(Event::Resized);
        keep(&format!("studio-2-cortar-{tag}"), &s.settle());
        s.key(vk::RETURN, Mods::NONE);
        s.event(Event::Close);
        keep(&format!("studio-3-sair-{tag}"), &s.settle());
    }
}

/// History with three captures.
fn with_shots(g: &std::rc::Rc<Gfx>, m: &mut Model) {
    let d = desktop(g, false);
    let areas = [rect(88.0, 80.0, 1100.0, 750.0), rect(1263.0, 188.0, 538.0, 588.0), rect(330.0, 370.0, 826.0, 430.0), rect(0.0, 0.0, 1920.0, 1080.0)];
    for (i, a) in areas.into_iter().enumerate() {
        let doc = overlay::cut_out(&d, a, &Cut::Rect);
        m.shots.push(Shot {
            id: i as u64 + 1,
            thumb: atlas_app::render::thumbnail(g, &doc.image, size(560.0, 320.0)).unwrap(),
            size: (a.w as u32, a.h as u32),
            at: atlas_core::time::local_now(),
            mode: [Mode::Window, Mode::Window, Mode::Region, Mode::FullScreen][i],
            path: (i == 2).then(|| "C:\\Users\\Marina\\Pictures\\Atlas\\Vendas por semana.png".into()),
            unit: 1.0,
            png: Default::default(),
        });
    }
}

#[test]
fn small_windows() {
    let g = software();
    let canvas = Color::rgb(0x31456B);
    for (theme, tag) in [(ThemeMode::Dark, "escuro"), (ThemeMode::Light, "claro")] {
        let shared = model(|m| {
            m.user.theme_mode = theme;
            with_shots(&g, m);
        });
        let cards = [
            ("captura", Content::Shot { id: 1, title: card::title_of(true, None), ok: true }),
            ("salva", Content::Shot { id: 3, title: card::title_of(true, Some(std::path::Path::new("x"))), ok: true }),
            ("texto", Content::note(true, "Texto copiado", "O cliente mandou o print do erro, alguém consegue ver? Vi sim. É o certificado vencido do proxy.")),
            ("erro", card::save_failed("a pasta \\\\servidor\\prints não está acessível")),
        ];
        for (name, c) in cards {
            let v = Card::new(shared.clone(), c);
            let s = v.window_size();
            let mut st = Stage::new(&g, v, s, 1.0);
            st.clear = canvas;
            keep(&format!("cartao-{name}-{tag}"), &st.settle());
        }
        let v = Countdown::new(shared.clone(), 5, Default::default()).with_elapsed(std::time::Duration::from_millis(1400));
        let mut st = Stage::new(&g, v, countdown::SIZE, 1.0);
        st.clear = canvas;
        st.frame(0.016);
        st.frame(0.3);
        st.frame(0.3);
        keep(&format!("contagem-{tag}"), &st.frame(0.3));
        let doc = overlay::cut_out(&desktop(&g, false), rect(330.0, 370.0, 826.0, 430.0), &Cut::Rect);
        let v = Pin::new(shared.clone(), doc.image, 1.25, size(1536.0, 820.0));
        let s = v.window_size();
        let mut st = Stage::new(&g, v, s, 1.25);
        st.clear = canvas;
        st.settle();
        st.hover(pt(200.0, 120.0));
        keep(&format!("fixada-{tag}"), &st.settle());
        let mut h = Stage::new(&g, Hub::new(shared), size(1120.0, 740.0), 1.0);
        h.view.page = Page::Recent;
        h.event(Event::Resized);
        keep(&format!("hub-Recent-cheio-{tag}"), &h.settle());
        h.view.page = Page::Capture;
        h.event(Event::Resized);
        keep(&format!("hub-Capture-cheio-{tag}"), &h.settle());
    }
}
