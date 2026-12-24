//! Main window.

mod about;
mod capture;
mod hotkeys;
mod organization;
mod preferences;
mod recent;
mod updates;

use std::rc::Rc;

use atlas_core::settings::{Action, Language, Settings};
use atlas_ui::node::{Dir, Kind};
use atlas_ui::*;

use crate::model::{Cmd, Model, Shared};
use crate::strings::{T, native_name, t, tf};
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

pub use capture::{mode_action, spoken};
pub use preferences::{ACCENTS, STROKES};

type Change = Rc<dyn Fn(&mut Settings)>;

/// Capture modes and their names, in the order they are shown.
pub fn mode_list() -> [(atlas_core::settings::Mode, T); 6] {
    capture::MODES.map(|x| (x.0, x.1))
}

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
    /// Something the application finished.
    Notice(String, bool),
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
const SIDEBAR: f32 = 232.0;
/// Space on each side of the pages.
const MARGIN: f32 = 36.0;
/// Smallest main window.
pub const MIN_SIZE: Size = Size { w: 860.0, h: 560.0 };

impl Hub {
    pub fn new(shared: Shared) -> Hub {
        Hub { shared, page: Page::Capture, tab: Tab::Capture, confirm_reset: false, refused: None, notice: None }
    }

    /// Short message at the bottom of the window.
    pub fn notify(&mut self, s: impl Into<String>, ok: bool, host: &mut Host) {
        let s = s.into();
        host.timer(NOTICE, reading_time(&s));
        self.notice = Some((s, ok));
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

    /// These are not the choices of the person. What changes many of them at once waits: it would throw away what nobody has
    /// seen yet.
    fn is_away(&self) -> bool {
        self.m.away.settings.is_some()
    }

    /// Width of the pages.
    fn room(&self) -> f32 {
        let side = if self.m.policies.kiosk() { 0.0 } else { SIDEBAR };
        (self.size.w - side - 2.0 * MARGIN).min(980.0)
    }

    /// Locks a control when a policy decides one of its settings.
    fn guard(&self, names: &[&str], control: Node<Msg>) -> Node<Msg> {
        if names.iter().any(|n| self.m.policies.locks(n)) { managed(self.t, t(T::Managed), control) } else { control }
    }

    fn row(&self, name: &str, ic: Icon, title: T, about: &str, control: Node<Msg>) -> Node<Msg> {
        setting(self.t, ic, t(title), about, self.guard(&[name], control))
    }

    fn switch(
        &self,
        name: &'static str,
        ic: Icon,
        title: T,
        about: T,
        on: bool,
        f: fn(&mut Settings, bool),
    ) -> Node<Msg> {
        if self.m.policies.locks(name) {
            let toggle = Node::new(Kind::Toggle { on, look: toggle_look(self.t) });
            return setting(self.t, ic, t(title), t(about), managed(self.t, t(T::Managed), toggle));
        }
        switch(self.t, ic, t(title), t(about), on, set(name, move |s| f(s, !on)))
    }

    /// Drop-down for a setting with a fixed list of values. The line it is in locks it.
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
        select(self.t, list.collect(), selected)
    }
}

/// The languages, for the side bar and for the preferences.
fn languages(s: &Settings) -> (Vec<(String, Msg)>, usize) {
    let all = [
        (Language::Auto, t(T::LanguageAuto)),
        (Language::Pt, "Português (Brasil)"),
        (Language::Es, "Español"),
        (Language::En, "English"),
    ];
    let list = all.iter().map(|(l, name)| {
        let l = *l;
        ((*name).to_owned(), set("AppLanguage", move |s| s.language = l))
    });
    (list.collect(), all.iter().position(|x| x.0 == s.language).unwrap_or(0))
}

fn theme_button(cx: &Cx) -> Node<Msg> {
    let locked = cx.m.policies.locks("AppThemeMode");
    let light = if cx.t.dark { Icon::Sun } else { Icon::Moon };
    icon_button(cx.t, if locked { Icon::Lock } else { light }, t(T::ThemeToggle), Msg::Theme)
        .tip(t(if locked { T::Managed } else { T::ThemeToggle }))
        .disabled(locked)
}

