//! Start page: capture modes, quick options and the last captures.

use atlas_core::settings::{Mode, Workflow};

use super::*;

pub const MODES: [(Mode, T, T); 6] = [
    (Mode::Region, T::ModeRegion, T::ModeRegionText),
    (Mode::Window, T::ModeWindow, T::ModeWindowText),
    (Mode::Monitor, T::ModeMonitor, T::ModeMonitorText),
    (Mode::FullScreen, T::ModeFull, T::ModeFullText),
    (Mode::Freeform, T::ModeFreeform, T::ModeFreeformText),
    (Mode::Circular, T::ModeCircular, T::ModeCircularText),
];

pub fn mode_action(m: Mode) -> Action {
    match m {
        Mode::Region => Action::Region,
        Mode::Window => Action::Window,
        Mode::Monitor => Action::Monitor,
        Mode::FullScreen => Action::FullScreen,
        Mode::Freeform => Action::Freeform,
        Mode::Circular => Action::Circular,
    }
}

pub fn page(cx: &Cx) -> Node<Msg> {
    let (th, s) = (cx.t, cx.s());
    let tiles = MODES.map(|(mode, name, about)| mode_tile(cx, mode, t(name), t(about)));
    // One line of six or two of three, never a lonely tile.
    let w = cx.room();
    let cols = if w >= 740.0 { 6.0 } else { 3.0 };
    let tile_w = ((w - 12.0 * (cols - 1.0)) / cols).floor() - 1.0;
    let mut c =
        col().gap(22.0).child(hero(cx)).child(col().fill_w().grid(tile_w).gap(12.0).children(tiles)).child(options(cx));
    c = c.child(
        // A kiosk has no other page.
        row()
            .fill_w()
            .child(h2(th, t(T::RecentTitle)))
            .child(spacer())
            .child_if(!cx.m.shots.is_empty() && !cx.m.policies.kiosk(), || {
                link(th, t(T::SeeAll), Some(Icon::ChevronRight), Msg::Go(Page::Recent))
            }),
    );
    if cx.m.shots.is_empty() {
        let key =
            if s.primary_print_hotkey.is_empty() { "Print Screen".into() } else { spoken(&s.primary_print_hotkey) };
        c.child(empty(th, t(T::RecentEmptyTitle), &tf(T::RecentEmptyText, &[("key", &key)])))
    } else {
        c.child(
            col().fill_w().grid(200.0).gap(12.0).children(cx.m.shots.iter().rev().take(4).map(|x| recent::shot(cx, x))),
        )
    }
}

/// "Ctrl+Shift+S" → "Ctrl + Shift + S"
pub fn spoken(binding: &str) -> String {
    binding.split('+').map(key_label).collect::<Vec<_>>().join(" + ")
}

pub fn empty(th: &Theme, title: &str, about: &str) -> Node<Msg> {
    let (line, soft) = (th.line_strong, th.accent_soft);
    let (accent, paper) = (th.accent_text, th.surface.over(th.bg));
    card(th)
        .fill_w()
        .pad(26.0)
        .gap(6.0)
        .cross(Cross::Center)
        .child(
            canvas(move |p, r, _| {
                let c = r.center();
                for (dx, a) in [(-13.0, -9.0), (13.0, 9.0), (0.0, 0.0)] {
                    let q = rect(c.x - 27.0 + dx, c.y - 18.0 + dx.abs() * 0.18, 54.0, 37.0);
                    p.rotated(a, q.center(), |p| {
                        // The colors are translucent, and one card must not be seen through the other.
                        p.fill_round(q, 7.0, paper);
                        p.fill_round(q, 7.0, if dx == 0.0 { soft } else { line.fade(0.35) });
                        p.stroke_round(q, 7.0, 1.2, if dx == 0.0 { accent.fade(0.7) } else { line });
                    });
                }
                p.icon(Icon::Image, rect(c.x - 9.0, c.y - 8.5, 18.0, 18.0), accent, 1.8);
            })
            .size(120.0, 56.0),
        )
        .child(text(title, 14.0, th.text).weight(600))
        .child(small(th, about).align(Align::Center))
}

