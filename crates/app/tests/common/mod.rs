//! Helpers of the picture tests, and an invented desktop: no test ever looks at the real screen.
#![allow(dead_code)]

use std::cell::RefCell;
use std::rc::Rc;

use atlas_app::markup::{Markup, Tool};
use atlas_app::model::*;
use atlas_app::overlay::{self, Overlay, Purpose};
use atlas_app::render::Cut;
use atlas_app::screen::{Desktop, Monitor, Target};
use atlas_core::settings::*;
use atlas_ui::headless::Stage;
use atlas_ui::*;

/// Keeps a picture when ATLAS_SHOTS names a folder.
pub fn keep(name: &str, px: &Pixels) {
    if let Ok(dir) = std::env::var("ATLAS_SHOTS") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/{name}.png"), gfx::encode_png(px).unwrap()).unwrap();
    }
}

pub fn model(f: impl FnOnce(&mut Model)) -> Shared {
    let mut m = Model::default();
    m.user.language = Language::Pt;
    m.user.theme_mode = ThemeMode::Dark;
    m.state.last_region = Some([0, 0, 10, 10]);
    f(&mut m);
    Shared::new(m)
}

/// Pixels per DIP of the invented desktop.
pub const K: f32 = 1.25;

/// Selection layer over the invented desktop. Its window covers the screen and is opaque.
pub fn layer(g: &Rc<Gfx>, shared: &Shared, purpose: Purpose, mode: Mode) -> Stage<Overlay> {
    let d = desktop(g, false);
    let area = d.area();
    let mut s = Stage::new(g, Overlay::new(shared.clone(), 7, d, purpose, mode), size(area.w / K, area.h / K), K);
    s.opaque = true;
    s.event(Event::Shown);
    s
}

/// Finishes the drawing of a tool: the letter that selects it, the mouse from `a` to `b` and, for a text, the words.
/// Nothing stays selected.
pub fn use_tool<V: View>(s: &mut Stage<V>, tool: Tool, a: Point, b: Point, markup: impl Fn(&V) -> Rc<RefCell<Markup>>) {
    s.key(tool.info().2 as u16, Mods::NONE);
    assert_eq!(markup(&s.view).borrow().tool, tool);
    s.drag(a, if matches!(tool, Tool::Text | Tool::Step) { a } else { b }, Mods::NONE);
    if tool == Tool::Text {
        s.type_text("Atlas");
    }
    let m = markup(&s.view);
    m.borrow_mut().finish_text();
    m.borrow_mut().selected = None;
}

/// Compares what was on the screen with what goes to the file. `at` is where the corner of the file is on the screen and
/// `area` the part of the file to look at. The smoothing of a line changes a little with its place on the screen, so what
/// counts is the mean.
pub fn same_picture(screen: &Pixels, file: &Pixels, at: (u32, u32), area: Rect, what: &str) {
    let mut sum = 0u64;
    for y in area.y as u32..area.bottom() as u32 {
        for x in area.x as u32..area.right() as u32 {
            let (a, b) = (screen.get(x + at.0, y + at.1).unwrap(), file.get(x, y).unwrap());
            let d = (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap();
            sum += if d > 3 { d as u64 } else { 0 };
        }
    }
    let mean = sum as f64 / (area.w * area.h) as f64;
    if mean > 0.1 {
        keep(&format!("diferente-{what}-tela"), screen);
        keep(&format!("diferente-{what}-arquivo"), file);
        panic!("{what}: the screen is not like the file ({mean:.2} levels apart on average)");
    }
}

pub fn software() -> Rc<Gfx> {
    gfx::init_com();
    Gfx::new(Driver::Software).unwrap()
}

fn c(v: u32) -> Color {
    Color::rgb(v)
}

/// The invented desktop speaks the language of the interface.
fn l<'a>(pt: &'a str, es: &'a str, en: &'a str) -> &'a str {
    match atlas_app::strings::language() {
        Language::Es => es,
        Language::En => en,
        _ => pt,
    }
}

fn say(p: &mut Painter<'_>, s: &str, size: f32, weight: u16, x: f32, y: f32, color: u32) {
    p.text(s, &TextStyle { max_lines: 1, ..TextStyle::new(size, weight) }, rect(x, y, 600.0, size * 1.6), c(color));
}

fn window(p: &mut Painter<'_>, r: Rect, title: &str, bar: u32, ink: u32, body: u32) {
    p.shadow(r, 10.0, Shadow { blur: 40.0, dy: 16.0, color: Color::rgba(0x000000, 0.45) });
    p.fill_round(r, 10.0, c(body));
    p.clip_round(r, 10.0, |p| p.fill_rect(rect(r.x, r.y, r.w, 38.0), c(bar)));
    say(p, title, 12.5, 500, r.x + 16.0, r.y + 10.0, ink);
    for (i, ic) in [Icon::Minus, Icon::Square, Icon::X].into_iter().enumerate() {
        p.icon(ic, rect(r.right() - 116.0 + i as f32 * 40.0, r.y + 12.0, 14.0, 14.0), c(ink), 1.4);
    }
    p.stroke_round(r, 10.0, 1.0, Color::rgba(0x000000, 0.25));
}

