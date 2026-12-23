//! Renders the interface without opening windows. Set ATLAS_SHOTS to a folder to keep the pictures.

mod common;

use atlas_app::hub::{Hub, Page, Tab};
use atlas_app::markup::Tool;
use atlas_app::model::*;
use atlas_app::overlay::{self, Found, Overlay, Purpose};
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