fn hero(cx: &Cx) -> Node<Msg> {
    let (th, s) = (cx.t, cx.s());
    let (a, b) = (th.accent, th.accent2);
    let on = th.on_accent;
    let light = on.luminance() > 0.5;
    // White text needs a dark enough gradient behind it, whatever the chosen accent.
    let (a, b) =
        if light && !th.high_contrast { (a.mix(Color::BLACK, 0.12), b.mix(Color::BLACK, 0.22)) } else { (a, b) };
    let art = canvas(move |p, r, st| {
        p.fill_round(r, 18.0, Fill::diagonal(a, b));
        p.clip_round(r, 18.0, |p| {
            let glow = rect(r.right() - 420.0, r.y - 210.0, 520.0, 520.0);
            p.fill_ellipse(
                glow,
                Fill::Radial(
                    pt(0.5, 0.5),
                    0.5,
                    vec![(0.0, Color::rgba(0xFFFFFF, 0.24)), (1.0, Color::rgba(0xFFFFFF, 0.0))],
                ),
            );
            let low = rect(r.x - 160.0, r.bottom() - 90.0, 420.0, 300.0);
            p.fill_ellipse(
                low,
                Fill::Radial(
                    pt(0.5, 0.5),
                    0.5,
                    vec![(0.0, Color::rgba(0x05060A, 0.22)), (1.0, Color::rgba(0x05060A, 0.0))],
                ),
            );
            if r.w > 560.0 {
                viewfinder(p, rect(r.right() - 268.0, r.y + 24.0, 236.0, r.h - 48.0), on, st.hover);
            }
        });
    })
    .fill();
    let key = &s.primary_print_hotkey;
    let cta_text = if light { a.mix(Color::BLACK, 0.18) } else { Color::WHITE };
    let cta = row()
        .key("new-capture")
        .h(42.0)
        .pad_ltrb(16.0, 0.0, if key.is_empty() { 18.0 } else { 9.0 }, 0.0)
        .gap(10.0)
        .radius(11.0)
        .bg(on)
        .bg_states(on.mix(a, 0.06), on.mix(a, 0.14))
        .shadow(Shadow { blur: 16.0, dy: 5.0, color: Color::rgba(0x05060A, 0.22) })
        .child(icon(Icon::Scan, 18.0, cta_text).label(""))
        .child(text(t(T::NewCapture), 14.5, cta_text).weight(650).one_line())
        .child_if(!key.is_empty(), || keys(key, cta_text, cta_text.with_alpha(0.08), cta_text.with_alpha(0.16)))
        .on_click(Msg::Do(Cmd::CaptureDefault))
        .role(Role::Button)
        .label(t(T::NewCapture));
    let again = row()
        .h(42.0)
        .pad_xy(15.0, 0.0)
        .gap(9.0)
        .radius(11.0)
        .bg(on.with_alpha(0.13))
        .bg_states(on.with_alpha(0.22), on.with_alpha(0.1))
        .border(1.0, on.with_alpha(0.22))
        .child(icon(Icon::Repeat, 16.0, on))
        .child(text(t(T::RepeatLast), 13.5, on).weight(600).one_line())
        .on_click(Msg::Do(Cmd::RepeatLast))
        .role(Role::Button);
    let content = col()
        .fill()
        .pad_ltrb(28.0, 26.0, 28.0, 26.0)
        .main(Main::Center)
        .child(text(t(T::HeroTitle), 25.0, on).weight(650).face(Face::Display).max_w(470.0).role(Role::Heading))
        .child(text(t(T::HeroText), 14.0, on.with_alpha(0.9)).leading(1.45).max_w(360.0).pad_ltrb(0.0, 7.0, 0.0, 19.0))
        .child(row().gap(10.0).child(cta).child_if(cx.m.state.last_region.is_some(), || again));
    stack().fill_w().h(196.0).child(art).child(content)
}

