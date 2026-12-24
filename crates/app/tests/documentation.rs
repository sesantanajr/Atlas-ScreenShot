//! Draws the pictures of the documentation, so that they always show the real interface:
//!
//! ```text
//! cargo test --test documentation -- --ignored
//! ```

mod common;

use std::path::{Path, PathBuf};
use std::rc::Rc;

use atlas_app::brand;
use atlas_app::editor::Editor;
use atlas_app::hub::{Hub, Page};
use atlas_app::markup::Tool;
use atlas_app::model::*;
use atlas_app::overlay::{self, Overlay, Purpose};
use atlas_app::render::Cut;
use atlas_app::strings;
use atlas_core::policy::Policies;
use atlas_core::reg::Value;
use atlas_core::settings::*;
use atlas_ui::headless::Stage;
use atlas_ui::*;
use common::*;

/// Scale of the invented desktop.
const K: f32 = 1.25;

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

fn write(path: &Path, px: &Pixels) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, gfx::encode_png(px).unwrap()).unwrap();
}

#[test]
#[ignore = "writes in docs/"]
fn pictures() {
    let g = software();
    for language in [Language::Pt, Language::Es, Language::En] {
        strings::set_language(language);
        let folder = docs().join("screenshots").join(language.as_str());
        let save = |name: &str, px: &Pixels| write(&folder.join(format!("{name}.png")), px);

        let hub = |page: Page, theme: ThemeMode, f: &dyn Fn(&mut Model)| {
            let shared = model(|m| {
                (m.user.language, m.user.theme_mode) = (language, theme);
                m.update = UpdateStatus::UpToDate;
                m.user.last_update_check_utc = atlas_core::time::utc_now().iso();
                with_shots(&g, m);
                f(m);
            });
            let mut s = Stage::new(&g, Hub::new(shared), size(1120.0, 740.0), 1.0);
            s.view.page = page;
            s.event(Event::Resized);
            s.settle()
        };
        let free = |_: &mut Model| ();
        let home = hub(Page::Capture, ThemeMode::Dark, &free);
        save("home-dark", &home);
        save("home-light", &hub(Page::Capture, ThemeMode::Light, &free));
        save("shortcuts", &hub(Page::Hotkeys, ThemeMode::Dark, &free));
        save("preferences", &hub(Page::Preferences, ThemeMode::Light, &free));
        save("updates", &hub(Page::Updates, ThemeMode::Dark, &free));
        save("organization", &hub(Page::Organization, ThemeMode::Dark, &|m| company(m, language)));
        save("shortcuts-managed", &hub(Page::Hotkeys, ThemeMode::Light, &|m| company(m, language)));

        let drawn = annotated(&g, language);
        save("capture", &drawn);
        save("editor", &editor(&g, language));
        write(&docs().join(format!("assets/cover-{}.png", language.as_str())), &cover(&g, home, drawn, language));
    }
    let mark = Canvas::new(&g).unwrap().render(256, 256, 1.0, Color::rgba(0, 0.0), |p| {
        brand::paint(p, rect(0.0, 0.0, 256.0, 256.0));
    });
    write(&docs().join("assets/app-256.png"), &mark.unwrap());
}

/// The language and Print Screen are up to the company, and the theme is only where each person starts.
fn company(m: &mut Model, language: Language) {
    let text = |s: &str| Value::Str(s.into());
    let required = [
        ("AppLanguage", text(language.as_str())),
        ("CompanyName", text("Contoso")),
        ("CustomSupportLabel", text("Contoso IT")),
        ("CustomSupportUrl", text("https://support.contoso.com")),
        ("ForcePrintScreenKey", Value::Int(1)),
        ("ProtectionProfile", Value::Int(2)),
    ];
    let default = [("AppThemeMode", text("Dark"))];
    let nobody = Default::default;
    m.policies =
        Policies::with_suggestions(required.into_iter().collect(), nobody(), default.into_iter().collect(), nobody());
}

/// A capture being annotated.
fn annotated(g: &Rc<Gfx>, language: Language) -> Pixels {
    let desk = desktop(g, false);
    let area = desk.area();
    let shared = model(|m| m.user.language = language);
    let view = Overlay::new(shared, 7, desk, Purpose::Capture, Mode::Region);
    let mut s = Stage::new(g, view, size(area.w / K, area.h / K), K);
    s.event(Event::Shown);
    s.settle();
    s.drag(pt(252.0, 106.0), pt(940.0, 650.0), Mods::NONE);
    s.settle();
    let mut draw = |tool: Tool, a: Point, b: Point| {
        s.view.markup.borrow_mut().choose(tool);
        s.drag(a, b, Mods::NONE);
    };
    draw(Tool::Rect, pt(259.0, 179.0), pt(482.0, 285.0));
    draw(Tool::Step, pt(482.0, 180.0), pt(482.0, 180.0));
    draw(Tool::Redact, pt(503.0, 217.0), pt(596.0, 252.0));
    draw(Tool::Arrow, pt(778.0, 346.0), pt(848.0, 366.0));
    draw(Tool::Step, pt(604.0, 344.0), pt(604.0, 344.0));
    s.view.markup.borrow_mut().choose(Tool::Text);
    s.click(pt(626.0, 344.0));
    s.type_text(match language {
        Language::Es => "¡Récord del año!",
        Language::En => "Best week ever!",
        _ => "Recorde do ano!",
    });
    s.key(vk::ESCAPE, Mods::NONE);
    s.key(vk::ESCAPE, Mods::NONE);
    s.hover(pt(1180.0, 700.0));
    s.settle()
}

