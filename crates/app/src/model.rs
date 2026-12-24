//! State shared by the windows. Everything here lives on the interface thread.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use atlas_core::chosen;
use atlas_core::files::StandIn;
use atlas_core::policy::Policies;
use atlas_core::settings::{Action, Mode, Settings, ThemeMode, factory};
use atlas_core::state::State;
use atlas_core::time::Date;
use atlas_ui::{Color, Image, Pixels, Theme};

use crate::hub::Page;
use crate::markup::{Markup, Tool};
use crate::render::Document;
use crate::style::Style;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The same, to compare and to write down. The compiler puts a short text that it knows inside the instructions, and the
/// tests of the update, which give this program another number, only find it as a text.
pub fn version() -> &'static str {
    std::hint::black_box(VERSION)
}

/// Request from a window to the application.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// The preferences in the model changed: save and apply them.
    Apply,
    Capture(Mode),
    CaptureDefault,
    CaptureDelayed,
    RepeatLast,
    ScreenText,
    PickColor,
    PasteToEditor,
    Shot(u64, ShotCmd),
    ClearShots,
    OpenFolder,
    ChooseFolder,
    ChooseLogo,
    Link(String),
    CheckUpdates,
    InstallUpdate,
    TestKeys(bool),
    CopyReport,
    InstallHere,
    ResetAll,
    /// Opens the main window.
    Open(Page),
    /// The same as pressing its shortcut.
    Act(Action),
    Exit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotCmd {
    Edit,
    Copy,
    Text,
    Pin,
    Save,
    Remove,
    Drag,
    ShowInFolder,
}

impl ShotCmd {
    /// The company may have forbidden it. The buttons ask here if they show, and whoever does the work asks again.
    pub fn is_allowed(self, s: &Settings) -> bool {
        match self {
            // To drag is to make a file.
            ShotCmd::Save | ShotCmd::Drag | ShotCmd::ShowInFolder => !s.disable_save_to_disk,
            ShotCmd::Text => !s.disable_ocr,
            ShotCmd::Pin => !s.disable_pin_to_screen,
            ShotCmd::Edit | ShotCmd::Copy | ShotCmd::Remove => true,
        }
    }
}

/// How a capture ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Copy,
    Save,
    SaveAndCopy,
    Pin,
    Edit,
    /// Copy the text in it.
    Text,
}

/// What came out of the capture overlay.
#[derive(Clone, Debug)]
pub struct Taken {
    pub doc: Document,
    pub mode: Mode,
    pub act: Act,
    /// File chosen by the person. Otherwise the name is automatic.
    pub path: Option<PathBuf>,
    pub framed: bool,
}

/// Instead of the number of a window: the answer goes to the card in the corner of the screen.
pub const BY_CARD: u64 = u64::MAX;

/// Work with pictures that a window hands over to the application.
#[derive(Clone, Debug)]
pub enum Ask {
    /// The overlay is gone. Nothing means that the person gave up.
    Captured(Option<Box<Taken>>),
    /// The overlay is gone because Windows took the screen, with something drawn that nobody has finished.
    Interrupted(Box<Taken>),
    /// Reads the text (or the codes) of a picture and answers to the window with that number, or with [`BY_CARD`].
    Read { codes: bool, doc: Document, window: u64 },
    /// A picture edited in window `window` is ready to be copied, saved or pinned. `bare` is the same one without the
    /// watermark, when it has one.
    Edited { window: u64, act: Act, px: Pixels, bare: Option<Pixels>, path: Option<PathBuf> },
}

/// Finished capture kept for the session.
#[derive(Clone)]
pub struct Shot {
    pub id: u64,
    pub thumb: Image,
    pub size: (u32, u32),
    pub at: Date,
    pub mode: Mode,
    pub path: Option<PathBuf>,
    /// Pixels per DIP of the monitor it came from.
    pub unit: f32,
    /// Full picture, compressed: a 4K capture takes about 33 MB when it is not.
    pub png: Arc<Vec<u8>>,
    /// The same without the watermark, when it has one.
    pub bare: Option<Arc<Vec<u8>>>,
}

impl Shot {
    /// What is edited or read again. The watermark goes on last, over whatever is drawn, and only once.
    pub fn clean(&self) -> Arc<Vec<u8>> {
        self.bare.as_ref().unwrap_or(&self.png).clone()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Downloading(String, f32),
    /// Windows is installing something else. This program stays open until it is its turn.
    Waiting(String),
    Installing(String),
    /// The file of the program is already the new one, which opens when nobody is using this one.
    InPlace(String),
    /// The installer should have closed this program by now.
    Delayed(String),
    /// Installed, but another program was reading this one: it is replaced when Windows starts again.
    AfterRestart(String),
    CheckFailed(String),
    InstallFailed(String, String),
}

/// How this copy of the program got here, which decides how it is updated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Installed {
    /// MSI in Program Files.
    Machine,
    /// Installed for one person.
    User,
    #[default]
    Portable,
}