/// Decoration: a small capture being annotated.
fn viewfinder(p: &mut Painter<'_>, r: Rect, on: Color, hover: f32) {
    let r = r.inflate(hover * 2.0);
    let shot = rect(r.x + 22.0, r.y + 14.0, r.w - 44.0, r.h - 28.0);
    p.shadow(shot, 10.0, Shadow { blur: 22.0, dy: 8.0, color: Color::rgba(0x05060A, 0.28) });
    p.fill_round(shot, 10.0, Color::rgba(0xFFFFFF, 0.95));
    p.fill_round(rect(shot.x, shot.y, shot.w, 17.0), 10.0, Color::rgba(0x1B2440, 0.07));
    for (i, c) in [0xFF5F56u32, 0xFFBD2E, 0x27C93F].iter().enumerate() {
        p.fill_ellipse(rect(shot.x + 9.0 + 9.0 * i as f32, shot.y + 6.0, 5.0, 5.0), Color::rgb(*c));
    }
    let ink = |a| Color::rgba(0x1B2440, a);
    p.fill_round(rect(shot.x + 12.0, shot.y + 28.0, 62.0, 7.0), 3.5, ink(0.34));
    p.fill_round(rect(shot.x + 12.0, shot.y + 42.0, 88.0, 5.0), 2.5, ink(0.16));
    p.fill_round(rect(shot.x + 12.0, shot.y + 52.0, 74.0, 5.0), 2.5, ink(0.16));
    let button = rect(shot.x + 12.0, shot.bottom() - 32.0, 52.0, 17.0);
    p.fill_round(button, 5.0, Color::rgb(0x4F6BF6));
    p.stroke_round(button.inflate(5.0), 7.0, 2.4, Color::rgb(0xF43F5E));
    let tip = pt(button.right() + 9.0, button.center().y);
    let tail = pt(tip.x + 46.0, tip.y - 26.0);
    p.curve(&[tail, pt(tail.x - 10.0, tip.y - 3.0), pt(tip.x + 14.0, tip.y), tip], 2.8, Color::rgb(0xF43F5E), false);
    p.polyline(&[tip.offset(8.0, -6.5), tip, tip.offset(9.0, 5.5)], false, 2.8, Color::rgb(0xF43F5E));
    let n = rect(tail.x - 8.0, tail.y - 22.0, 21.0, 21.0);
    p.fill_ellipse(n, Color::rgb(0xF43F5E));
    p.text("1", &TextStyle { align: Align::Center, ..TextStyle::new(11.5, 700) }, n, Color::WHITE);
    let c = on.with_alpha(0.85);
    for (x, y, sx, sy) in [
        (r.x, r.y, 1.0, 1.0),
        (r.right(), r.y, -1.0, 1.0),
        (r.x, r.bottom(), 1.0, -1.0),
        (r.right(), r.bottom(), -1.0, -1.0),
    ] {
        p.curve(
            &[pt(x, y + 18.0 * sy), pt(x, y + 8.0 * sy), pt(x, y), pt(x + 8.0 * sx, y), pt(x + 18.0 * sx, y)],
            2.6,
            c,
            false,
        );
    }
}

