//! Shortcuts.

use atlas_core::hotkey::{self, Binding};

use super::*;

const CAPTURE: [(Action, T, Icon); 9] = [
    (Action::Region, T::HkRegion, Icon::Crop),
    (Action::Window, T::HkWindow, Icon::AppWindow),
    (Action::Monitor, T::HkMonitor, Icon::Monitor),
    (Action::FullScreen, T::HkFull, Icon::Expand),
    (Action::Freeform, T::HkFreeform, Icon::Lasso),
    (Action::Circular, T::HkCircular, Icon::Circle),
    (Action::RepeatLast, T::HkRepeat, Icon::Repeat),
    (Action::Delayed, T::HkDelayed, Icon::Timer),
    (Action::Ocr, T::HkOcr, Icon::ScanText),
];

/// Converts what was pressed into the text stored in the settings. None while only modifiers are down.
pub fn recorded(c: Chord) -> Option<String> {
    if (c.vk == vk::BACK || c.vk == vk::DELETE) && c.mods.none() {
        return Some(String::new());
    }
    let m = c.mods;
    let mods = (m.alt as u8 * hotkey::ALT)
        | (m.ctrl as u8 * hotkey::CTRL)
        | (m.shift as u8 * hotkey::SHIFT)
        | (m.win as u8 * hotkey::WIN);
    hotkey::key_name(c.vk)?;
    Some(Binding { mods, vk: c.vk }.to_string())
}

fn line(cx: &Cx, a: Action, title: T, ic: Icon, about: &str) -> Node<Msg> {
    let th = cx.t;
    let value = cx.s().hotkey(a).to_owned();
    let control = hotkey(th, &value, t(T::PressKeys), move |c| recorded(c).map(|v| Msg::Hotkey(a, v)))
        .key(&format!("hotkey-{a:?}"))
        .label(t(title));
    let warning = match &cx.hub.refused {
        Some((x, why)) if *x == a => Some(*why),
        _ if cx.s().duplicated_hotkeys().contains(&a) => Some(T::HkDuplicate),
        _ if cx.m.taken.contains(&a) => Some(T::HkTaken),
        _ => None,
    };
    let (about, color) = warning.map_or((about.to_owned(), th.text2), |w| (t(w).to_owned(), th.warning));
    let mut n = cx.row(a.policy(), ic, title, "", control);
    if !about.is_empty() {
        // Second line of the text column.
        let words = n.kids.remove(1);
        n.kids.insert(1, words.child(text(about, 12.5, color).leading(1.4)));
    }
    n
}

pub fn page(cx: &Cx) -> Node<Msg> {
    let (th, s) = (cx.t, cx.s());
    let print = vec![
        line(cx, Action::Primary, T::HkPrimary, Icon::Camera, t(T::HkPrimaryText)),
        cx.switch(
            "ReplacePrintScreen",
            Icon::Printer,
            T::PrintReplace,
            T::PrintReplaceText,
            s.replace_print_screen,
            |s, v| {
                s.replace_print_screen = v;
                if !v {
                    s.force_print_screen_key = false;
                }
            },
        ),
        cx.switch(
            "ForcePrintScreenKey",
            Icon::Focus,
            T::PrintForce,
            T::PrintForceText,
            s.force_print_screen_key,
            |s, v| {
                s.force_print_screen_key = v;
                s.replace_print_screen |= v;
            },
        ),
        cx.switch(
            "AllowPrintScreenFallbacks",
            Icon::Keyboard,
            T::PrintFallback,
            T::PrintFallbackText,
            s.allow_print_screen_fallbacks,
            |s, v| s.allow_print_screen_fallbacks = v,
        ),
        cx.switch(
            "InterceptWinShiftS",
            Icon::Grid3x3,
            T::PrintWinShiftS,
            T::PrintWinShiftSText,
            s.intercept_win_shift_s,
            |s, v| s.intercept_win_shift_s = v,
        ),
        profile(cx),
        tester(cx),
    ];
    let rows: Vec<_> = CAPTURE
        .iter()
        .filter(|x| x.0 != Action::Ocr || !s.disable_ocr)
        .map(|(a, l, i)| line(cx, *a, *l, *i, ""))
        .chain([
            line(cx, Action::ColorPicker, T::HkColor, Icon::Pipette, ""),
            line(cx, Action::Open, T::HkOpen, Icon::PanelTop, ""),
        ])
        .collect();
    // It restores all of them, and the ones that the company decides stay as they are.
    let free = Action::ALL.into_iter().find(|a| !cx.m.policies.locks(a.policy()));
    col()
        .gap(24.0)
        .child(
            row()
                .fill_w()
                .gap(12.0)
                .cross(Cross::End)
                .child(page_head(th, t(T::NavHotkeys), t(T::HotkeysSubtitle)).fill_w())
                .child_opt(free.map(|a| {
                    secondary(th, t(T::RestoreHotkeys), Some(Icon::RotateCcw), set(a.policy(), |s| preset(s, 0)))
                        .disabled(cx.is_away())
                })),
        )
        .child_opt(away(cx))
        .child(group(th, t(T::GroupPrint), print))
        .child(group(th, t(T::GroupCapture), rows))
}