/// The files that are out of reach, and what stands in for each of them. Nobody writes one before reading it, and then
/// what happened here goes on top of what it has.
#[derive(Default)]
pub struct Away {
    pub settings: Option<StandIn<Settings>>,
    pub state: Option<StandIn<State>>,
}

#[derive(Default)]
pub struct Model {
    /// Choices of the person, as saved.
    pub user: Settings,
    pub policies: Policies,
    /// Choices with the policies on top. This is what the application obeys.
    pub now: Settings,
    pub state: State,
    pub away: Away,
    pub shots: Vec<Shot>,
    pub update: UpdateStatus,
    /// This copy can only be updated with the permission of an administrator.
    pub needs_admin: bool,
    pub installed: Installed,
    pub system_dark: bool,
    pub contrast: Option<Rc<Theme>>,
    /// Shortcuts that another program had already registered.
    pub taken: Vec<Action>,
    /// Last key seen by the key tester, while it is running.
    pub key_test: Option<Option<String>>,
    pub logo: Option<Image>,
    pub queue: Vec<Cmd>,
    pub asks: Vec<Ask>,
    /// Wakes the application after a command is queued. Absent in tests.
    pub wake: Option<Box<dyn Fn()>>,
}

impl Model {
    /// These files are out of reach, and what is here only stands in for them.
    pub fn stand_in(&mut self, settings: bool, state: bool) {
        self.away = Away {
            settings: settings.then(|| StandIn::new(&self.user)),
            state: state.then(|| StandIn::new(&self.state)),
        };
    }

    /// The settings that were out of reach can be read again.
    pub fn found_settings(&mut self, file: &Settings) {
        if let Some(here) = self.away.settings.take() {
            self.user = here.onto(file, &self.user);
            self.note_what_was_chosen(file.clone());
        }
    }

    pub fn found_state(&mut self, file: &State) {
        if let Some(here) = self.away.state.take() {
            self.state = file.with(&here, &self.state);
            if self.away.settings.is_none() && file.may_have_orders() {
                self.user = self.policies.without_orders(&self.user, &self.state.chosen);
            }
        }
    }

    /// Whether there is something here for the files that are out of reach.
    pub fn has_news(&self) -> (bool, bool) {
        let settings = self.away.settings.as_ref().is_some_and(|here| here.has_news(&self.user));
        (settings, self.away.state.as_ref().is_some_and(|here| here.has_news(&self.state)))
    }

    /// From here on, what the person changes is written down. Says whether there is something to save.
    pub fn note_choices(&mut self, first_run: bool) -> bool {
        let known = self.state.chosen.is_complete();
        if first_run {
            self.decide_state(|s| s.chosen.begin());
        } else {
            self.note_what_was_chosen(self.user.clone());
        }
        first_run || !known
    }

    /// Nobody did it until 2.0.1, so whatever is not as it came counts as chosen. Here it comes with the initial values of
    /// the company, and what it required in the first run is in the file too: it is taken out, because the day when the
    /// policy goes nobody would know why it is there.
    fn note_what_was_chosen(&mut self, file: Settings) {
        let (mixed, apart) = (self.policies.came(&file), self.policies.seed(&factory()));
        // A record that is out of reach may say that the person chose the same as the company.
        if self.away.state.is_none() && self.state.may_have_orders() {
            self.user = self.policies.without_orders(&self.user, &self.state.chosen);
        }
        self.decide_state(move |s| {
            let came = if s.may_have_orders() { &mixed } else { &apart };
            s.chosen.complete(&file, came);
        });
    }

    /// The person decides something, and it is decided again on top of the file when it can be read.
    fn decide(&mut self, f: impl Fn(&mut Settings) + 'static) {
        f(&mut self.user);
        if let Some(here) = &mut self.away.settings {
            here.decide(f);
        }
    }

    /// The same, for what the program remembers.
    fn decide_state(&mut self, f: impl Fn(&mut State) + 'static) {
        f(&mut self.state);
        if let Some(here) = &mut self.away.state {
            here.decide(f);
        }
    }
}

#[derive(Clone)]
pub struct Shared(pub Rc<RefCell<Model>>);

impl Shared {
    pub fn new(m: Model) -> Shared {
        let s = Shared(Rc::new(RefCell::new(m)));
        s.resolve();
        s
    }