fn editor(g: &Rc<Gfx>, language: Language) -> Pixels {
    let shared = model(|m| {
        m.user.language = language;
        m.user.default_studio_backdrop = Backdrop::Aurora;
        m.user.beauty_frame_by_default = true;
    });
    let doc = overlay::cut_out(&desktop(g, false), rect(88.0, 80.0, 1100.0, 750.0), &Cut::Rect);
    let mut s = Stage::new(g, Editor::new(shared, 1, doc, false), size(1240.0, 800.0), 1.0);
    s.settle();
    {
        use atlas_app::markup::{Item, Shape};
        let (red, blue) = (Color::rgb(0xEF4444), Color::rgb(0x3B82F6));
        let item = |id, shape, color, width| Item { id, shape, color, width, filled: false };
        s.view.markup.borrow_mut().load(vec![
            item(1, Shape::Pixelate(rect(536.0, 191.0, 126.0, 42.0)), red, 14.0),
            item(2, Shape::Rect(rect(240.0, 146.0, 272.0, 126.0)), red, 5.0),
            item(3, Shape::Arrow(pt(800.0, 356.0), pt(966.0, 384.0)), red, 6.0),
            item(4, Shape::Step(pt(512.0, 146.0), 1), blue, 5.0),
            item(5, Shape::Step(pt(776.0, 352.0), 2), blue, 5.0),
        ]);
    }
    s.event(Event::Resized);
    s.settle()
}

/// Top of the README: the brand on one side and the program on the other.
fn cover(g: &Rc<Gfx>, home: Pixels, drawn: Pixels, language: Language) -> Pixels {
    let (title, text, chips) = match language {
        Language::Es => (
            "Capture, marque y comparta.",
            "Captura de pantalla rápida y privada para Windows, con anotaciones, texto (OCR) y códigos QR.",
            ["2 MB", "Windows 10 y 11", "Código abierto"],
        ),
        Language::En => (
            "Capture, mark up, share.",
            "Fast and private screen capture for Windows, with markup, text (OCR) and QR codes.",
            ["2 MB", "Windows 10 and 11", "Open source"],
        ),
        _ => (
            "Capture, marque e compartilhe.",
            "Captura de tela rápida e privada para Windows, com anotações, texto (OCR) e QR Code.",
            ["2 MB", "Windows 10 e 11", "Código aberto"],
        ),
    };
    let (home, drawn) = (Image::new(home), Image::new(drawn));
    let all = rect(0.0, 0.0, 1000.0, 420.0);
    let mut canvas = Canvas::new(g).unwrap();
    canvas
        .render(2000, 840, 2.0, Color::rgba(0, 0.0), |p| {
            p.clip_round(all, 18.0, |p| {
                p.fill_rect(all, Fill::diagonal(Color::rgb(0x0C0F1A), Color::rgb(0x191238)));
                for (x, y, r, tone, a) in [
                    (640.0, 60.0, 420.0, 0x4F6BF6, 0.42),
                    (960.0, 400.0, 380.0, 0x8B3FD9, 0.45),
                    (120.0, 430.0, 300.0, 0x1D9BD1, 0.16),
                ] {
                    let glow = Color::rgba(tone, a);
                    let stops = vec![(0.0, glow), (1.0, glow.with_alpha(0.0))];
                    p.fill_ellipse(rect(x - r, y - r, 2.0 * r, 2.0 * r), Fill::Radial(pt(x, y), r, stops));
                }
                let shade = Shadow { blur: 46.0, dy: 18.0, color: Color::rgba(0x000000, 0.55) };
                let back = rect(452.0, 44.0, 620.0, 409.6);
                p.shadow(back, 10.0, shade);
                p.image_cover(&home, back, 10.0);
                p.stroke_round(back, 10.0, 1.0, Color::rgba(0xFFFFFF, 0.14));
                let front = rect(640.0, 204.0, 440.0, 247.5);
                p.shadow(front, 9.0, shade);
                p.image_cover(&drawn, front, 9.0);
                p.stroke_round(front, 9.0, 1.0, Color::rgba(0xFFFFFF, 0.2));

                brand::paint(p, rect(48.0, 52.0, 46.0, 46.0));
                let name = TextStyle { face: Face::Display, ..TextStyle::new(20.0, 600) };
                p.text("Atlas ScreenShot", &name, rect(108.0, 61.0, 300.0, 30.0), Color::WHITE);
                let big = TextStyle { face: Face::Display, ..TextStyle::new(38.0, 700) };
                let b = p.block(title, &big, 372.0);
                p.text_block(&b, pt(48.0, 128.0), Color::WHITE);
                let small = p.block(text, &TextStyle::new(15.5, 400), 350.0);
                p.text_block(&small, pt(48.0, 128.0 + b.size.h + 14.0), Color::rgba(0xFFFFFF, 0.74));
                let mut x = 48.0;
                for s in chips {
                    let t = p.block(s, &TextStyle::new(12.5, 600), 200.0);
                    let chip = rect(x, 346.0, t.size.w + 24.0, 28.0);
                    p.fill_round(chip, 14.0, Color::rgba(0xFFFFFF, 0.1));
                    p.stroke_round(chip, 14.0, 1.0, Color::rgba(0xFFFFFF, 0.2));
                    p.text_block(&t, pt(x + 12.0, 346.0 + (28.0 - t.size.h) / 2.0), Color::WHITE);
                    x = chip.right() + 8.0;
                }
            });
        })
        .unwrap()
}
