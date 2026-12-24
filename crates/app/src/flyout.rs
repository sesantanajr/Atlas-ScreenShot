//! Menu of the icon beside the clock.

use std::rc::Rc;

use atlas_core::settings::Action;
use atlas_ui::node::Kind;
use atlas_ui::*;
use windows::Win32::Foundation::RECT;

use crate::hub::{Page, mode_action, mode_list};
use crate::model::{Cmd, Shared, UpdateStatus};
use crate::strings::{T, t, tf};
use crate::widgets::*;

/// Space for the shadow around the menu.
pub const PAD: f32 = 18.0;
const W: f32 = 316.0;

#[derive(Clone, Debug)]
pub enum Msg {
    Do(Cmd),
}

pub struct Flyout {
    shared: Shared,
    /// Names of the elements that the arrow keys visit, by line.
    lines: Vec<Vec<String>>,
    at: Option<(usize, usize)>,
    height: f32,
}

impl Flyout {
    pub fn new(shared: Shared) -> Flyout {
        let mut f = Flyout { shared, lines: Vec::new(), at: None, height: 0.0 };
        f.build();
        f
    }

    /// Size of the window in DIP.
    pub fn window_size(&self) -> Size {
        size(W + 2.0 * PAD, self.height + 2.0 * PAD)
    }