    pub fn get(&self) -> std::cell::Ref<'_, Model> {
        self.0.borrow()
    }

    pub fn edit(&self) -> std::cell::RefMut<'_, Model> {
        self.0.borrow_mut()
    }

    pub fn send(&self, c: Cmd) {
        let mut m = self.0.borrow_mut();
        m.queue.push(c);
        if let Some(w) = &m.wake {
            w();
        }
    }

    pub fn ask(&self, a: Ask) {
        let mut m = self.0.borrow_mut();
        m.asks.push(a);
        if let Some(w) = &m.wake {
            w();
        }
    }

    /// Recomputes the settings in force.
    pub fn resolve(&self) {
        let mut m = self.0.borrow_mut();
        m.user.normalize();
        m.now = m.policies.resolve_for(&m.user, &m.state.chosen);
        crate::strings::set_language(m.now.language);
    }

    /// Changes one preference of the person, unless a policy decides it.
    pub fn set(&self, name: &str, f: impl Fn(&mut Settings) + 'static) {
        let thickness = || self.get().user.stroke_thickness;
        let before = thickness();
        self.change(name, f);
        // It is for every tool.
        if thickness() != before {
            self.edit().decide_state(|s| s.marks.forget_sizes());
        }
    }

    fn change(&self, name: &str, f: impl Fn(&mut Settings) + 'static) {
        {
            let mut m = self.0.borrow_mut();
            if m.policies.locks(name) {
                return;
            }
            let names = chosen::touched(&m.user, &m.now, &f);
            m.decide_state(move |s| s.chosen.add(names.clone()));
            m.decide(f);
        }
        self.resolve();
        self.send(Cmd::Apply);
    }

    /// As in a new installation, with what the company suggests. What Windows had before Atlas is not a preference.
    pub fn reset(&self) {
        {
            let mut m = self.0.borrow_mut();
            m.decide(|s| {
                let previous = s.previous_windows_snipping_setting;
                *s = Settings { previous_windows_snipping_setting: previous, ..factory() };
            });
            // The tools of the capture also begin as they came.
            m.decide_state(|s| {
                (s.marks, s.last_tool) = Default::default();
                s.chosen.begin();
            });
        }
        self.resolve();
    }

    /// The next capture starts with the tool and the style of this one. What is a preference changes there, unless a policy
    /// decides it.
    pub fn remember(&self, m: &mut Markup) {
        let was = std::mem::replace(&mut m.shared, m.style);
        let (others, last) = (self.get().style(), self.get().last_tool());
        let now = m.style.changed(was, others);
        let tool = (m.tool != last).then(|| format!("{:?}", m.tool));
        if now == others && tool.is_none() {
            return;
        }
        let (color, line, effect) =
            (|s: Style| s.color(Tool::Pen), |s: Style| s.size(Tool::Pen), |s: Style| s.size(Tool::Blur));
        if color(now) != color(others) {
            self.change("DefaultStrokeColor", move |s| s.stroke_color = color(now).to_hex());
        }
        if line(now) != line(others) {
            self.change("DefaultStrokeThickness", move |s| s.stroke_thickness = line(now).into());
        }
        if effect(now) != effect(others) {
            self.change("BlurStrength", move |s| s.blur_strength = effect(now) as i32);
        }
        self.edit().decide_state(move |s| {
            if let Some(tool) = &tool {
                s.last_tool.clone_from(tool);
            }
            now.leave(others, &mut s.marks);
        });
        self.send(Cmd::Apply);
    }

    pub fn theme(&self) -> Rc<Theme> {
        self.get().theme()
    }
}

impl Model {
    pub fn last_tool(&self) -> Tool {
        Tool::from_name(&self.state.last_tool).unwrap_or(Tool::Select)
    }

    /// How the marks of the next capture begin. A thickness that the company decided is the one of every tool.
    pub fn style(&self) -> Style {
        let mut last = self.state.marks.clone();
        if self.policies.locks("DefaultStrokeThickness") {
            last.forget_sizes();
        }
        Style::new(&self.now, &last)
    }

    pub fn dark(&self) -> bool {
        match self.now.theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => self.system_dark,
        }
    }

    pub fn accent(&self) -> Color {
        Color::parse_hex(&self.now.accent_color).unwrap_or(Color::rgb(0x4F6BF6))
    }

    pub fn theme(&self) -> Rc<Theme> {
        match &self.contrast {
            Some(t) => t.clone(),
            None => Rc::new(Theme::new(self.dark(), self.accent())),
        }
    }
}
