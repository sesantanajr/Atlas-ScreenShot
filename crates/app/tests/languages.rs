//! Every text fits its place, in the three languages and in the smallest window. The language belongs to the whole process,
//! so these tests have a process of their own, one at a time.

mod common;

use atlas_app::card::{self, Card, Content};
use atlas_app::countdown::{self, Countdown};
use atlas_app::editor::{self, Editor};
use atlas_app::flyout::Flyout;
use atlas_app::hub::{self, Hub, Page, Tab};
use atlas_app::markup::Tool;
use atlas_app::model::*;
use atlas_app::overlay::{self, Overlay, Purpose};
use atlas_app::pin::Pin;
use atlas_app::render::Cut;
use atlas_app::tools::Edit;
use atlas_core::settings::*;
use atlas_ui::headless::Stage;
use atlas_ui::*;
use common::*;

static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn portuguese_fits() {
    nothing_is_cut(Language::Pt, "pt");
}

#[test]
fn spanish_fits() {
    nothing_is_cut(Language::Es, "es");
}

#[test]
fn english_fits() {
    nothing_is_cut(Language::En, "en");
}

fn nothing_is_cut(l: Language, tag: &str) {
    let _only = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let g = software();
    let mut wrong = Vec::new();
    let mut check = |l: Language, place: String, texts: Vec<String>| {
        wrong.extend(texts.into_iter().map(|t| format!("{l:?} {place}: {t}")))
    };
    let new = |f: &dyn Fn(&mut Model)| {
        model(|m| {
            m.user.language = l;
            f(m);
        })
    };
    for w in [hub::MIN_SIZE.w, 1120.0] {
        let mut s = Stage::new(&g, Hub::new(new(&|_| ())), size(w, 740.0), 1.0);
        for page in [Page::Capture, Page::Recent, Page::Hotkeys, Page::Updates, Page::Organization, Page::About] {
            s.view.page = page;
            s.event(Event::Resized);
            keep(&format!("idioma-{tag}-{w}-{page:?}"), &s.settle());
            check(l, format!("{page:?} {w}"), s.ui.misfits());
        }
        s.view.page = Page::Preferences;
        for tab in [Tab::Capture, Tab::Files, Tab::Markup, Tab::Look, Tab::System] {
            s.view.tab = tab;
            s.event(Event::Resized);
            keep(&format!("idioma-{tag}-{w}-pref-{tab:?}"), &s.settle());
            check(l, format!("{tab:?} {w}"), s.ui.misfits());
        }
        let mut s = Stage::new(&g, Hub::new(new(&|m| m.stand_in(true, false))), size(w, 740.0), 1.0);
        for page in [Page::Hotkeys, Page::Preferences, Page::Updates] {
            s.view.page = page;
            s.event(Event::Resized);
            keep(&format!("idioma-{tag}-{w}-fora-{page:?}"), &s.settle());
            check(l, format!("{page:?} without the settings {w}"), s.ui.misfits());
        }
        for u in [
            UpdateStatus::Checking,
            UpdateStatus::UpToDate,
            UpdateStatus::Available("2.10.0".into()),
            UpdateStatus::Downloading("2.10.0".into(), 0.42),
            UpdateStatus::Waiting("2.10.0".into()),
            UpdateStatus::Installing("2.10.0".into()),
            UpdateStatus::Delayed("2.10.0".into()),
            UpdateStatus::AfterRestart("2.10.0".into()),
            UpdateStatus::InstallFailed("2.10.0".into(), "HTTP 404".into()),
        ] {
            let name = format!("{u:?}");
            let mut s = Stage::new(&g, Hub::new(new(&|m| m.update = u.clone())), size(w, 740.0), 1.0);
            s.view.page = Page::Updates;
            s.event(Event::Resized);
            s.settle();
            check(l, format!("{name} {w}"), s.ui.misfits());
        }
    }
    let v = Flyout::new(new(&|m| m.update = UpdateStatus::Available("2.10.0".into())));
    let z = v.window_size();
    let mut s = Stage::new(&g, v, z, 1.0);
    keep(&format!("idioma-{tag}-bandeja"), &s.settle());
    check(l, "tray".into(), s.ui.misfits());

    let mut s = Stage::new(&g, Countdown::new(new(&|_| ()), 5, Default::default()), countdown::SIZE, 1.0);
    s.frame(0.016);
    s.frame(0.3);
    keep(&format!("idioma-{tag}-contagem"), &s.frame(0.3));
    check(l, "countdown".into(), s.ui.misfits());

    let shared = new(&|m| with_shots(&g, m));
    for (name, c) in [
        ("shot", Content::Shot { id: 1, title: card::title_of(true, None), ok: true }),
        ("saved", Content::Shot { id: 3, title: card::title_of(true, Some(std::path::Path::new("x"))), ok: true }),
    ] {
        let v = Card::new(shared.clone(), c);
        let z = v.window_size();
        let mut s = Stage::new(&g, v, z, 1.0);
        keep(&format!("idioma-{tag}-cartao-{name}"), &s.settle());
        check(l, format!("card {name}"), s.ui.misfits());
    }

    let d = desktop(&g, false);
    let mut s = Stage::new(
        &g,
        Overlay::new(shared.clone(), 7, d.clone(), Purpose::Capture, Mode::Region),
        size(1536.0, 864.0),
        1.25,
    );
    s.settle();
    check(l, "overlay hint".into(), s.ui.misfits());
    s.drag(pt(200.0, 150.0), pt(900.0, 520.0), Mods::default());
    keep(&format!("idioma-{tag}-sobreposicao"), &s.settle());
    check(l, "overlay".into(), s.ui.misfits());
    for tool in Tool::ALL {
        s.send(overlay::Msg::Edit(Edit::Tool(tool)));
        keep(&format!("idioma-{tag}-sobreposicao-{tool:?}"), &s.settle());
        check(l, format!("overlay {tool:?}"), s.ui.misfits());
    }

    let doc = overlay::cut_out(&d, rect(330.0, 370.0, 826.0, 430.0), &Cut::Rect);
    let mut s = Stage::new(&g, Editor::new(shared.clone(), 1, doc.clone(), false), size(1100.0, 720.0), 1.0);
    keep(&format!("idioma-{tag}-editor"), &s.settle());
    check(l, "editor".into(), s.ui.misfits());
    for tool in Tool::ALL {
        s.send(editor::Msg::Edit(Edit::Tool(tool)));
        s.settle();
        check(l, format!("editor {tool:?}"), s.ui.misfits());
    }

    let v = Pin::new(shared.clone(), doc.image, 1.25, size(1536.0, 820.0));
    let z = v.window_size();
    let mut s = Stage::new(&g, v, z, 1.25);
    s.settle();
    s.hover(pt(200.0, 120.0));
    s.settle();
    check(l, "pin".into(), s.ui.misfits());
    assert!(wrong.is_empty(), "{} texts do not fit:\n{}", wrong.len(), wrong.join("\n"));
}
