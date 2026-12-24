//! Renders the interface without opening windows. Set ATLAS_SHOTS to a folder to keep the pictures.

mod common;

use atlas_app::card::{self, Card, Content};
use atlas_app::countdown::{self, Countdown};
use atlas_app::editor::Editor;
use atlas_app::flyout::Flyout;
use atlas_app::hub::{Hub, Page, Tab};
use atlas_app::markup::Tool;
use atlas_app::model::*;
use atlas_app::overlay::{self, Found, Overlay, Purpose};
use atlas_app::pin::Pin;
use atlas_app::render::{Cut, Document};
use atlas_core::policy::Policies;
use atlas_core::reg::Value;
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
        for page in [
            Page::Capture,
            Page::Recent,
            Page::Hotkeys,
            Page::Preferences,
            Page::Updates,
            Page::Organization,
            Page::About,
        ] {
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

/// Point of the picture, in DIP of the overlay.
fn at(x: f32, y: f32) -> Point {
    pt(x, y)
}

/// The words of a message are in its title when there is only one sentence.
#[test]
fn a_long_message_stays_until_it_can_be_read() {
    let g = software();
    let life = |title: &str, body: &str, ok: bool| {
        let v = Card::new(model(|_| ()), Content::note(ok, title, body));
        let size = v.window_size();
        let mut s = Stage::new(&g, v, size, 1.0);
        s.event(Event::Shown);
        *s.timers.values().next().unwrap()
    };
    let long = "O reconhecimento de texto do Windows não está instalado para o seu idioma.";
    assert!(life(long, "", true) > life("Copiado", "", true) + 2000);
    assert_eq!(life(long, "", true), life("", long, true));
    assert!(life(long, "", false) > life(long, "", true), "a failure stays longer");
}

/// The main window has a single line for it. Whoever has to do something needs to know why.
#[test]
fn what_goes_wrong_is_explained_in_the_main_window_too() {
    use atlas_app::strings::{T, t};
    let line = |ok: bool, title: T, body: T| Content::note(ok, t(title), t(body)).line();
    assert_eq!(
        line(false, T::PinsBusy, T::PinsBusyText),
        "Feche antes as capturas fixadas na tela. Elas não voltam sozinhas e se perderiam. Copie o que quiser guardar."
    );
    assert_eq!(line(true, T::UpdateReady, T::UpdateCard), t(T::UpdateReady));
    assert_eq!(Content::note(false, t(T::CaptureFailed), "").line(), t(T::CaptureFailed));
    let mut s = Stage::new(&software(), Hub::new(model(|_| ())), size(1120.0, 740.0), 1.0);
    s.send(atlas_app::hub::Msg::Notice(line(false, T::PinsBusy, T::PinsBusyText), false));
    keep("hub-aviso-longo", &s.settle());
}

/// The line also goes to the log, which never has anything that was on the screen.
#[test]
fn what_was_read_on_the_screen_stays_in_the_card() {
    use atlas_app::strings::{T, t};
    let read = "Conta 0001-9";
    for (copied, codes, title) in
        [(true, false, T::TextCopied), (true, true, T::CodeCopied), (false, false, T::CopyFailed)]
    {
        let c = card::read(&Found { copied, ..Found::new(codes, Ok(read.into())) });
        assert_eq!(c.line(), t(title));
        let v = Card::new(model(|_| ()), c);
        let size = v.window_size();
        let mut s = Stage::new(&software(), v, size, 1.0);
        s.settle();
        assert!(s.find(read).is_some(), "the person still sees it");
    }
}

#[test]
fn overlay_choosing() {
    let g = software();
    let shared = model(|m| m.user.show_magnifier_loupe = true);
    let mut s = layer(&g, &shared, Purpose::Capture, Mode::Region);
    s.settle();
    s.hover(at(620.0, 420.0));
    keep("overlay-1-escolher", &s.settle());
    s.pointer(PointerKind::Down(Button::Left), at(262.0, 180.0), Mods::NONE);
    s.pointer(PointerKind::Move, at(500.0, 300.0), Mods::NONE);
    s.pointer(PointerKind::Move, at(926.0, 640.0), Mods::NONE);
    keep("overlay-2-arrastar", &s.settle());
    let mut s = layer(&g, &shared, Purpose::Capture, Mode::Window);
    s.settle();
    s.hover(at(1200.0, 420.0));
    keep("overlay-3-janela", &s.settle());
    let mut s = layer(&g, &shared, Purpose::Color, Mode::Region);
    s.settle();
    s.hover(at(1048.0, 224.0));
    keep("overlay-4-cor", &s.settle());
}

#[test]
fn overlay_drawing() {
    let g = software();
    let shared = model(|_| ());
    let mut s = layer(&g, &shared, Purpose::Capture, Mode::Region);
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
    s.send(overlay::Msg::Found(Found {
        copied: true,
        ..Found::new(true, Ok("https://jornada365.cloud/captura?id=42".into()))
    }));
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

/// Dragging a capture to a folder or to an e-mail makes a file of it.
#[test]
fn a_capture_that_cannot_be_saved_cannot_be_dragged_either() {
    let g = software();
    for (forbidden, dragged) in [(false, true), (true, false)] {
        let shared = model(|m| {
            with_shots(&g, m);
            m.user.disable_save_to_disk = forbidden;
        });
        let v = Card::new(shared.clone(), Content::Shot { id: 1, title: "Copiado".into(), ok: true });
        let size = v.window_size();
        let mut s = Stage::new(&g, v, size, 1.0);
        s.settle();
        s.drag(at(size.w / 2.0, 80.0), at(size.w / 2.0, 200.0), Mods::NONE);
        let m = shared.get();
        assert_eq!(m.queue.contains(&Cmd::Shot(1, ShotCmd::Drag)), dragged, "{:?}", m.queue);
    }
}

/// History with three captures.
fn policies(v: &[(&str, &str)]) -> Policies {
    let value = |x: &str| x.parse::<i64>().map(Value::Int).unwrap_or(Value::Str(x.into()));
    Policies::new(v.iter().map(|(n, x)| (*n, value(x))).collect(), Default::default())
}

/// The main window in less common situations.
#[test]
fn hub_states() {
    let g = software();
    let hub = |f: &dyn Fn(&mut Model), page: Page, w: f32| {
        let mut s = Stage::new(&g, Hub::new(model(|m| f(m))), size(w, 740.0), 1.0);
        s.view.page = page;
        s.event(Event::Resized);
        s
    };
    let updates = [
        ("checando", UpdateStatus::Checking),
        ("disponivel", UpdateStatus::Available("2.1.0".into())),
        ("baixando", UpdateStatus::Downloading("2.1.0".into(), 0.42)),
        ("naFila", UpdateStatus::Waiting("2.1.0".into())),
        ("instalando", UpdateStatus::Installing("2.1.0".into())),
        ("demorando", UpdateStatus::Delayed("2.1.0".into())),
        ("depoisDeReiniciar", UpdateStatus::AfterRestart("2.1.0".into())),
        (
            "falhou",
            UpdateStatus::InstallFailed(
                "2.1.0".into(),
                "A assinatura do pacote não confere. Nada foi instalado.".into(),
            ),
        ),
        ("semrede", UpdateStatus::CheckFailed("Sem conexão com a internet.".into())),
    ];
    for (i, (name, u)) in updates.into_iter().enumerate() {
        let theme = [ThemeMode::Dark, ThemeMode::Light][i % 2];
        let mut s = hub(&|m| (m.update, m.user.theme_mode) = (u.clone(), theme), Page::Updates, 1120.0);
        keep(&format!("hub-atualizacao-{name}"), &s.settle());
    }
    let managed = |m: &mut Model| {
        m.policies = policies(&[
            ("CompanyName", "Contoso Brasil"),
            ("CustomSupportLabel", "Central de TI"),
            ("CustomSupportUrl", "https://suporte.contoso.com"),
            ("JpegQuality", "80"),
            ("DefaultCaptureMode", "Window"),
            ("PreventUserExit", "1"),
            ("PlayCaptureSound", "0"),
            ("AutoUpdateMode", "NotifyOnly"),
            ("RegionHotkey", "Ctrl+Shift+S"),
        ]);
    };
    for page in [Page::Preferences, Page::Organization, Page::Hotkeys] {
        keep(&format!("hub-empresa-{page:?}"), &hub(&managed, page, 1120.0).settle());
    }
    let kiosk =
        |m: &mut Model| m.policies = policies(&[("PolicyEnforcementMode", "2"), ("CompanyName", "Contoso Brasil")]);
    keep("hub-quiosque", &hub(&kiosk, Page::Capture, 1120.0).settle());
    for (page, name) in [(Page::Capture, "Capturar"), (Page::Preferences, "Preferencias"), (Page::Hotkeys, "Atalhos")] {
        keep(&format!("hub-estreita-{name}"), &hub(&|_| (), page, 860.0).settle());
    }
    let mut s = hub(&|_| (), Page::Preferences, 1120.0);
    s.settle();
    s.press("Modo padrão");
    keep("hub-lista-aberta", &s.settle());
    let mut s = hub(&|m| m.user.theme_mode = ThemeMode::Light, Page::Preferences, 1120.0);
    s.view.tab = Tab::System;
    s.event(Event::Resized);
    s.settle();
    s.press("Restaurar");
    keep("hub-restaurar", &s.settle());
    let mut s = hub(&|_| (), Page::Capture, 1120.0);
    s.settle();
    s.send(atlas_app::hub::Msg::Notice("Relatório copiado".into(), true));
    keep("hub-aviso", &s.settle());
}

#[test]
fn tray_menu() {
    let g = software();
    for (theme, tag) in [(ThemeMode::Dark, "escuro"), (ThemeMode::Light, "claro")] {
        for (name, full) in [("simples", false), ("completo", true)] {
            let v = Flyout::new(model(|m| {
                m.user.theme_mode = theme;
                if full {
                    m.update = UpdateStatus::Available("2.1.0".into());
                    m.policies = policies(&[
                        ("CompanyName", "Contoso Brasil"),
                        ("CustomSupportLabel", "Central de TI"),
                        ("CustomSupportUrl", "https://suporte.contoso.com"),
                        ("PreventUserExit", "1"),
                    ]);
                }
            }));
            let s = v.window_size();
            let mut st = Stage::new(&g, v, s, 1.25);
            st.clear = Color::rgb(0x31456B);
            st.settle();
            st.hover(pt(70.0, 110.0));
            keep(&format!("bandeja-{name}-{tag}"), &st.settle());
        }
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
            (
                "texto",
                Content::note(
                    true,
                    "Texto copiado",
                    "O cliente mandou o print do erro, alguém consegue ver? Vi sim. É o certificado vencido do proxy.",
                ),
            ),
            ("erro", card::save_failed("a pasta \\\\servidor\\prints não está acessível")),
        ];
        for (name, c) in cards {
            let v = Card::new(shared.clone(), c);
            let s = v.window_size();
            let mut st = Stage::new(&g, v, s, 1.0);
            st.clear = canvas;
            keep(&format!("cartao-{name}-{tag}"), &st.settle());
        }
        let v =
            Countdown::new(shared.clone(), 5, Default::default()).with_elapsed(std::time::Duration::from_millis(1400));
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