/// Always in sight: whoever does not understand the language of the window does not look for it in the preferences.
fn language_button(cx: &Cx) -> Node<Msg> {
    let th = cx.t;
    let locked = cx.m.policies.locks("AppLanguage");
    let (options, selected) = languages(cx.s());
    let mut n = Node::new(Kind::Select { options, selected, look: select_look(th) });
    n.style.dir = Dir::Row;
    n.key("language")
        .h(32.0)
        .pad_xy(8.0, 0.0)
        .gap(7.0)
        .radius(8.0)
        .bg_states(th.text.with_alpha(0.08), th.text.with_alpha(0.13))
        .child(icon(if locked { Icon::Lock } else { Icon::Languages }, 16.0, th.text2).hover_color(th.text))
        .child(text(native_name(cx.s().language), 13.0, th.text2).weight(500).one_line().hover_color(th.text))
        .child_if(!locked, || icon(Icon::ChevronDown, 12.0, th.text3))
        .tip(t(if locked { T::Managed } else { T::LanguageTip }))
        .label(t(T::LanguageTip))
        .disabled(locked)
}

fn page_head<M>(t: &Theme, title: &str, about: &str) -> Node<M> {
    col().gap(6.0).child(h1(t, title)).child_if(!about.is_empty(), || body(t, about))
}

/// What the page shows is not what the person chose, and it says so.
fn away(cx: &Cx) -> Option<Node<Msg>> {
    cx.is_away().then(|| warning(cx.t, t(T::AwayTitle), t(T::AwayText)))
}

