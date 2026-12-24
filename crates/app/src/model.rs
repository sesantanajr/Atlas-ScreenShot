//! State shared by the windows. Everything here lives on the interface thread.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use atlas_core::policy::Policies;
use atlas_core::settings::{Action, Mode, Settings, ThemeMode};
use atlas_core::state::State;
use atlas_core::time::Date;
use atlas_ui::{Color, Image, Pixels, Theme};

use crate::hub::Page;
use crate::markup::{Markup, Tool};
use crate::render::Document;
use crate::style::Style;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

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
    /// A picture edited in window `window` is ready to be copied, saved or pinned.
    Edited { window: u64, act: Act, px: Pixels, path: Option<PathBuf> },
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
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Downloading(String, f32),
    Installing(String),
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

#[derive(Default)]
pub struct Model {
    /// Choices of the person, as saved.
    pub user: Settings,
    pub policies: Policies,
    /// Choices with the policies on top. This is what the application obeys.
    pub now: Settings,
    pub state: State,
    pub shots: Vec<Shot>,
    pub update: UpdateStatus,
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
        m.now = m.policies.resolve(&m.user);
        crate::strings::set_language(m.now.language);
    }

    /// Changes one preference of the person, unless a policy decides it.
    pub fn set(&self, name: &str, f: impl FnOnce(&mut Settings)) {
        {
            let mut m = self.0.borrow_mut();
            if m.policies.locks(name) {
                return;
            }
            let before = m.user.stroke_thickness;
            f(&mut m.user);
            // It is for every tool. What a capture changed in one of them is written after this.
            if m.user.stroke_thickness != before {
                m.state.marks.forget_sizes();
            }
        }
        self.resolve();
        self.send(Cmd::Apply);
    }

    /// As in a new installation. What Windows had before Atlas is not a preference.
    pub fn reset(&self) {
        {
            let mut m = self.0.borrow_mut();
            let previous = m.user.previous_windows_snipping_setting;
            m.user = atlas_core::settings::factory();
            m.user.previous_windows_snipping_setting = previous;
            // The tools of the capture also begin as they came.
            m.state.marks = Default::default();
            m.state.last_tool.clear();
        }
        self.resolve();
    }

    /// The next capture starts with the tool and the style of this one. What is a preference changes there, unless a policy
    /// decides it.
    pub fn remember(&self, m: &mut Markup) {
        let (tool, was) = (format!("{:?}", m.tool), std::mem::replace(&mut m.shared, m.style));
        let others = self.get().style();
        let now = m.style.changed(was, others);
        if now == others && self.get().state.last_tool == tool {
            return;
        }
        let (color, line, effect) =
            (|s: Style| s.color(Tool::Pen), |s: Style| s.size(Tool::Pen), |s: Style| s.size(Tool::Blur));
        if color(now) != color(others) {
            self.set("DefaultStrokeColor", |s| s.stroke_color = color(now).to_hex());
        }
        if line(now) != line(others) {
            self.set("DefaultStrokeThickness", |s| s.stroke_thickness = line(now).into());
        }
        if effect(now) != effect(others) {
            self.set("BlurStrength", |s| s.blur_strength = effect(now) as i32);
        }
        {
            let mut x = self.edit();
            x.state.last_tool = tool;
            x.state.marks = now.marks();
        }
        self.send(Cmd::Apply);
    }

    pub fn theme(&self) -> Rc<Theme> {
        self.get().theme()
    }
}

impl Model {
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
