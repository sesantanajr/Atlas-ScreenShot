//! Main window.

mod about;
mod capture;
mod hotkeys;
mod organization;
mod preferences;
mod recent;
mod updates;

use std::rc::Rc;

use atlas_core::settings::{Action, Settings};
use atlas_ui::node::Kind;
use atlas_ui::*;

use crate::model::{Cmd, Model, Shared};
use crate::strings::{T, t, tf};
use crate::widgets::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Capture,
    Recent,
    Hotkeys,
    Preferences,
    Updates,
    Organization,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Capture,
    Files,
    Markup,
    Look,
    System,
}

pub use preferences::{ACCENTS, STROKES};

type Change = Rc<dyn Fn(&mut Settings)>;

/// Name of a capture mode.
pub fn mode_name(m: atlas_core::settings::Mode) -> T {
    capture::MODES.iter().find(|x| x.0 == m).map_or(T::ModeRegion, |x| x.1)
}

#[derive(Clone)]
pub enum Msg {
    Go(Page),
    Tab(Tab),
    Do(Cmd),
    /// Name of the policy that would lock it, and what changes.
    Set(&'static str, Change),
    Hotkey(Action, String),
    /// Typing in a field that only changes the setting when it is finished.
    Draft(&'static str, String),
    Theme,
    AskReset,
    Reset,
    CloseDialog,
    Minimize,
    Maximize,
    Close,
}

fn set(name: &'static str, f: impl Fn(&mut Settings) + 'static) -> Msg {
    Msg::Set(name, Rc::new(f))
}

pub struct Hub {
    shared: Shared,
    pub page: Page,
    pub tab: Tab,
    confirm_reset: bool,
    /// Problem with a shortcut that was refused.
    refused: Option<(Action, T)>,
    notice: Option<(String, bool)>,
}

const NOTICE: u32 = 1;

impl Hub {
    pub fn new(shared: Shared) -> Hub {
        Hub { shared, page: Page::Capture, tab: Tab::Capture, confirm_reset: false, refused: None, notice: None }
    }

    /// Short message at the bottom of the window.
    pub fn notify(&mut self, s: impl Into<String>, ok: bool, host: &mut Host) {
        self.notice = Some((s.into(), ok));
        host.timer(NOTICE, 3600);
    }
}

/// What the pages receive to draw themselves.
struct Cx<'a> {
    t: &'a Theme,
    m: &'a Model,
    hub: &'a Hub,
    size: Size,
}

impl Cx<'_> {
    fn s(&self) -> &Settings {
        &self.m.now
    }

    /// Locks a control when a policy decides the setting.
    fn guard(&self, name: &str, control: Node<Msg>) -> Node<Msg> {
        if self.m.policies.locks(name) { managed(self.t, t(T::Managed), control) } else { control }
    }

    fn row(&self, name: &str, ic: Icon, title: T, about: &str, control: Node<Msg>) -> Node<Msg> {
        setting(self.t, ic, t(title), about, self.guard(name, control))
    }

    fn switch(&self, name: &'static str, ic: Icon, title: T, about: T, on: bool, f: fn(&mut Settings, bool)) -> Node<Msg> {
        if self.m.policies.locks(name) {
            let toggle = Node::new(Kind::Toggle { on, look: toggle_look(self.t) });
            return setting(self.t, ic, t(title), t(about), managed(self.t, t(T::Managed), toggle));
        }
        switch(self.t, ic, t(title), t(about), on, set(name, move |s| f(s, !on)))
    }

    /// Drop-down for a setting with a fixed list of values.
    fn choice<V: Copy + PartialEq + 'static>(
        &self,
        name: &'static str,
        now: V,
        options: &[(V, String)],
        f: fn(&mut Settings, V),
    ) -> Node<Msg> {
        let selected = options.iter().position(|o| o.0 == now).unwrap_or(0);
        let list = options.iter().map(|(v, l)| {
            let v = *v;
            (l.clone(), set(name, move |s| f(s, v)))
        });
        self.guard(name, select(self.t, list.collect(), selected))
    }
}

fn page_head<M>(t: &Theme, title: &str, about: &str) -> Node<M> {
    col().gap(6.0).child(h1(t, title)).child_if(!about.is_empty(), || body(t, about))
}

impl View for Hub {
    type Msg = Msg;

    fn theme(&self) -> Rc<Theme> {
        self.shared.theme()
    }