fn mode_tile(cx: &Cx, mode: Mode, name: &str, about: &str) -> Node<Msg> {
    let th = cx.t;
    let default = cx.s().default_capture_mode == mode;
    let binding = cx.s().hotkey(mode_action(mode));
    let tip = if binding.is_empty() { None } else { Some(spoken(binding)) };
    let (line, soft, accent, surface) =
        (th.text.with_alpha(0.2), th.accent_soft, th.accent_text, th.text.with_alpha(0.045));
    let mut n = card(th)
        .key(&format!("mode-{mode:?}"))
        .fill_w()
        .pad_ltrb(14.0, 14.0, 14.0, 13.0)
        .gap(2.0)
        .bg_states(th.surface_hover, th.surface_press)
        .border_hover(th.accent_line)
        .lift(3.0)
        .child(canvas(move |p, r, _| art(p, r, mode, line, soft, accent, surface)).fill_w().h(62.0))
        .child(col().h(9.0))
        .child(
            row().fill_w().gap(6.0).child(text(name, 14.0, th.text).weight(600).one_line()).child_if(default, || {
                col().size(6.0, 6.0).radius(3.0).bg(th.accent_text).tip(t(T::DefaultMode)).label(t(T::DefaultMode))
            }),
        )
        .child(text(about, 12.0, th.text2).max_lines(2))
        .on_click(Msg::Do(Cmd::Capture(mode)))
        .role(Role::Button)
        .label(name);
    if let Some(k) = tip {
        n = n.tip(k);
    }
    n
}

fn art(p: &mut Painter<'_>, r: Rect, mode: Mode, line: Color, soft: Color, accent: Color, surface: Color) {
    let c = r.center();
    let screen = |p: &mut Painter<'_>, q: Rect, on: bool| {
        p.fill_round(q, 6.0, if on { soft } else { surface });
        p.stroke_round(q, 6.0, 1.4, if on { accent } else { line });
    };
    let stand = |p: &mut Painter<'_>, x: f32, y: f32, c: Color| {
        p.line(pt(x, y), pt(x, y + 5.0), 1.4, c);
        p.line(pt(x - 8.0, y + 5.0), pt(x + 8.0, y + 5.0), 1.4, c);
    };
    let whole = rect(c.x - 42.0, c.y - 28.0, 84.0, 56.0);
    match mode {
        Mode::Region => {
            screen(p, whole, false);
            let q = rect(c.x - 25.0, c.y - 15.0, 46.0, 30.0);
            p.fill_rect(q, soft);
            p.stroke_round(q, 0.0, 1.6, accent);
            for (x, y) in [(q.x, q.y), (q.right(), q.y), (q.x, q.bottom()), (q.right(), q.bottom())] {
                p.fill_ellipse(rect(x - 2.8, y - 2.8, 5.6, 5.6), accent);
            }
        }
        Mode::Window => {
            let back = rect(c.x - 40.0, c.y - 26.0, 56.0, 38.0);
            screen(p, back, false);
            p.line(pt(back.x, back.y + 9.0), pt(back.right(), back.y + 9.0), 1.2, line);
            let front = rect(c.x - 18.0, c.y - 12.0, 58.0, 40.0);
            screen(p, front, true);
            p.line(pt(front.x, front.y + 10.0), pt(front.right(), front.y + 10.0), 1.4, accent);
            for i in 0..3 {
                p.fill_ellipse(rect(front.x + 5.0 + 5.0 * i as f32, front.y + 3.8, 2.8, 2.8), accent);
            }
        }
        Mode::Monitor => {
            let q = rect(c.x - 36.0, c.y - 27.0, 72.0, 44.0);
            screen(p, q, true);
            stand(p, c.x, q.bottom(), accent);
        }
        Mode::FullScreen => {
            for dx in [-45.0, 3.0] {
                let q = rect(c.x + dx, c.y - 20.0, 42.0, 30.0);
                screen(p, q, true);
                stand(p, q.center().x, q.bottom(), accent);
            }
        }
        Mode::Freeform => {
            screen(p, whole, false);
            let pts: Vec<Point> = [
                (-22.0, 2.0),
                (-20.0, -13.0),
                (-6.0, -18.0),
                (4.0, -10.0),
                (18.0, -15.0),
                (27.0, -3.0),
                (20.0, 11.0),
                (6.0, 11.0),
                (-4.0, 18.0),
                (-18.0, 13.0),
                (-22.0, 2.0),
            ]
            .iter()
            .map(|(x, y)| pt(c.x + x, c.y + y))
            .collect();
            p.fill_polygon(&pts, soft);
            p.curve(&pts, 1.7, accent, false);
        }
        Mode::Circular => {
            screen(p, whole, false);
            let q = rect(c.x - 19.0, c.y - 19.0, 38.0, 38.0);
            p.fill_ellipse(q, soft);
            p.stroke_ellipse(q, 1.7, accent);
        }
    }
}

