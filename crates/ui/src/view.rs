//! Contract between a window and what it shows. The same view runs in a real window and in the headless stage.

use std::path::PathBuf;
use std::rc::Rc;

use windows::Win32::Foundation::HWND;

use crate::geom::{Rect, Size};
use crate::node::{Chord, Id, Node, id};
use crate::theme::Theme;

/// What a view may need to know about the window it lives in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Info {
    pub size: Size,
    pub scale: f32,
    /// A system material (Mica) is visible behind transparent pixels.
    pub mica: bool,
    pub maximized: bool,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The window became visible for the first time.
    Shown,
    /// Key not used by the focused control.
    Key {
        chord: Chord,
        repeat: bool,
    },
    KeyUp(u16),
    /// Typed text that no field used.
    Text(String),
    /// The person asked to close the window. Without an answer from the view, it closes.
    Close,
    Active(bool),
    Timer(u32),
    /// Windows changed its theme, accent, contrast or animation settings.
    SystemLook,
    Files(Vec<PathBuf>),
    /// Mouse capture was taken away in the middle of a drag.
    CaptureLost,
    Resized,
}

pub trait View: 'static {
    type Msg: Clone + 'static;

    fn theme(&self) -> Rc<Theme>;
    fn view(&mut self, info: &Info) -> Node<Self::Msg>;
    fn update(&mut self, msg: Self::Msg, host: &mut Host);
    /// Where the text being typed appears, when the view edits text by itself. Input methods need it.
    fn caret(&self) -> Option<Rect> {
        None
    }
    /// Returns true when the event was used.
    fn event(&mut self, _ev: Event, _host: &mut Host) -> bool {
        false
    }
}

pub(crate) enum Effect {
    Close,
    Timer(u32, u32),
    KillTimer(u32),
    Focus(Option<Id>),
    SelectAll(Id),
    ScrollTop(Id),
    Reveal(Id),
    Scale(f32),
    Run(Box<dyn FnOnce(HWND)>),
}

/// Requests a view makes to its window. They run after the view returns.
pub struct Host {
    pub hwnd: HWND,
    pub size: Size,
    pub scale: f32,
    pub(crate) fx: Vec<Effect>,
}

impl Host {
    pub(crate) fn new(hwnd: HWND, size: Size, scale: f32) -> Host {
        Host { hwnd, size, scale, fx: Vec::new() }
    }

    pub fn close(&mut self) {
        self.fx.push(Effect::Close);
    }
    /// Sends [`Event::Timer`] every `ms` milliseconds until [`Host::kill_timer`].
    pub fn timer(&mut self, timer: u32, ms: u32) {
        self.fx.push(Effect::Timer(timer, ms));
    }
    pub fn kill_timer(&mut self, timer: u32) {
        self.fx.push(Effect::KillTimer(timer));
    }
    pub fn focus(&mut self, key: &str) {
        self.fx.push(Effect::Focus(Some(id(key))));
    }
    pub fn unfocus(&mut self) {
        self.fx.push(Effect::Focus(None));
    }
    pub fn select_all(&mut self, key: &str) {
        self.fx.push(Effect::SelectAll(id(key)));
    }
    pub fn scroll_top(&mut self, key: &str) {
        self.fx.push(Effect::ScrollTop(id(key)));
    }
    pub fn reveal(&mut self, key: &str) {
        self.fx.push(Effect::Reveal(id(key)));
    }
    /// Uses this scale instead of the one of the window (overlay that spans monitors).
    pub fn set_scale(&mut self, scale: f32) {
        self.fx.push(Effect::Scale(scale));
    }
    /// Runs code that may open dialogs or send window messages.
    pub fn run(&mut self, f: impl FnOnce(HWND) + 'static) {
        self.fx.push(Effect::Run(Box::new(f)));
    }
}