/// Ready-made shortcuts: 0 full keyboard, 1 notebook with Fn+Print, 2 notebook without a Print key.
pub fn preset(s: &mut Settings, kind: usize) {
    let d = Settings::default();
    for a in Action::ALL {
        s.set_hotkey(a, d.hotkey(a));
    }
    s.replace_print_screen = true;
    s.allow_print_screen_fallbacks = true;
    s.force_print_screen_key = kind > 0;
    s.intercept_win_shift_s = kind > 0;
    if kind == 2 {
        s.set_hotkey(Action::Primary, "Ctrl+Shift+S");
        s.set_hotkey(Action::Region, "F12");
        s.set_hotkey(Action::Window, "Ctrl+Shift+W");
        s.set_hotkey(Action::Monitor, "Ctrl+Shift+M");
        s.set_hotkey(Action::FullScreen, "Ctrl+Shift+F");
    }
}

fn profile(cx: &Cx) -> Node<Msg> {
    let th = cx.t;
    let s = cx.s();
    let mut selected = usize::MAX;
    for k in 0..3 {
        let mut p = s.clone();
        preset(&mut p, k);
        if p == *s {
            selected = k;
        }
    }
    let names = [T::ProfileDesktop, T::ProfileFn, T::ProfileNoPrint];
    let list =
        names.iter().enumerate().map(|(k, n)| (t(*n).to_owned(), set("PrimaryPrintHotkey", move |s| preset(s, k))));
    let mut list: Vec<_> = list.collect();
    if selected == usize::MAX {
        selected = list.len();
        list.push((t(T::ProfileCustom).to_owned(), set("PrimaryPrintHotkey", |_| ())));
    }
    setting(th, Icon::WandSparkles, t(T::KeyboardProfile), t(T::KeyboardProfileText), {
        let n = select(th, list, selected).min_w(210.0).label(t(T::KeyboardProfile));
        // All of them give Print Screen to Atlas.
        let without_print: &[&str] = if s.replace_print_screen { &[] } else { &["ReplacePrintScreen"] };
        cx.guard(&[&["PrimaryPrintHotkey"], without_print].concat(), n.disabled(cx.is_away()))
    })
}

fn tester(cx: &Cx) -> Node<Msg> {
    let th = cx.t;
    let (about, on) = match &cx.m.key_test {
        None => (t(T::KeyTestText).to_owned(), false),
        Some(None) => (t(T::KeyTestWaiting).to_owned(), true),
        Some(Some(k)) => (tf(T::KeyTestSeen, &[("key", k)]), true),
    };
    let label = if on { T::KeyTestStop } else { T::KeyTestStart };
    let b = if on {
        primary(th, t(label), None, Msg::Do(Cmd::TestKeys(false)))
    } else {
        secondary(th, t(label), None, Msg::Do(Cmd::TestKeys(true)))
    };
    setting(th, Icon::Search, t(T::KeyTest), &about, b)
}