fn options(cx: &Cx) -> Node<Msg> {
    let (th, s) = (cx.t, cx.s());
    let after = [
        (Workflow::Annotate, T::AfterAnnotate, Icon::PencilLine),
        (Workflow::Copy, T::AfterCopy, Icon::Copy),
        (Workflow::SaveAndCopy, T::AfterSave, Icon::Save),
        (Workflow::Editor, T::AfterEditor, Icon::WandSparkles),
    ];
    let list: Vec<_> = after.iter().filter(|a| a.0 != Workflow::SaveAndCopy || !s.disable_save_to_disk).collect();
    let at = list.iter().position(|a| a.0 == s.post_capture_workflow).unwrap_or(0);
    let flow = segmented(
        th,
        list.iter()
            .map(|(w, l, i)| {
                let w = *w;
                (t(*l).to_owned(), Some(*i), set("PostCaptureWorkflow", move |s| s.post_capture_workflow = w))
            })
            .collect(),
        at,
    );
    let delays = [0, 3, 5, 10];
    let at = delays.iter().position(|d| *d == s.default_delay_seconds).unwrap_or(match s.default_delay_seconds {
        1..=3 => 1,
        4..=7 => 2,
        _ => 3,
    });
    let delay = segmented(
        th,
        delays
            .iter()
            .map(|d| {
                let d = *d;
                let label = if d == 0 { t(T::DelayNone).to_owned() } else { tf(T::Seconds, &[("n", &d.to_string())]) };
                (label, None, set("DefaultDelaySeconds", move |s| s.default_delay_seconds = d))
            })
            .collect(),
        at,
    );
    let labelled = |label: T, name: &str, n: Node<Msg>| {
        col().gap(7.0).child(text(t(label), 12.5, th.text2).weight(550).pad_xy(3.0, 0.0)).child(cx.guard(&[name], n))
    };
    let tool = |ic: Icon, label: T, c: Cmd| secondary(th, t(label), Some(ic), Msg::Do(c));
    let tools = row()
        .gap(8.0)
        .cross(Cross::End)
        .child_if(!s.disable_ocr, || tool(Icon::ScanText, T::ToolTextShort, Cmd::ScreenText))
        .child(icon_tile(th, Icon::Pipette, t(T::ToolColor), Msg::Do(Cmd::PickColor)))
        .child(icon_tile(th, Icon::ClipboardPaste, t(T::ToolPaste), Msg::Do(Cmd::PasteToEditor)));
    row()
        .fill_w()
        .gap(16.0)
        .cross(Cross::End)
        .wrap(14.0)
        .child(labelled(T::AfterCapture, "PostCaptureWorkflow", flow))
        .child(labelled(T::Delay, "DefaultDelaySeconds", delay))
        .child(spacer())
        .child(tools)
}

fn icon_tile(th: &Theme, ic: Icon, tip: &str, msg: Msg) -> Node<Msg> {
    row()
        .size(38.0, 36.0)
        .main(Main::Center)
        .radius(R_CTRL)
        .bg(th.surface)
        .bg_states(th.surface_hover, th.surface_press)
        .border(1.0, th.line)
        .border_hover(th.line_strong)
        .child(icon(ic, 16.0, th.text))
        .on_click(msg)
        .tip(tip)
        .label(tip)
        .role(Role::Button)
}