    fn view(&mut self, info: &Info) -> Node<Msg> {
        let m = self.shared.get();
        let th = m.theme();
        let cx = Cx { t: &th, m: &m, hub: self, size: info.size };
        let kiosk = m.policies.kiosk();
        let page = if kiosk { Page::Capture } else { self.page };
        let content = match page {
            Page::Capture => capture::page(&cx),
            Page::Recent => recent::page(&cx),
            Page::Hotkeys => hotkeys::page(&cx),
            Page::Preferences => preferences::page(&cx),
            Page::Updates => updates::page(&cx),
            Page::Organization => organization::page(&cx),
            Page::About => about::page(&cx),
        };
        let body = col().fill().scroll().key(&format!("page-{page:?}-{:?}", self.tab)).child(
            col().fill_w().pad_ltrb(36.0, 6.0, 36.0, 40.0).child(
                col().fill_w().max_w(980.0).key(&format!("content-{page:?}-{:?}", self.tab)).enter(10.0).child(content),
            ),
        );
        let main = col()
            .fill()
            .child(caption(&th, info))
            .child(body);
        let root = row()
            .fill()
            .cross(Cross::Stretch)
            .bg(if info.mica { th.bg_tint } else { th.bg })
            .child_if(!kiosk, || sidebar(&cx, page))
            .child(main);
        let mut layers = stack().fill().child(root);
        if let Some((s, ok)) = &self.notice {
            layers = layers.child(notice(&th, s, *ok));
        }
        if self.confirm_reset {
            layers = layers.child(dialog(&th, t(T::ResetConfirm), t(T::ResetConfirmText), vec![
                secondary(&th, t(T::Cancel), None, Msg::CloseDialog),
                danger(&th, t(T::RestoreAction), None, Msg::Reset),
            ]));
        }
        layers
    }

    fn update(&mut self, msg: Msg, host: &mut Host) {
        match msg {
            Msg::Go(p) => {
                self.page = p;
                self.refused = None;
            }
            Msg::Tab(x) => self.tab = x,
            Msg::Do(c) => self.shared.send(c),
            Msg::Set(name, f) => self.shared.set(name, |s| f(s)),
            Msg::Draft(..) => {}
            Msg::Hotkey(a, v) => {
                let b = atlas_core::hotkey::Binding::parse(&v);
                if b.is_some_and(|b| !b.is_safe()) {
                    self.refused = Some((a, T::HkUnsafe));
                } else {
                    self.refused = None;
                    self.shared.set(a.policy(), |s| s.set_hotkey(a, &v));
                    host.unfocus();
                }
            }
            Msg::Theme => {
                use atlas_core::settings::ThemeMode;
                let dark = self.shared.get().dark();
                let next = if dark { ThemeMode::Light } else { ThemeMode::Dark };
                self.shared.set("AppThemeMode", |s| s.theme_mode = next);
            }
            Msg::AskReset => self.confirm_reset = true,
            Msg::Reset => {
                self.confirm_reset = false;
                self.shared.send(Cmd::ResetAll);
            }
            Msg::CloseDialog => self.confirm_reset = false,
            Msg::Minimize => host.run(|h| window::minimize(h)),
            Msg::Maximize => host.run(|h| window::toggle_maximize(h)),
            Msg::Close => host.close(),
        }
    }

    fn event(&mut self, ev: Event, host: &mut Host) -> bool {
        match ev {
            Event::Timer(NOTICE) => {
                self.notice = None;
                host.kill_timer(NOTICE);
                true
            }
            Event::Key { chord, .. } if chord.vk == vk::ESCAPE && self.confirm_reset => {
                self.confirm_reset = false;
                true
            }
            Event::Key { chord, .. } if chord.vk == b'V' as u16 && chord.mods == Mods::CTRL => {
                self.shared.send(Cmd::PasteToEditor);
                true
            }
            _ => false,
        }
    }
}

/// Top strip with the window buttons. Dragging it moves the window.
fn caption(th: &Theme, info: &Info) -> Node<Msg> {
    let b = |ic: Icon, tip: T, msg: Msg, close: bool| {
        let (hover, press, over) = if close {
            (Color::rgb(0xC42B1C), Color::rgb(0xB3261A), Color::WHITE)
        } else {
            (th.text.with_alpha(0.08), th.text.with_alpha(0.05), th.text)
        };
        row()
            .size(46.0, 34.0)
            .main(Main::Center)
            .bg_states(hover, press)
            .child(icon(ic, 14.0, th.text2).hover_color(over))
            .on_click(msg)
            .no_focus()
            .label(t(tip))
            .role(Role::Button)
    };
    let max = if info.maximized { (Icon::Copy, T::Restore) } else { (Icon::Square, T::Maximize) };
    row()
        .fill_w()
        .h(44.0)
        .caption()
        .cross(Cross::Start)
        .child(spacer())
        .child(b(Icon::Minus, T::Minimize, Msg::Minimize, false))
        .child(b(max.0, max.1, Msg::Maximize, false).key("window-maximize"))
        .child(b(Icon::X, T::Close, Msg::Close, true))
}