/// Something to know before reading the rest of the page.
fn warning(th: &Theme, title: &str, about: &str) -> Node<Msg> {
    let words = col().fill_w().gap(2.0).child(text(title, 14.0, th.text).weight(550)).child(small(th, about));
    let line = row().fill_w().gap(14.0).child(icon(Icon::CircleAlert, 20.0, th.warning)).child(words);
    card(th).fill_w().pad_xy(18.0, 14.0).child(line)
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
            col()
                .fill_w()
                .pad_ltrb(MARGIN, 6.0, MARGIN, 40.0)
                .cross(if kiosk { Cross::Center } else { Cross::Start })
                .child(col().w(cx.room()).key(&format!("content-{page:?}-{:?}", self.tab)).enter(10.0).child(content)),
        );
        let main = col().fill().child(caption(&th, info, kiosk.then(|| brand(&cx, 26.0)))).child(body);
        let root = row()
            .fill()
            .cross(Cross::Stretch)
            .bg(if info.mica { th.bg_tint } else { th.bg })
            .child_if(!kiosk, || sidebar(&cx, page))
            .child(main);
        let mut layers = stack().fill().child(root);
        if let Some((s, ok)) = &self.notice {
            layers = layers.child(toast(&th, s, *ok).place(0.5, 1.0).offset(116.0, -22.0));
        }
        if self.confirm_reset {
            layers = layers.child(dialog(
                &th,
                t(T::ResetConfirm),
                t(T::ResetConfirmText),
                vec![
                    secondary(&th, t(T::Cancel), None, Msg::CloseDialog),
                    danger(&th, t(T::RestoreAction), None, Msg::Reset),
                ],
            ));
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
            Msg::Set(name, f) => self.shared.set(name, move |s| f(s)),
            Msg::Draft(..) => {}
            Msg::Hotkey(a, v) => {
                let b = atlas_core::hotkey::Binding::parse(&v);
                if b.is_some_and(|b| !b.is_safe()) {
                    self.refused = Some((a, T::HkUnsafe));
                } else {
                    self.refused = None;
                    self.shared.set(a.policy(), move |s| s.set_hotkey(a, &v));
                    host.unfocus();
                }
            }
            Msg::Theme => {
                use atlas_core::settings::ThemeMode;
                let dark = self.shared.get().dark();
                let next = if dark { ThemeMode::Light } else { ThemeMode::Dark };
                self.shared.set("AppThemeMode", move |s| s.theme_mode = next);
            }
            Msg::AskReset => self.confirm_reset = true,
            Msg::Reset => {
                self.confirm_reset = false;
                self.shared.send(Cmd::ResetAll);
            }
            Msg::CloseDialog => self.confirm_reset = false,
            Msg::Notice(s, ok) => self.notify(s, ok, host),
            Msg::Minimize => host.run(window::minimize),
            Msg::Maximize => host.run(window::toggle_maximize),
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
fn caption(th: &Theme, info: &Info, brand: Option<Node<Msg>>) -> Node<Msg> {
    row()
        .fill_w()
        .h(if brand.is_some() { 60.0 } else { 44.0 })
        .caption()
        .cross(Cross::Start)
        .child_opt(brand.map(|b| b.w(300.0).pad_ltrb(20.0, 14.0, 0.0, 0.0)))
        .child(spacer())
        .child(window_buttons(th, info.maximized, [Msg::Minimize, Msg::Maximize, Msg::Close]))
}

/// Logo and name.
fn brand(cx: &Cx, side: f32) -> Node<Msg> {
    let (th, s) = (cx.t, cx.s());
    let name = if s.company_name.is_empty() { "Atlas ScreenShot" } else { &s.company_name };
    let under = if !s.custom_app_subtitle.is_empty() {
        s.custom_app_subtitle.clone()
    } else if !s.company_name.is_empty() {
        "Atlas ScreenShot".into()
    } else {
        "Jornada 365".into()
    };
    row()
        .gap(12.0)
        .child(match &cx.m.logo {
            Some(i) => {
                let mut p = picture(i.clone()).size(side, side);
                p.kind = Kind::Picture { image: i.clone(), cover: false, radius: 8.0 };
                p
            }
            None => crate::brand::mark(side),
        })
        .child(
            col()
                .fill_w()
                .gap(1.0)
                .child(text(name, 14.5, th.text).weight(650).one_line())
                .child(text(under, 12.0, th.text2).one_line()),
        )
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
            .child(icon(ic, 18.0, if on { th.accent_text } else { th.text2 }).hover_color(if on {
                th.accent_text
            } else {
                th.text
            }))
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
    let brand = brand(cx, 34.0).fill_w().h(72.0).pad_ltrb(12.0, 14.0, 8.0, 0.0).caption();
    let governed = cx.m.policies.any();
    col()
        .w(SIDEBAR)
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
        .child_if(!s.custom_support_url.is_empty(), || {
            let label = if s.custom_support_label.is_empty() { t(T::Support) } else { &s.custom_support_label };
            row()
                .key("support")
                .fill_w()
                .h(38.0)
                .pad_xy(12.0, 0.0)
                .gap(12.0)
                .radius(10.0)
                .bg_states(th.text.with_alpha(0.06), th.text.with_alpha(0.1))
                .child(icon(Icon::LifeBuoy, 18.0, th.text2).hover_color(th.text))
                .child(text(label, 14.0, th.text2).weight(500).hover_color(th.text).one_line().fill_w())
                .child(icon(Icon::ExternalLink, 14.0, th.text3))
                .on_click(Msg::Do(Cmd::Link(s.custom_support_url.clone())))
                .role(Role::Button)
                .label(label)
        })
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
                .gap(2.0)
                .pad_ltrb(4.0, 6.0, 0.0, 0.0)
                .child(theme_button(cx))
                .child(language_button(cx))
                .child(spacer())
                .child(text(format!("v{}", crate::model::VERSION), 12.0, th.text3).one_line().pad_xy(4.0, 0.0)),
        )
}

fn update_pill(cx: &Cx) -> Option<Node<Msg>> {
    use crate::model::UpdateStatus::*;
    let th = cx.t;
    if cx.s().hide_update_settings {
        return None;
    }
    let label = match &cx.m.update {
        Available(_) if crate::updater::is_forbidden(cx.m) => return None,
        Available(v) => tf(T::UpdateReady, &[("v", v)]),
        InPlace(v) => tf(T::UpdateInPlace, &[("v", v)]),
        Waiting(v) => tf(T::UpdateWaiting, &[("v", v)]),
        AfterRestart(v) => tf(T::UpdateAfterRestart, &[("v", v)]),
        Downloading(v, _) | Installing(v) | Delayed(v) => tf(T::UpdateInstalling, &[("v", v)]),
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