    fn build(&mut self) -> Node<Msg> {
        let m = self.shared.get();
        let (th, s) = (m.theme(), &m.now);
        let (mut lines, mut h) = (Vec::new(), 0.0);
        let mut c = col().fill();

        // Name and shortcuts to the window.
        let name = if s.company_name.is_empty() { "Atlas ScreenShot" } else { &s.company_name };
        let logo = match &m.logo {
            Some(i) => {
                let mut p = picture(i.clone()).size(26.0, 26.0);
                p.kind = Kind::Picture { image: i.clone(), cover: false, radius: 6.0 };
                p
            }
            None => crate::brand::mark(26.0),
        };
        let small_button = |key: &str, ic: Icon, tip: &str, cmd: Cmd| {
            icon_button(&th, ic, tip, Msg::Do(cmd)).key(key).size(32.0, 32.0)
        };
        let mut head = row()
            .fill_w()
            .h(52.0)
            .pad_ltrb(14.0, 6.0, 9.0, 0.0)
            .gap(10.0)
            .child(logo)
            .child(text(name, 13.5, th.text).weight(650).one_line().fill_w());
        let mut line = vec!["open".to_owned()];
        head = head.child(small_button("open", Icon::PanelTop, t(T::TrayOpen), Cmd::Open(Page::Capture)));
        if !m.policies.kiosk() {
            line.push("preferences".into());
            head = head.child(small_button(
                "preferences",
                Icon::Settings2,
                t(T::NavPreferences),
                Cmd::Open(Page::Preferences),
            ));
        }
        lines.push(line);
        c = c.child(head);
        h += 52.0;

        // Capture modes, three by three.
        for group in mode_list().chunks(3) {
            let mut r = row().fill_w().pad_ltrb(10.0, 0.0, 10.0, 8.0).gap(8.0);
            let mut line = Vec::new();
            for (mode, label) in group {
                let key = format!("mode-{mode:?}");
                let tip = crate::hub::spoken(s.hotkey(mode_action(*mode)));
                r = r.child(
                    col()
                        .key(&key)
                        .fill_w()
                        .h(70.0)
                        .gap(7.0)
                        .center()
                        .radius(11.0)
                        .bg(th.text.with_alpha(0.045))
                        .bg_states(th.accent_soft, th.accent_soft.fade(1.4))
                        .border(1.0, Color::TRANSPARENT)
                        .border_hover(th.accent_line)
                        .child(icon(crate::overlay::mode_icon(*mode), 20.0, th.text2).hover_color(th.accent_text))
                        .child(text(t(*label), 12.0, th.text).weight(550).one_line())
                        .on_click(Msg::Do(Cmd::Act(mode_action(*mode))))
                        .role(Role::Button)
                        .label(t(*label))
                        .tip(&tip),
                );
                line.push(key);
            }
            lines.push(line);
            c = c.child(r);
            h += 78.0;
        }

        let mut item = |c: Node<Msg>, key: &str, ic: Icon, label: &str, hint: &str, look: (Color, Color), cmd: Cmd| {
            lines.push(vec![key.to_owned()]);
            h += 36.0;
            c.child(
                row()
                    .key(key)
                    .fill_w()
                    .h(36.0)
                    .pad_xy(12.0, 0.0)
                    .gap(12.0)
                    .radius(8.0)
                    .bg_states(th.text.with_alpha(0.07), th.text.with_alpha(0.12))
                    .child(icon(ic, 17.0, look.0))
                    .child(text(label, 13.0, look.1).weight(520).one_line().fill_w())
                    .child_if(!hint.is_empty(), || text(hint, 11.5, th.text3).one_line())
                    .on_click(Msg::Do(cmd))
                    .role(Role::Button)
                    .label(label),
            )
        };
        let plain = (th.text2, th.text);
        let keys_of = |a: Action| crate::hub::spoken(s.hotkey(a));
        let mut list = col().fill_w().pad_xy(8.0, 0.0);
        if !s.disable_ocr {
            list =
                item(list, "text", Icon::ScanText, t(T::TrayOcr), &keys_of(Action::Ocr), plain, Cmd::Act(Action::Ocr));
        }
        list = item(
            list,
            "color",
            Icon::Pipette,
            t(T::ToolColor),
            &keys_of(Action::ColorPicker),
            plain,
            Cmd::Act(Action::ColorPicker),
        );
        list = item(
            list,
            "delayed",
            Icon::Timer,
            t(T::TrayDelayed),
            &keys_of(Action::Delayed),
            plain,
            Cmd::Act(Action::Delayed),
        );
        list = item(
            list,
            "repeat",
            Icon::Repeat,
            t(T::RepeatLast),
            &keys_of(Action::RepeatLast),
            plain,
            Cmd::Act(Action::RepeatLast),
        );
        list = list.child(line_between(&th));

        let version = match &m.update {
            UpdateStatus::Available(v) if !crate::updater::is_forbidden(&m) => Some(v),
            UpdateStatus::InPlace(v) => Some(v),
            _ => None,
        };
        if let Some(v) = version.filter(|_| !s.hide_update_settings) {
            let accent = (th.accent_text, th.accent_text);
            list =
                item(list, "update", Icon::Sparkles, &tf(T::TrayUpdate, &[("v", v)]), "", accent, Cmd::InstallUpdate);
        }
        if !s.custom_support_url.is_empty() {
            let label = if s.custom_support_label.is_empty() { t(T::Support) } else { &s.custom_support_label };
            list = item(list, "support", Icon::ExternalLink, label, "", plain, Cmd::Link(s.custom_support_url.clone()));
        }
        if s.prevent_user_exit {
            h += 36.0;
            list = list.child(
                row()
                    .fill_w()
                    .h(36.0)
                    .pad_xy(12.0, 0.0)
                    .gap(12.0)
                    .child(icon(Icon::Lock, 16.0, th.text3))
                    .child(text(t(T::TrayProtected), 12.5, th.text3).one_line().fill_w()),
            );
        } else {
            list = item(list, "exit", Icon::Power, t(T::TrayExit), "", plain, Cmd::Exit);
        }
        c = c.child(list);
        self.height = h + 9.0 + 9.0;
        self.lines = lines;
        c
    }

    fn walk(&mut self, dx: i32, dy: i32, host: &mut Host) {
        let n = self.lines.len() as i32;
        let (l, c) = match self.at {
            None => (if dy < 0 { n - 1 } else { 0 }, 0),
            Some((l, c)) => {
                let l2 = (l as i32 + dy).rem_euclid(n);
                (l2, if dy == 0 { c as i32 + dx } else { c as i32 })
            }
        };
        let line = &self.lines[l as usize];
        let c = if dy == 0 { c.rem_euclid(line.len() as i32) } else { c.min(line.len() as i32 - 1) } as usize;
        host.focus(&line[c]);
        self.at = Some((l as usize, c));
    }
}