fn sales(p: &mut Painter<'_>, r: Rect) {
    let title = l("Painel de vendas — Contoso", "Panel de ventas — Contoso", "Sales dashboard — Contoso");
    window(p, r, title, 0xE9EDF5, 0x3A4256, 0xF7F9FC);
    let side = rect(r.x, r.y + 38.0, 170.0, r.h - 38.0);
    p.clip_round(r, 10.0, |p| p.fill_rect(side, c(0x18213A)));
    let menu = [
        l("Visão geral", "Resumen", "Overview"),
        l("Pedidos", "Pedidos", "Orders"),
        l("Clientes", "Clientes", "Customers"),
        l("Produtos", "Productos", "Products"),
        l("Relatórios", "Informes", "Reports"),
    ];
    for (i, s) in menu.iter().enumerate() {
        let y = side.y + 22.0 + i as f32 * 38.0;
        if i == 0 {
            p.fill_round(rect(side.x + 10.0, y - 7.0, 150.0, 32.0), 8.0, c(0x2B3860));
        }
        say(p, s, 13.0, if i == 0 { 600 } else { 400 }, side.x + 24.0, y, if i == 0 { 0xFFFFFF } else { 0xA9B4D0 });
    }
    let x = side.right() + 26.0;
    let head = l("Resultados de dezembro", "Resultados de diciembre", "December results");
    say(p, head, 21.0, 650, x, r.y + 58.0, 0x1B2233);
    let line = l("Atualizado há 5 minutos", "Actualizado hace 5 minutos", "Updated 5 minutes ago");
    say(p, line, 12.5, 400, x, r.y + 90.0, 0x7A849A);
    let w = (r.right() - x - 26.0 - 32.0) / 3.0;
    let cards = [
        (
            l("Receita", "Ingresos", "Revenue"),
            l("R$ 482.350", "482.350 €", "$482,350"),
            l("+12,4%", "+12,4 %", "+12.4%"),
        ),
        (l("Pedidos", "Pedidos", "Orders"), l("1.284", "1.284", "1,284"), l("+8,1%", "+8,1 %", "+8.1%")),
        (
            l("Ticket médio", "Ticket medio", "Average order"),
            l("R$ 375,66", "375,66 €", "$375.66"),
            l("+3,9%", "+3,9 %", "+3.9%"),
        ),
    ];
    for (i, (name, value, up)) in cards.iter().enumerate() {
        let q = rect(x + i as f32 * (w + 16.0), r.y + 122.0, w, 92.0);
        p.fill_round(q, 10.0, c(0xFFFFFF));
        p.stroke_round(q, 10.0, 1.0, c(0xE3E8F1));
        say(p, name, 12.0, 450, q.x + 16.0, q.y + 14.0, 0x7A849A);
        say(p, value, 20.0, 650, q.x + 16.0, q.y + 34.0, 0x1B2233);
        say(p, up, 12.0, 600, q.x + 16.0, q.y + 64.0, 0x16A34A);
    }
    let chart = rect(x, r.y + 232.0, r.right() - x - 26.0, r.bottom() - r.y - 232.0 - 24.0);
    p.fill_round(chart, 10.0, c(0xFFFFFF));
    p.stroke_round(chart, 10.0, 1.0, c(0xE3E8F1));
    say(
        p,
        l("Vendas por semana", "Ventas por semana", "Sales per week"),
        14.0,
        600,
        chart.x + 18.0,
        chart.y + 16.0,
        0x1B2233,
    );
    let base = chart.bottom() - 34.0;
    let n = 12;
    let step = (chart.w - 40.0) / n as f32;
    for i in 0..n {
        let k = [0.42, 0.55, 0.47, 0.62, 0.58, 0.7, 0.66, 0.79, 0.74, 0.86, 0.81, 0.96][i];
        let h = (chart.h - 90.0) * k;
        let bar = rect(chart.x + 22.0 + i as f32 * step, base - h, step * 0.56, h);
        p.fill_round(bar, 5.0, Fill::vertical(c(0x6D8BFF), c(0x4F6BF6)));
        say(p, &format!("S{}", i + 1), 11.0, 400, bar.x + 4.0, base + 8.0, 0x7A849A);
    }
}

