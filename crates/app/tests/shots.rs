//! Renders the interface without opening windows. Set ATLAS_SHOTS to a folder to keep the pictures.

use std::rc::Rc;

use atlas_app::hub::{Hub, Page, Tab};
use atlas_app::model::*;
use atlas_core::settings::*;
use atlas_ui::headless::Stage;
use atlas_ui::*;

fn keep(name: &str, px: &Pixels) {
    if let Ok(dir) = std::env::var("ATLAS_SHOTS") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/{name}.png"), gfx::encode_png(px).unwrap()).unwrap();
    }
}

fn model(f: impl FnOnce(&mut Model)) -> Shared {
    let mut m = Model::default();
    m.user.language = Language::Pt;
    m.user.theme_mode = ThemeMode::Dark;
    m.state.last_region = Some([0, 0, 10, 10]);
    f(&mut m);
    Shared::new(m)
}

fn software() -> Rc<Gfx> {
    atlas_ui::gfx::init_com();
    Gfx::new(Driver::Software).unwrap()
}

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