fn line_between(th: &Theme) -> Node<Msg> {
    col().fill_w().h(9.0).pad_xy(12.0, 4.0).child(divider(th))
}

impl View for Flyout {
    type Msg = Msg;

    fn theme(&self) -> Rc<Theme> {
        self.shared.theme()
    }

    fn view(&mut self, _: &Info) -> Node<Msg> {
        let th = self.shared.theme();
        let inside = self.build();
        col().fill().pad(PAD).child(
            stack()
                .fill()
                .radius(14.0)
                .bg(th.raised)
                .border(1.0, th.line_strong)
                .shadow(Shadow { blur: 18.0, dy: 6.0, color: th.shadow_big.color })
                .block()
                .enter(8.0)
                .child(inside),
        )
    }

    fn update(&mut self, msg: Msg, host: &mut Host) {
        let Msg::Do(c) = msg;
        self.shared.send(c);
        host.close();
    }

    fn event(&mut self, ev: Event, host: &mut Host) -> bool {
        match ev {
            Event::Active(false) => host.close(),
            Event::Key { chord, .. } => match chord.vk {
                vk::ESCAPE => host.close(),
                vk::DOWN => self.walk(0, 1, host),
                vk::UP => self.walk(0, -1, host),
                vk::RIGHT => self.walk(1, 0, host),
                vk::LEFT => self.walk(-1, 0, host),
                _ => return false,
            },
            _ => return false,
        }
        true
    }
}

/// Position of the menu: next to the icon and inside the screen, wherever the taskbar is.
pub fn place(icon: RECT, work: RECT, w: i32, h: i32, pad: i32) -> (i32, i32) {
    let (cx, cy) = ((icon.left + icon.right) / 2, (icon.top + icon.bottom) / 2);
    let gap = pad / 2;
    // The shadow around the menu may leave the screen, but not the menu.
    let inside = |v: i32, a: i32, b: i32, len: i32| v.clamp(a - pad + gap, (b - len + pad - gap).max(a - pad + gap));
    let (x, y) = if cx < work.left {
        (work.left - pad + gap, cy - h / 2)
    } else if cx >= work.right {
        (work.right - w + pad - gap, cy - h / 2)
    } else if cy < work.top {
        (cx - w / 2, work.top - pad + gap)
    } else {
        // Taskbar below, or the icon is in the window of hidden icons.
        (cx - w / 2, icon.top.min(work.bottom) - h + pad - gap)
    };
    (inside(x, work.left, work.right, w), inside(y, work.top, work.bottom, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT { left, top, right, bottom }
    }

    #[test]
    fn opens_beside_the_taskbar_on_any_side() {
        let (w, h, pad) = (300, 400, 20);
        let visible = |(x, y): (i32, i32)| (x + pad, y + pad, x + w - pad, y + h - pad);
        // Below: ends right above the taskbar.
        let work = r(0, 0, 1920, 1040);
        let v = visible(place(r(1700, 1045, 1724, 1075), work, w, h, pad));
        assert_eq!((v.1, v.3), (1040 - 10 - 360, 1030));
        assert!((v.0 + v.2) / 2 == 1712);
        // Near the corner it does not leave the screen.
        let v = visible(place(r(1890, 1045, 1914, 1075), work, w, h, pad));
        assert_eq!(v.2, 1910);
        // Above, left and right.
        assert_eq!(visible(place(r(1700, 5, 1724, 35), r(0, 40, 1920, 1080), w, h, pad)).1, 50);
        assert_eq!(visible(place(r(10, 900, 34, 930), r(60, 0, 1920, 1080), w, h, pad)).0, 70);
        assert_eq!(visible(place(r(1880, 900, 1904, 930), r(0, 0, 1860, 1080), w, h, pad)).2, 1850);
        // Window of hidden icons, above the taskbar.
        let v = visible(place(r(1600, 900, 1624, 930), work, w, h, pad));
        assert!(v.3 <= 900);
    }
}