fn chat(p: &mut Painter<'_>, r: Rect) {
    window(p, r, l("Equipe de Suporte", "Equipo de Soporte", "Support team"), 0x20232E, 0xD9DDEA, 0x171A23);
    let lines = [
        (
            "Marina",
            l(
                "O cliente mandou o print do erro, alguém consegue ver?",
                "El cliente envió la captura del error, ¿alguien puede verla?",
                "The customer sent a screenshot of the error, can anybody look?",
            ),
            0xE879A6,
        ),
        (
            "Rafael",
            l(
                "Vi sim. É o certificado vencido do proxy.",
                "Sí. Es el certificado vencido del proxy.",
                "Yes. It is the expired certificate of the proxy.",
            ),
            0x5EB1F7,
        ),
        (
            "Marina",
            l(
                "Perfeito! Vou anotar na tela e responder.",
                "¡Perfecto! Lo marco en la captura y respondo.",
                "Great! I will mark it up and answer.",
            ),
            0xE879A6,
        ),
        (
            "Rafael",
            l(
                "Manda o recorte com o código também :)",
                "Manda también el recorte con el código :)",
                "Send the one with the code too :)",
            ),
            0x5EB1F7,
        ),
    ];
    for (i, (who, what, tone)) in lines.iter().enumerate() {
        let y = r.y + 58.0 + i as f32 * 82.0;
        p.fill_ellipse(rect(r.x + 18.0, y, 34.0, 34.0), c(*tone));
        say(p, &who[..1], 15.0, 650, r.x + 29.0, y + 5.0, 0xFFFFFF);
        say(p, who, 12.5, 600, r.x + 64.0, y - 3.0, *tone);
        let q = rect(r.x + 64.0, y + 16.0, r.w - 84.0, 44.0);
        p.fill_round(q, 9.0, c(0x232735));
        p.text(
            what,
            &TextStyle { max_lines: 2, ..TextStyle::new(12.5, 400) },
            rect(q.x + 12.0, q.y + 5.0, q.w - 24.0, 36.0),
            c(0xD9DDEA),
        );
    }
    let q = rect(r.x + 18.0, r.bottom() - 54.0, r.w - 36.0, 38.0);
    p.fill_round(q, 9.0, c(0x232735));
    say(
        p,
        l("Escreva uma mensagem", "Escriba un mensaje", "Write a message"),
        12.5,
        400,
        q.x + 14.0,
        q.y + 10.0,
        0x7D859C,
    );
}

/// Desktop with two windows, on one monitor or on two with different scales.
pub fn desktop(g: &Rc<Gfx>, two: bool) -> Rc<Desktop> {
    let k = 1.25;
    let (w, h) = (1536.0, 864.0);
    let more = if two { 1280.0 / k } else { 0.0 };
    let a = rect(70.0, 64.0, 880.0, 600.0);
    let b = rect(1010.0, 150.0, 430.0, 470.0);
    let total = size((w + more) * k, h * k);
    let image = Canvas::new(g)
        .unwrap()
        .render(total.w as u32, total.h as u32, k, Color::BLACK, |p| {
            p.fill_rect(rect(0.0, 0.0, w + more, h), Fill::diagonal(c(0x0F1B3D), c(0x2B1550)));
            for (x, y, r, tone) in
                [(300.0, 760.0, 620.0, 0x1D9BD1), (1240.0, 160.0, 560.0, 0x8B3FD9), (820.0, 900.0, 480.0, 0x2563EB)]
            {
                let glow = Color::rgba(tone, 0.5);
                p.fill_ellipse(
                    rect(x - r, y - r, 2.0 * r, 2.0 * r),
                    Fill::Radial(pt(x, y), r, vec![(0.0, glow), (1.0, glow.with_alpha(0.0))]),
                );
            }
            sales(p, a);
            chat(p, b);
            p.fill_rect(rect(0.0, h - 48.0, w, 48.0), Color::rgba(0x0B0F1E, 0.86));
            for (i, tone) in [0x4F6BF6u32, 0xF59E0B, 0x10B981, 0xEF4444, 0xA855F7].iter().enumerate() {
                p.fill_round(
                    rect(w / 2.0 - 110.0 + i as f32 * 44.0, h - 38.0, 28.0, 28.0),
                    7.0,
                    Fill::diagonal(c(*tone), c(*tone).shift(20.0, -0.12)),
                );
            }
            say(p, "14:32", 12.0, 500, w - 62.0, h - 40.0, 0xE5E9F5);
            say(p, "22/12/2026", 12.0, 400, w - 86.0, h - 24.0, 0xE5E9F5);
        })
        .unwrap();
    let px = |r: Rect| rect(r.x * k, r.y * k, r.w * k, r.h * k).round();
    let mut monitors = vec![Monitor { area: rect(0.0, 0.0, w * k, h * k), scale: k, primary: true }];
    if two {
        monitors.push(Monitor { area: rect(w * k, 0.0, 1280.0, 1024.0), scale: 1.0, primary: false });
    }
    Rc::new(Desktop {
        image: Image::new(image),
        origin: (0, 0),
        monitors,
        windows: vec![
            Target { title: "Equipe de Suporte".into(), area: px(b) },
            Target { title: "Painel de vendas — Contoso".into(), area: px(a) },
        ],
        pointer: pt(700.0, 500.0),
    })
}

pub fn with_shots(g: &Rc<Gfx>, m: &mut Model) {
    let d = desktop(g, false);
    let areas = [
        rect(88.0, 80.0, 1100.0, 750.0),
        rect(1263.0, 188.0, 538.0, 588.0),
        rect(330.0, 370.0, 826.0, 430.0),
        rect(0.0, 0.0, 1920.0, 1080.0),
    ];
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
            bare: None,
        });
    }
}