fn sidebar(cx: &Cx, page: Page) -> Node<Msg> {
    let th = cx.t;
    let s = cx.s();
    let item = |p: Page, ic: Icon, label: T| {
        let on = p == page;
        row()
            .key(&format!("nav-{p:?}"))
            .fill_w()
            .h(40.0)
            .pad_xy(12.0, 0.0)
            .gap(12.0)
            .radius(10.0)
            .bg(if on { th.accent_soft } else { Color::TRANSPARENT })
            .bg_states(if on { th.accent_soft.fade(1.25) } else { th.text.with_alpha(0.06) }, th.text.with_alpha(0.1))
            .child(icon(ic, 18.0, if on { th.accent_text } else { th.text2 }).hover_color(if on { th.accent_text } else { th.text }))
            .child(
                text(t(label), 14.0, if on { th.text } else { th.text2 })
                    .weight(if on { 600 } else { 500 })
                    .hover_color(th.text)
                    .one_line(),
            )
            .on_click(Msg::Go(p))
            .role(Role::Tab)
            .selected(on)
    };
    let name = if s.company_name.is_empty() { "Atlas ScreenShot" } else { &s.company_name };
    let under = if !s.custom_app_subtitle.is_empty() {
        s.custom_app_subtitle.clone()
    } else if !s.company_name.is_empty() {
        "Atlas ScreenShot".into()
    } else {
        "Jornada 365".into()
    };
    let brand = row()
        .fill_w()
        .h(72.0)
        .pad_ltrb(12.0, 14.0, 8.0, 0.0)
        .gap(12.0)
        .caption()
        .child(match &cx.m.logo {
            Some(i) => {
                let mut p = picture(i.clone()).size(34.0, 34.0);
                p.kind = Kind::Picture { image: i.clone(), cover: false, radius: 8.0 };
                p
            }
            None => crate::brand::mark(34.0),
        })
        .child(
            col()
                .fill_w()
                .gap(1.0)
                .child(text(name, 14.5, th.text).weight(650).one_line())
                .child(text(under, 12.0, th.text2).one_line()),
        );
    let governed = cx.m.policies.any();
    col()
        .w(232.0)
        .fill_h()
        .pad_ltrb(12.0, 0.0, 12.0, 14.0)
        .gap(3.0)
        .child(brand)
        .child(col().h(8.0))
        .child(item(Page::Capture, Icon::Scan, T::NavCapture))
        .child(item(Page::Recent, Icon::Images, T::NavRecent))
        .child(item(Page::Hotkeys, Icon::Keyboard, T::NavHotkeys))
        .child(item(Page::Preferences, Icon::SlidersHorizontal, T::NavPreferences))
        .child_if(!s.hide_update_settings, || item(Page::Updates, Icon::RefreshCw, T::NavUpdates))
        .child(item(Page::Organization, Icon::ShieldCheck, T::NavOrganization))
        .child_if(!s.hide_about_section, || item(Page::About, Icon::Info, T::NavAbout))
        .child(spacer())
        .child_opt(update_pill(cx))
        .child_if(governed, || {
            row()
                .fill_w()
                .pad_xy(12.0, 8.0)
                .gap(8.0)
                .child(icon(Icon::Building2, 15.0, th.text3))
                .child(text(t(T::Managed), 12.0, th.text3).fill_w())
        })
        .child(
            row()
                .fill_w()
                .gap(6.0)
                .pad_ltrb(4.0, 6.0, 0.0, 0.0)
                .child(icon_button(th, if th.dark { Icon::Sun } else { Icon::Moon }, t(T::ThemeToggle), Msg::Theme))
                .child_if(!s.custom_support_url.is_empty(), || {
                    let label = if s.custom_support_label.is_empty() { "?" } else { &s.custom_support_label };
                    link(th, label, Some(Icon::ExternalLink), Msg::Do(Cmd::Link(s.custom_support_url.clone())))
                })
                .child(spacer())
                .child(text(format!("v{}", crate::model::VERSION), 12.0, th.text3).pad_xy(8.0, 0.0)),
        )
}

fn update_pill(cx: &Cx) -> Option<Node<Msg>> {
    use crate::model::UpdateStatus::*;
    let th = cx.t;
    if cx.s().hide_update_settings {
        return None;
    }
    let label = match &cx.m.update {
        Available(v) => tf(T::UpdateReady, &[("v", v)]),
        Downloading(v, _) | Installing(v) => tf(T::UpdateInstalling, &[("v", v)]),
        _ => return None,
    };
    Some(
        row()
            .fill_w()
            .min_h(38.0)
            .pad_xy(12.0, 8.0)
            .gap(10.0)
            .radius(10.0)
            .bg(th.accent_soft)
            .border(1.0, th.accent_line)
            .bg_states(th.accent_soft.fade(1.5), th.accent_soft)
            .child(icon(Icon::Sparkles, 16.0, th.accent_text))
            .child(text(label, 12.5, th.text).weight(600).fill_w())
            .on_click(Msg::Go(Page::Updates))
            .role(Role::Button),
    )
}

fn notice(th: &Theme, s: &str, ok: bool) -> Node<Msg> {
    let (ic, c) = if ok { (Icon::CircleCheck, th.success) } else { (Icon::CircleAlert, th.danger) };
    row()
        .key("notice")
        .pad_xy(16.0, 11.0)
        .gap(10.0)
        .max_w(520.0)
        .bg(th.raised)
        .border(1.0, th.line_strong)
        .radius(12.0)
        .shadow(th.shadow_big)
        .enter(14.0)
        .child(icon(ic, 17.0, c))
        .child(text(s, 13.5, th.text).weight(550))
        .place(0.5, 1.0)
        .offset(116.0, -22.0)
}
