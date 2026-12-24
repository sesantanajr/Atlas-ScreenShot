//! The application: owns the windows, the icon and the shortcuts, and carries out what they ask for. Everything here
//! runs on the interface thread; slow work goes to `jobs` and comes back as a note.

mod shots;
mod updates;

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use atlas_core::chosen::Chosen;
use atlas_core::policy::Policies;
use atlas_core::reg::{self, Root};
use atlas_core::settings::{self, Action, Mode, Settings, TrayClick};
use atlas_core::state::{self, ONE, State};
use atlas_core::{log, paths};
use atlas_ui::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DwmFlush, DwmSetWindowAttribute};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

use crate::card::{Card, Content};
use crate::cli::Start;
use crate::countdown::Countdown;
use crate::editor::Editor;
use crate::flyout::{self, Flyout};
use crate::hub::{self, Hub, Page};
use crate::instance::{self, Mailbox, Note, Primary, WM_NOTE, sandbox};
use crate::keys::Keys;
use crate::model::*;
use crate::overlay::{Overlay, Purpose};
use crate::pin::Pin;
use crate::strings::{T, t, tf};
use crate::tray::{self, Tray, WM_TRAY};
use crate::{card, cli, guard, install, jobs, keys, output, proc, screen, session, tasks, updater};

/// There are commands in the shared model.
const WM_WAKE: u32 = WM_APP + 3;
/// A window closed: what depended on it goes on.
const WM_SWEEP: u32 = WM_APP + 4;
/// A message of Windows that waited for its turn.
const WM_LATER: u32 = WM_APP + 5;

mod timer {
    pub const SAVE: usize = 1;
    pub const CLICK: usize = 2;
    pub const TRAY: usize = 3;
    pub const KEYS: usize = 4;
    pub const UPDATE: usize = 5;
    pub const IDLE: usize = 6;
    pub const CLEAN: usize = 7;
    pub const TESTER: usize = 8;
    pub const CONFIRM: usize = 9;
    pub const POLICY: usize = 10;
    pub const REST: usize = 11;
    pub const LATE: usize = 12;
    pub const WINDOWS: usize = 13;
}

/// Capture about to happen.
#[derive(Clone, Copy, Debug)]
struct Plan {
    mode: Mode,
    purpose: Purpose,
    delay: u32,
    /// Area of the last capture, in pixels of the virtual screen.
    area: Option<[i32; 4]>,
    from_hub: bool,
}

/// Why the application closes.
enum Leave {
    /// The person chose to.
    Person,
    /// An installer, or another program, asked for it. The captures of the session come back with the application.
    Setup,
    Windows,
}

struct Studio {
    id: u64,
    window: Window<Editor>,
    mode: Mode,
    unit: f32,
}

pub struct App {
    hwnd: HWND,
    shared: Shared,
    mail: Mailbox,
    notes: Receiver<Note>,
    started: Instant,
    keys: RefCell<Keys>,
    tray: RefCell<Tray>,
    companion: RefCell<guard::Companion>,
    /// Settings that are applied, to see what changed.
    applied: RefCell<Settings>,
    unsaved: Cell<bool>,
    /// Times in a row that the files could not be written.
    refusals: Cell<u32>,
    /// Windows opened it, at the sign-in, and nobody has used it.
    by_windows: Cell<bool>,

    hub: RefCell<Option<Window<Hub>>>,
    overlay: RefCell<Option<Window<Overlay>>>,
    overlay_id: Cell<u64>,
    countdown: RefCell<Option<Window<Countdown>>>,
    /// What happens when the countdown closes, and if it goes on.
    after_countdown: RefCell<Option<(Plan, Rc<Cell<bool>>)>>,
    card: RefCell<Option<Window<Card>>>,
    flyout: RefCell<Option<Window<Flyout>>>,
    studios: RefCell<Vec<Studio>>,
    pins: RefCell<Vec<Window<Pin>>>,

    next: Cell<u64>,
    capturing: Cell<bool>,
    hub_hidden: Cell<bool>,
    /// Something of ours has just left the screen and Windows has not drawn it yet.
    unsettled: Cell<bool>,
    last_capture: Cell<Option<Instant>>,
    double_click: Cell<Option<Instant>>,
    key_tries: Cell<u32>,
    tray_checks: Cell<usize>,
    confirm: Cell<Option<u32>>,
    leaving: Cell<bool>,
    /// Until when the program waits, at the end, for a file that is out of reach.
    patience: OnceCell<Instant>,
    give_back_print: Cell<bool>,
    updates: RefCell<updates::Updates>,
}

thread_local! {
    static APP: RefCell<Option<Rc<App>>> = const { RefCell::new(None) };
}

fn app() -> Option<Rc<App>> {
    APP.with_borrow(|a| a.clone())
}

/// Moments, after the start, to check that the icon is there: Explorer may still be opening.
const TRAY_CHECKS: [u32; 4] = [700, 1500, 2800, 6000];

/// What the person chose and what the policies make of it.
struct Choices {
    first_run: bool,
    /// Why these are not the choices of the person.
    unread: Option<String>,
    user: Settings,
    policies: Policies,
    now: Settings,
}

impl Choices {
    fn of(file: settings::Loaded) -> Choices {
        let policies = guard::policies();
        let chosen = guard::chosen(&policies, &file);
        Choices::with(file, policies, chosen)
    }

    fn with(file: settings::Loaded, policies: Policies, chosen: Chosen) -> Choices {
        let user = policies.user(&file);
        let now = policies.resolve_for(&user, &chosen);
        let settings::Loaded { first_run, unread, .. } = file;
        Choices { first_run, unread, user, policies, now }
    }

    /// Windows starts the installed copy for everybody. Whoever does not want it sees nothing.
    fn stays_closed(&self) -> bool {
        let known = self.unread.is_none() || self.policies.locks("StartWithWindows");
        known && !self.now.start_with_windows
    }
}

/// Settings without this file were written by a version that did not have it.
fn dated(s: State, first_run: bool) -> State {
    let version = match s.version.as_str() {
        "" if first_run => version().into(),
        "" => ONE.into(),
        _ => s.version,
    };
    State { version, ..s }
}

/// Opens the application and stays in it until it closes.
pub fn run(start: Start) -> i32 {
    let before = Choices::of(settings::load());
    if start.at_logon && before.stays_closed() {
        return 0;
    }
    // The tests of the update need a version that does not open.
    if cfg!(debug_assertions) && sandbox() && start.confirm.is_some() && std::env::var_os("ATLAS_TEST_BROKEN").is_some()
    {
        return 3;
    }
    // Portable copies up to 1.2.3 open their successor without telling it that they are still closing.
    let after_update = start.after_update
        || (updater::left_by_one(&proc::this_exe()) && state::load().is_none_or(|s| s.version != version()));
    let start = Start { after_update, ..start };
    let patience = if after_update { Duration::from_secs(20) } else { Duration::ZERO };
    let mut tries = 0;
    let mut primary = loop {
        if let Some(p) = Primary::acquire(patience) {
            break p;
        }
        if let Some(code) = talk_to_the_other(&start, &before.now) {
            return code;
        }
        // The other one has just closed, unless what has its name is something else.
        tries += 1;
        if tries == 40 {
            log::write("app", "could not open: another program has something with the name of the open copy");
            return 1;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    // From here on, only this copy writes them. The one that has just closed, or the setup, may have done it meanwhile.
    // One wait is enough for whoever has them.
    let found = Choices::of(if before.unread.is_none() { settings::load() } else { settings::load_now() });
    let remembered = if found.unread.is_none() { state::load() } else { state::load_now() };
    if start.at_logon && found.stays_closed() {
        return 0;
    }
    let Choices { first_run, unread, user, policies, now } = found;
    // Whoever turned the updates off said so in the settings.
    if guard::starts_in_vain() && unread.is_none() && updater::rescue(&now, start.background) {
        return 0;
    }
    // The same for one version only.
    if cfg!(debug_assertions) && sandbox() && std::env::var_os("ATLAS_TEST_BROKEN").is_some_and(|v| v == version()) {
        return 3;
    }

    unsafe {
        let _ = OleInitialize(None);
    }
    watch_for_crashes();
    window::set_shy(sandbox());
    let hwnd = match host_window() {
        Ok(h) => h,
        Err(e) => {
            log::write("app", &format!("the application window could not be created: {e}"));
            return 1;
        }
    };
    let (mail, notes) = Mailbox::new(hwnd);
    primary.listen(mail.clone());
    guard::end_maintenance();
    window::set_window_icons(tray::app_icon(true), tray::app_icon(false));

    let installed = install::kind();
    let away = (unread.is_some(), remembered.is_none());
    if let Some(e) = &unread {
        log::write("settings", &format!("settings.json is out of reach for now: {e}"));
    }
    if away.0 || away.1 {
        wait_for_files(mail.clone(), away.0, away.1);
    }
    let model = Model {
        user,
        policies,
        state: match remembered {
            Some(s) => dated(s, first_run || away.0),
            // Nobody knows what this person has already seen: there is nothing to tell.
            None => State { version: version().into(), welcomed: true, ..State::default() },
        },
        installed,
        system_dark: system_dark(),
        contrast: window::high_contrast().then(|| Rc::new(window::contrast_theme())),
        ..Model::default()
    };
    let shared = Shared::new(model);
    shared.edit().stand_in(away.0, away.1);
    let news = !away.0 && shared.edit().note_choices(first_run);
    shared.resolve();
    let now = shared.get().now.clone();
    let app = Rc::new(App {
        hwnd,
        keys: RefCell::new(Keys::new(hwnd, mail.clone())),
        tray: RefCell::new(Tray::new(hwnd)),
        companion: RefCell::default(),
        applied: RefCell::new(now),
        shared,
        mail,
        notes,
        started: Instant::now(),
        unsaved: Cell::new(news),
        refusals: Cell::new(0),
        by_windows: Cell::new(start.at_logon),
        hub: RefCell::default(),
        overlay: RefCell::default(),
        overlay_id: Cell::new(0),
        countdown: RefCell::default(),
        after_countdown: RefCell::default(),
        card: RefCell::default(),
        flyout: RefCell::default(),
        studios: RefCell::default(),
        pins: RefCell::default(),
        next: Cell::new(1),
        capturing: Cell::new(false),
        hub_hidden: Cell::new(false),
        unsettled: Cell::new(false),
        last_capture: Cell::new(None),
        double_click: Cell::new(None),
        key_tries: Cell::new(0),
        tray_checks: Cell::new(0),
        confirm: Cell::new(start.confirm),
        leaving: Cell::new(false),
        patience: OnceCell::new(),
        give_back_print: Cell::new(true),
        updates: RefCell::default(),
    });
    APP.set(Some(app.clone()));
    app.open(&start);

    let mut msg = MSG::default();
    unsafe {
        while !window::is_ending() && GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    guard::works();

    // Whoever opens the program now waits a moment and gets another copy, instead of one that is closing.
    primary.stop_listening();
    APP.set(None);
    let swap = app.close_down();
    drop(app);
    primary.release();
    unsafe {
        let _ = WTSUnRegisterSessionNotification(hwnd);
        let _ = DestroyWindow(hwnd);
        window::release_gfx();
        OleUninitialize();
    }
    match swap {
        // The previous version waits until the new one says that it works, or comes back.
        Some(s) => !s.hand_over(Duration::from_secs(60)) as i32,
        None => 0,
    }
}

/// Reads the files again until they can be known: a backup is over, or the network of the company is there.
fn wait_for_files(mail: Mailbox, mut settings: bool, mut state: bool) {
    let body = move || {
        let mut first_run = false;
        let mut pause = Duration::from_millis(500);
        while settings || state {
            std::thread::sleep(pause);
            pause = (pause * 2).min(Duration::from_secs(10));
            // They come first: they say whether this person is new.
            if settings {
                let found = settings::load();
                if found.unread.is_some() {
                    continue;
                }
                (settings, first_run) = (false, found.first_run);
                mail.post(Note::Settings(Box::new(guard::policies().user(&found))));
            }
            if state && let Some(s) = state::load() {
                state = false;
                mail.post(Note::State(Box::new(dated(s, first_run))));
            }
        }
    };
    let _ = std::thread::Builder::new().name("atlas-settings".into()).stack_size(256 << 10).spawn(body);
}

/// Another copy is open: it does what was asked for. Nothing when it has just closed and this one can take its place.
fn talk_to_the_other(start: &Start, now: &Settings) -> Option<i32> {
    let command = match start.capture {
        Some(m) => format!("CAPTURE:{}", m.unwrap_or(now.default_capture_mode).as_str()),
        None if start.background => return Some(0),
        None => "ACTIVATE".to_owned(),
    };
    unsafe {
        // Only the program that the person has just opened may put a window in front.
        let _ = AllowSetForegroundWindow(ASFW_ANY);
    }
    // While Windows is starting, the other one can take seconds to be ready to listen.
    let end = Instant::now() + Duration::from_secs(10);
    while Primary::is_running() {
        if instance::send(&command) {
            return Some(0);
        }
        if Instant::now() > end {
            return Some(1);
        }
    }
    None
}

/// Writes down what went wrong and, when it is the interface that stops, opens the application again.
fn watch_for_crashes() {
    let (ui, started) = (std::thread::current().id(), Instant::now());
    std::panic::set_hook(Box::new(move |info| {
        log::write("crash", &info.to_string());
        // One that breaks as soon as it opens would do it for ever.
        if std::thread::current().id() == ui && started.elapsed() > Duration::from_secs(60) && !sandbox() {
            proc::start(&proc::this_exe(), "--background --after-update");
        }
    }));
}

/// Apps in dark mode, in the settings of Windows.
fn system_dark() -> bool {
    const KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
    reg::get(Root::User, KEY, "AppsUseLightTheme").and_then(|v| v.as_int()) == Some(0)
}

/// Invisible window that receives the messages of Windows, the icon and the other threads. It is a normal window, not a
/// message-only one, because those do not hear when Windows closes, the theme changes or Explorer restarts.
fn host_window() -> windows::core::Result<HWND> {
    unsafe {
        let module: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = w!("AtlasScreenShot.Host");
        let wc =
            WNDCLASSW { lpfnWndProc: Some(host_proc), hInstance: module, lpszClassName: class, ..Default::default() };
        RegisterClassW(&wc);
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class,
            w!("Atlas ScreenShot"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module),
            None,
        )?;
        let _ = WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION);
        // Explorer runs without elevation: its messages have to reach an elevated copy too.
        let _ = ChangeWindowMessageFilterEx(h, taskbar_created(), MSGFLT_ALLOW, None);
        let _ = ChangeWindowMessageFilterEx(h, WM_TRAY, MSGFLT_ALLOW, None);
        Ok(h)
    }
}

fn taskbar_created() -> u32 {
    thread_local!(static ID: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    ID.with(|i| *i)
}

/// Windows delivers these directly, even while the application waits for the answer of Explorer or of another window, in
/// the middle of something.
fn comes_unannounced(msg: u32) -> bool {
    matches!(
        msg,
        WM_SETTINGCHANGE
            | WM_THEMECHANGED
            | WM_SYSCOLORCHANGE
            | WM_DISPLAYCHANGE
            | WM_POWERBROADCAST
            | WM_WTSSESSION_CHANGE
            | WM_CLOSE
    ) || msg == taskbar_created()
}

extern "system" fn host_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if comes_unannounced(msg) {
        // They go to the end of the queue. What they point to is only valid now, and nobody here uses it.
        unsafe {
            let _ = PostMessageW(Some(h), WM_LATER, WPARAM(msg as usize), LPARAM(wp.0 as isize));
        }
        // The answer of Windows to WM_CLOSE would be to destroy the window.
        return if msg == WM_CLOSE { LRESULT(0) } else { unsafe { DefWindowProcW(h, msg, wp, lp) } };
    }
    match app().and_then(|a| a.message(msg, wp, lp)) {
        Some(r) => r,
        None => unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
}

impl App {
    fn open(self: &Rc<Self>, start: &Start) {
        let h = self.hwnd.0 as isize;
        self.shared.edit().wake = Some(Box::new(move || unsafe {
            let _ = PostMessageW(Some(HWND(h as _)), WM_WAKE, WPARAM(0), LPARAM(0));
        }));
        window::on_recording(|on| {
            if let Some(a) = app() {
                a.keys.borrow_mut().pause(on);
            }
        });
        let now = self.now();
        self.load_logo();
        self.apply_keys();
        self.apply_print_key();
        self.apply_tray();
        self.protect(&now);
        self.set_timer(timer::TRAY, TRAY_CHECKS[0]);
        self.set_timer(timer::CLEAN, 120_000);
        if self.confirm.get().is_some() {
            self.set_timer(timer::CONFIRM, 1500);
        }
        if !sandbox() {
            self.set_timer(timer::UPDATE, 8_000);
        } else if updater::test_releases().is_some() {
            self.set_timer(timer::UPDATE, 700);
        }
        follow_windows(self.mail.clone());
        {
            let mut m = self.shared.edit();
            m.update = UpdateStatus::Idle;
        }
        let kind = self.shared.get().installed;
        let _ = std::thread::Builder::new().name("atlas-tidy".into()).spawn(move || {
            gfx::with_com(|| install::settle(kind));
            output::clean_drag_folder();
        });
        self.settle_tasks();
        if start.after_update {
            jobs::restore(&self.mail);
            self.set_timer(timer::CLEAN, 15_000);
        } else {
            session::clear();
        }
        if self.unsaved.get() {
            self.save_soon();
        }
        let s = self.now();
        match start.capture {
            Some(m) => self.capture(Plan {
                mode: m.unwrap_or(s.default_capture_mode),
                purpose: Purpose::Capture,
                delay: 0,
                area: None,
                from_hub: false,
            }),
            None if start.opens_window(s.start_minimized_in_tray) => self.open_hub(None),
            None => {}
        }
    }

    fn now(&self) -> Settings {
        self.shared.get().now.clone()
    }

    /// The choices of the person are not known yet. Nothing that lasts is decided with the ones that take their place.
    fn is_unread(&self) -> bool {
        self.shared.get().away.settings.is_some()
    }

    /// It opened at the sign-in without knowing that this person does not want that, and nobody has used it.
    fn is_unwanted(&self) -> bool {
        self.by_windows.get()
            && !self.shared.get().now.start_with_windows
            && self.nothing_open()
            && self.last_capture.get().is_none()
    }

    fn next_id(&self) -> u64 {
        let id = self.next.get();
        self.next.set(id + 1);
        id
    }

    fn set_timer(&self, id: usize, ms: u32) {
        unsafe {
            SetTimer(Some(self.hwnd), id, ms, None);
        }
    }

    fn kill_timer(&self, id: usize) {
        unsafe {
            let _ = KillTimer(Some(self.hwnd), id);
        }
    }

    /// Closing callback for every window: the rest happens when the messages of its destruction are over.
    fn sweeper(&self) -> impl FnOnce() + 'static {
        let h = self.hwnd.0 as isize;
        move || unsafe {
            let _ = PostMessageW(Some(HWND(h as _)), WM_SWEEP, WPARAM(0), LPARAM(0));
        }
    }

    // ---- Messages ------------------------------------------------------------------------------------------------

    fn message(self: &Rc<Self>, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        const DONE: Option<LRESULT> = Some(LRESULT(0));
        match msg {
            WM_NOTE => {
                while let Ok(n) = self.notes.try_recv() {
                    self.note(n);
                }
                DONE
            }
            WM_WAKE => {
                self.drain();
                DONE
            }
            WM_SWEEP => {
                self.sweep();
                DONE
            }
            WM_TRAY => {
                if let Some(c) = tray::click(lp) {
                    self.clicked(c);
                }
                DONE
            }
            WM_HOTKEY => {
                let action = self.keys.borrow().registered(wp.0 as i32);
                if let Some(a) = action {
                    self.pressed(a);
                }
                DONE
            }
            WM_TIMER => {
                self.timer(wp.0);
                DONE
            }
            WM_LATER => {
                self.news(wp.0 as u32, lp.0 as u32);
                DONE
            }
            WM_QUERYENDSESSION => Some(LRESULT(1)),
            WM_ENDSESSION => {
                if wp.0 != 0 {
                    // The process may end as soon as this returns.
                    let setup = lp.0 as u32 & ENDSESSION_CLOSEAPP != 0;
                    self.leave(if setup { Leave::Setup } else { Leave::Windows });
                }
                DONE
            }
            _ => None,
        }
    }

    /// Something changed in Windows. `what` is the first parameter of the message.
    fn news(self: &Rc<Self>, msg: u32, what: u32) {
        match msg {
            WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => self.system_look(),
            // The picture of the desktop no longer matches the monitors.
            WM_DISPLAYCHANGE => self.interrupt_capture(),
            WM_POWERBROADCAST if matches!(what, PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND) => self.awake(),
            WM_WTSSESSION_CHANGE => match what {
                WTS_SESSION_LOCK => self.interrupt_capture(),
                WTS_SESSION_UNLOCK | WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => self.awake(),
                _ => {}
            },
            // Sent by `taskkill` and by installers that look for open programs.
            WM_CLOSE => self.asked_to_quit(),
            m if m == taskbar_created() => {
                self.tray.borrow().ensure();
                self.tray_checks.set(0);
                self.set_timer(timer::TRAY, TRAY_CHECKS[0]);
            }
            _ => {}
        }
    }

    fn note(self: &Rc<Self>, n: Note) {
        match n {
            Note::Quit => self.asked_to_quit(),
            Note::Replaced if self.may_be_closed() && self.asks_about_pictures() => {}
            Note::Replaced => self.asked_to_quit(),
            Note::Activate => self.open_hub(None),
            Note::Capture(mode) => {
                let mode = mode.unwrap_or(self.shared.get().now.default_capture_mode);
                self.capture(Plan { mode, purpose: Purpose::Capture, delay: 0, area: None, from_hub: false });
            }
            Note::GiveBack => {
                if self.is_unread() {
                    self.found(settings::load());
                }
                let known = self.shared.get().user.previous_windows_snipping_setting;
                keys::give_print_key(false, if self.is_unread() { keys::as_in_a_new_windows() } else { known });
                self.shared.edit().user.previous_windows_snipping_setting = None;
                self.unsaved.set(true);
                self.give_back_print.set(false);
            }
            Note::Language(l) => self.shared.set("AppLanguage", move |s| s.language = l),
            Note::StartWithWindows(on) => self.shared.set("StartWithWindows", move |s| s.start_with_windows = on),
            Note::Settings(file) => {
                self.shared.edit().found_settings(&file);
                self.shared.resolve();
                self.unsaved.set(true);
                if self.is_unwanted() {
                    return self.leave(Leave::Windows);
                }
                // These two waited for it.
                self.apply_print_key();
                self.protect(&self.now());
                self.apply();
            }
            Note::State(file) => {
                self.shared.edit().found_state(&file);
                self.save_soon();
                // It says what the person chose, which is worth more than what the company suggests.
                self.shared.resolve();
                self.apply();
            }
            Note::Policy => self.set_timer(timer::POLICY, 500),
            Note::Windows => self.set_timer(timer::WINDOWS, 700),
            Note::Hotkey(a) => self.pressed(a),
            Note::Key(k) => {
                let mut m = self.shared.edit();
                if m.key_test.is_some() {
                    m.key_test = Some(Some(k));
                    drop(m);
                    self.refresh();
                }
            }
            Note::Job(done) => self.job(done),
        }
    }

    fn timer(self: &Rc<Self>, id: usize) {
        match id {
            timer::SAVE => {
                self.kill_timer(id);
                self.save();
            }
            timer::CLICK => {
                self.kill_timer(id);
                let action = self.shared.get().now.tray_click_action;
                match action {
                    TrayClick::Capture => self.act(Action::Primary),
                    TrayClick::Open => self.open_hub(None),
                    TrayClick::Ocr => self.act(Action::Ocr),
                    TrayClick::RepeatLast => self.act(Action::RepeatLast),
                }
            }
            timer::TRAY => self.check_tray(),
            timer::KEYS => {
                let missing = self.keys.borrow_mut().retry();
                let tries = self.key_tries.get() + 1;
                self.key_tries.set(tries);
                if !missing || tries >= 5 {
                    self.kill_timer(id);
                }
                self.show_taken_keys();
            }
            timer::POLICY => {
                self.kill_timer(id);
                let fresh = guard::policies();
                let (changed, protection) = {
                    let mut m = self.shared.edit();
                    let protection = install::protects(&fresh) != install::protects(&m.policies);
                    let changed = fresh != m.policies;
                    m.policies = fresh;
                    (changed, protection)
                };
                if changed {
                    self.shared.resolve();
                    self.apply();
                    self.hold_windows();
                }
                if protection {
                    self.settle_tasks();
                }
            }
            timer::WINDOWS => {
                self.kill_timer(id);
                self.hold_windows();
            }
            timer::TESTER => self.test_keys(false),
            timer::CLEAN => {
                self.kill_timer(id);
                let _ = std::thread::spawn(|| updater::clean_leftovers(&proc::this_exe()));
            }
            timer::CONFIRM => {
                self.kill_timer(id);
                if let Some(pid) = self.confirm.take() {
                    updater::confirm(pid);
                    // The previous program is about to end, and its file can go.
                    self.set_timer(timer::CLEAN, 4_000);
                }
            }
            // Windows lets go of the last frames a little after the window closes. Two captures in a row share the device.
            timer::REST => {
                self.kill_timer(id);
                if self.nothing_open() {
                    window::release_gfx();
                }
                self.idle_time();
            }
            timer::UPDATE => self.update_time(),
            timer::IDLE => self.idle_time(),
            timer::LATE => self.late_time(),
            _ => self.kill_timer(id),
        }
    }

    /// What the windows asked for since the last time.
    fn drain(self: &Rc<Self>) {
        loop {
            let (commands, asks) = {
                let mut m = self.shared.edit();
                (std::mem::take(&mut m.queue), std::mem::take(&mut m.asks))
            };
            if commands.is_empty() && asks.is_empty() {
                return;
            }
            asks.into_iter().for_each(|a| self.answer(a));
            commands.into_iter().for_each(|c| self.command(c));
        }
    }

    fn command(self: &Rc<Self>, c: Cmd) {
        let hub = self.hub_window();
        match c {
            Cmd::Apply => self.apply(),
            Cmd::Capture(mode) => {
                let delay = self.shared.get().now.default_delay_seconds.max(0) as u32;
                self.capture(Plan { mode, purpose: Purpose::Capture, delay, area: None, from_hub: true });
            }
            Cmd::CaptureDefault => self.start(Action::Primary, true),
            Cmd::CaptureDelayed => self.start(Action::Delayed, true),
            Cmd::RepeatLast => self.start(Action::RepeatLast, true),
            Cmd::ScreenText => self.start(Action::Ocr, true),
            Cmd::PickColor => self.start(Action::ColorPicker, true),
            Cmd::Act(a) => self.act(a),
            Cmd::PasteToEditor => match output::paste_picture(self.hwnd) {
                Some(px) => self.open_editor(crate::render::Document::plain(Image::new(px)), Mode::Region, false),
                None => self.tell(Content::note(false, t(T::PasteNone), "")),
            },
            Cmd::Shot(id, what) => self.shot(id, what),
            Cmd::ClearShots => {
                self.shared.edit().shots.clear();
                self.refresh();
            }
            Cmd::OpenFolder => {
                let folder = paths::save_folder(&self.shared.get().now.save_folder);
                output::open_folder(&folder);
            }
            Cmd::ChooseFolder => {
                let now = paths::save_folder(&self.shared.get().now.save_folder);
                if let Some(p) = output::ask_folder(hub, &now) {
                    self.shared.set("DefaultSaveFolder", move |s| s.save_folder = p.to_string_lossy().into_owned());
                }
            }
            Cmd::ChooseLogo => {
                if let Some(p) = output::ask_picture(hub) {
                    let p = p.to_string_lossy().into_owned();
                    if output::read_logo(&p).is_some() {
                        self.shared.set("CustomLogoPath", move |s| s.custom_logo_path.clone_from(&p));
                    } else {
                        self.tell(Content::note(false, t(T::LogoRefused), t(T::BrandLogoText)));
                    }
                }
            }
            Cmd::Link(l) => {
                output::open_link(&l);
            }
            Cmd::CheckUpdates => self.check_updates(true),
            Cmd::InstallUpdate => self.install_update(true),
            Cmd::TestKeys(on) => self.test_keys(on),
            Cmd::CopyReport => {
                let ok = output::copy_text(self.hwnd, &self.report());
                self.tell(Content::note(ok, t(if ok { T::ReportCopied } else { T::CopyFailed }), ""));
            }
            Cmd::InstallHere => self.install_here(),
            Cmd::ResetAll => {
                self.shared.reset();
                self.apply();
            }
            Cmd::Open(page) => self.open_hub(Some(page)),
            Cmd::Exit => self.exit(),
        }
    }

    fn job(self: &Rc<Self>, done: jobs::Done) {
        match done {
            jobs::Done::Picture(p) => self.picture_done(*p),
            jobs::Done::Read { window, found } => self.read_done(window, found),
            jobs::Done::Update(step) => self.update_step(step),
            jobs::Done::Restored(list) => self.restored(list),
        }
    }

    // ---- Shortcuts and icon --------------------------------------------------------------------------------------

    fn pressed(self: &Rc<Self>, a: Action) {
        if self.keys.borrow_mut().accept() {
            self.act(a);
        }
    }

    fn act(self: &Rc<Self>, a: Action) {
        self.start(a, false);
    }

    fn start(self: &Rc<Self>, a: Action, from_hub: bool) {
        let (s, last) = {
            let m = self.shared.get();
            (m.now.clone(), m.state.last_region)
        };
        let delay = s.default_delay_seconds.max(0) as u32;
        let plan = Plan { mode: s.default_capture_mode, purpose: Purpose::Capture, delay: 0, area: None, from_hub };
        let plan = match a {
            Action::Primary => Plan { delay, ..plan },
            Action::Region => Plan { mode: Mode::Region, ..plan },
            Action::Window => Plan { mode: Mode::Window, ..plan },
            Action::Monitor => Plan { mode: Mode::Monitor, ..plan },
            Action::FullScreen => Plan { mode: Mode::FullScreen, ..plan },
            Action::Freeform => Plan { mode: Mode::Freeform, ..plan },
            Action::Circular => Plan { mode: Mode::Circular, ..plan },
            Action::Delayed => Plan { delay: delay.max(3), ..plan },
            Action::RepeatLast if last.is_none() => {
                return self.tell(Content::note(false, t(T::NoLastRegion), ""));
            }
            Action::RepeatLast => Plan { mode: Mode::Region, area: last, ..plan },
            Action::Ocr if s.disable_ocr => return,
            Action::Ocr => Plan { mode: Mode::Region, purpose: Purpose::Text, ..plan },
            Action::ColorPicker => Plan { mode: Mode::Region, purpose: Purpose::Color, ..plan },
            Action::Open => return self.open_hub(None),
        };
        self.capture(plan);
    }

    fn clicked(self: &Rc<Self>, c: tray::Click) {
        match c {
            tray::Click::Double => {
                self.kill_timer(timer::CLICK);
                self.double_click.set(Some(Instant::now()));
                self.open_hub(None);
            }
            // The second click of a double click also ends as a click.
            tray::Click::Single
                if self.double_click.get().is_some_and(|t| t.elapsed() < Duration::from_millis(400)) => {}
            tray::Click::Single => self.set_timer(timer::CLICK, unsafe { GetDoubleClickTime() }.min(220)),
            tray::Click::Menu => self.open_flyout(),
        }
    }

    fn open_flyout(self: &Rc<Self>) {
        self.shared.edit().system_dark = system_dark();
        let menu = Flyout::new(self.shared.clone());
        let size = menu.window_size();
        let p = window::cursor_pos();
        let icon = self.tray.borrow().place().unwrap_or(RECT { left: p.x, top: p.y, right: p.x + 1, bottom: p.y + 1 });
        let at = POINT { x: (icon.left + icon.right) / 2, y: (icon.top + icon.bottom) / 2 };
        let (work, k) = (window::work_area_at(at), window::scale_at(at));
        let px = |v: f32| (v * k).round() as i32;
        let (x, y) = flyout::place(icon, work, px(size.w), px(size.h), px(flyout::PAD));
        let opt = Options {
            title: "Atlas ScreenShot".into(),
            class: w!("AtlasScreenShot.Menu"),
            frame: Frame::Popup { activate: true },
            size,
            at: At::Px(x, y),
            ..Options::default()
        };
        match Window::open(opt, menu) {
            Ok(w) => {
                w.on_closed(self.sweeper());
                let old = self.flyout.replace(Some(w));
                if let Some(o) = old {
                    o.close();
                }
            }
            Err(e) => log::write("app", &format!("menu: {e}")),
        }
    }

    fn check_tray(&self) {
        let n = self.tray_checks.get();
        self.tray.borrow().ensure();
        let always = {
            let m = self.shared.get();
            m.now.always_show_tray_icon.then(|| (m.policies.locks("AlwaysShowTrayIcon"), m.state.tray_promoted))
        };
        // Explorer writes the entry of the icon a moment after showing it for the first time.
        if let Some((forced, before)) = always
            && (forced || !before)
            && tray::promote(forced)
            && !before
        {
            self.shared.edit().state.tray_promoted = true;
            self.save_soon();
        }
        self.tray_checks.set(n + 1);
        match TRAY_CHECKS.get(n + 1) {
            Some(ms) => self.set_timer(timer::TRAY, *ms),
            None => self.kill_timer(timer::TRAY),
        }
    }

    /// Back from sleep or from the lock screen.
    fn awake(&self) {
        self.tray.borrow().ensure();
        if self.keys.borrow_mut().restart() {
            self.key_tries.set(0);
            self.set_timer(timer::KEYS, 650);
        }
    }

    fn test_keys(&self, on: bool) {
        self.keys.borrow_mut().test(on);
        self.shared.edit().key_test = on.then_some(None);
        if on {
            self.set_timer(timer::TESTER, 120_000)
        } else {
            self.kill_timer(timer::TESTER)
        }
        self.refresh();
    }

    // ---- Settings ------------------------------------------------------------------------------------------------

    fn apply_keys(&self) {
        let (s, policies) = {
            let m = self.shared.get();
            (m.now.clone(), m.policies.clone())
        };
        let missing = self.keys.borrow_mut().apply(&s, |a| policies.locks(a.policy()));
        self.key_tries.set(0);
        if missing {
            self.set_timer(timer::KEYS, 650);
        }
        self.show_taken_keys();
    }

    fn show_taken_keys(&self) {
        let taken = self.keys.borrow().taken();
        if self.shared.get().taken != taken {
            self.shared.edit().taken = taken;
            self.refresh();
        }
    }

    /// Print Screen belongs to Atlas or to the Snipping Tool of Windows 11.
    fn apply_print_key(&self) {
        if self.is_unread() {
            return;
        }
        let (replace, previous) = {
            let m = self.shared.get();
            (m.now.replace_print_screen, m.user.previous_windows_snipping_setting)
        };
        let (remember, _) = keys::give_print_key(replace, previous);
        if remember != previous {
            self.shared.edit().user.previous_windows_snipping_setting = remember;
            self.save_soon();
        }
    }

    /// Two options of Windows take the key and the icon away from Atlas. Where a policy decides, they do not stay changed.
    fn hold_windows(&self) {
        // The program is leaving, or being removed, and the key has already gone where it should.
        if !self.give_back_print.get() {
            return;
        }
        let (key, icon) = {
            let m = self.shared.get();
            let icon = m.now.always_show_tray_icon && m.policies.locks("AlwaysShowTrayIcon");
            (m.policies.locks("ReplacePrintScreen"), icon)
        };
        if key {
            self.apply_print_key();
        }
        if icon {
            tray::promote(true);
        }
    }

    fn apply_tray(&self) {
        let (key, company, logo) = {
            let m = self.shared.get();
            (hub::spoken(&m.now.primary_print_hotkey), m.now.company_name.clone(), m.logo.clone())
        };
        let mut tip = if key.is_empty() { "Atlas ScreenShot".to_owned() } else { tf(T::TrayTip, &[("key", &key)]) };
        if !company.is_empty() {
            tip = format!("{company}\n{tip}");
        }
        self.tray.borrow_mut().set(logo.as_ref(), tip);
    }

    fn load_logo(&self) {
        let path = self.shared.get().now.custom_logo_path.clone();
        let logo = output::read_logo(&path).map(|px| {
            // A photo of many megapixels is not kept to be drawn with 34.
            let k = 256.0 / px.w.max(px.h) as f32;
            let side = |n: u32| ((n as f32 * k).round() as u32).max(1);
            let small = if k < 1.0 { gfx::resize(&px, side(px.w), side(px.h)).ok() } else { None };
            Image::new(small.unwrap_or(px))
        });
        self.shared.edit().logo = logo;
    }

    /// Protection required by the company, and the start with Windows.
    fn protect(&self, s: &Settings) {
        let p = s.protection();
        if !self.is_unread() {
            guard::sync_auto_start(s);
        }
        self.companion.borrow_mut().set(p.watchdog);
        if !sandbox() {
            proc::harden(p.dacl);
        }
    }

    /// The tasks of Windows that open the application again, if somebody asks for protection.
    fn settle_tasks(&self) {
        if sandbox() {
            return;
        }
        let known = !self.is_unread();
        let (kind, watchdog, required) = {
            let m = self.shared.get();
            (m.installed, m.now.protection().watchdog, install::protects(&m.policies))
        };
        // Nobody waits for the task scheduler.
        let _ = std::thread::Builder::new().name("atlas-tasks".into()).spawn(move || {
            gfx::with_com(|| {
                if watchdog || known {
                    settle_guardian(kind, watchdog);
                }
                install::ask_for_protection(required, updater::is_off_for_the_computer());
            })
        });
    }

    /// Puts the changed settings into practice.
    fn apply(self: &Rc<Self>) {
        let now = self.now();
        let before = self.applied.replace(now.clone());
        self.unsaved.set(true);
        self.save_soon();
        if now == before {
            return self.refresh();
        }
        if now.custom_logo_path != before.custom_logo_path {
            self.load_logo();
        }
        if Action::ALL.iter().any(|a| now.hotkey(*a) != before.hotkey(*a))
            || now.replace_print_screen != before.replace_print_screen
            || now.allow_print_screen_fallbacks != before.allow_print_screen_fallbacks
            || now.force_print_screen_key != before.force_print_screen_key
            || now.intercept_win_shift_s != before.intercept_win_shift_s
        {
            self.apply_print_key();
            self.apply_keys();
        }
        if now.protection() != before.protection() || now.start_with_windows != before.start_with_windows {
            self.protect(&now);
            if now.protection().watchdog != before.protection().watchdog {
                self.settle_tasks();
            }
        }
        if now.max_history_items != before.max_history_items {
            self.trim_shots();
        }
        if now.always_show_tray_icon != before.always_show_tray_icon {
            self.shared.edit().state.tray_promoted = false;
            self.tray_checks.set(0);
            self.set_timer(timer::TRAY, TRAY_CHECKS[0]);
        }
        let updates = |s: &Settings| (s.auto_update_mode, s.enable_auto_update);
        if updates(&now) != updates(&before) && !updater::is_off(&now) && !sandbox() {
            self.set_timer(timer::UPDATE, 3_000);
        }
        self.apply_tray();
        self.refresh();
    }

    fn save_soon(&self) {
        self.unsaved.set(true);
        self.set_timer(timer::SAVE, 300);
    }

    /// Writes what changed. Whoever holds a file lets it go sooner or later, so it tries again, less and less often.
    fn save(&self) {
        self.kill_timer(timer::SAVE);
        // What was chosen a moment ago waits to be put into practice, and the program may end before that.
        if self.shared.get().queue.iter().any(|c| matches!(c, Cmd::Apply)) {
            self.unsaved.set(true);
        }
        if !self.unsaved.get() {
            return;
        }
        let (settings, state) = {
            let m = self.shared.get();
            let settings = if m.away.settings.is_none() { settings::save(&m.user) } else { Ok(()) };
            let state = match &m.away.state {
                Some(_) => Ok(()),
                None if settings.is_err() => state::save_before_the_settings(&m.state),
                None => state::save(&m.state),
            };
            (settings, state)
        };
        let Err(e) = settings.and(state) else {
            self.refusals.set(0);
            return self.unsaved.set(false);
        };
        let n = self.refusals.replace(self.refusals.get() + 1);
        if n == 0 {
            log::write("settings", &format!("could not save for now: {e}"));
        }
        self.set_timer(timer::SAVE, 5_000 << n.min(6));
    }

    /// The settings were read again, if they are the ones of the person this time.
    fn found(&self, file: settings::Loaded) {
        if file.unread.is_none() {
            let user = guard::policies().user(&file);
            self.shared.edit().found_settings(&user);
            self.unsaved.set(true);
        }
    }

    /// The program is about to end. A file that is still out of reach gets another chance, if there is something for it or
    /// something that is only there: what Print Screen did before Atlas.
    fn save_at_last(&self) {
        let end = *self.patience.get_or_init(|| Instant::now() + Duration::from_secs(2));
        while Instant::now() < end {
            let (settings, state) = self.shared.get().has_news();
            if settings || self.is_unread() && self.give_back_print.get() {
                self.found(settings::load_now());
            }
            if state && let Some(s) = state::load_now() {
                self.shared.edit().found_state(&s);
                self.unsaved.set(true);
            }
            if !self.is_unread() && self.give_back_print.take() {
                let previous = self.shared.get().user.previous_windows_snipping_setting;
                let (remember, _) = keys::give_print_key(false, previous);
                if remember != previous {
                    self.shared.edit().user.previous_windows_snipping_setting = remember;
                    self.unsaved.set(true);
                }
            }
            self.save();
            let over = !self.unsaved.get() && !self.give_back_print.get();
            if over && self.shared.get().has_news() == (false, false) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        // The file still knows what the key did before Atlas, for the next time.
        if self.give_back_print.take() {
            keys::give_print_key(false, keys::as_in_a_new_windows());
        }
    }

    /// Theme of Windows, contrast and accessibility.
    fn system_look(&self) {
        let (dark, contrast) = (system_dark(), window::high_contrast());
        let changed = {
            let m = self.shared.get();
            m.system_dark != dark || m.contrast.is_some() || contrast
        };
        if changed {
            let mut m = self.shared.edit();
            m.system_dark = dark;
            m.contrast = contrast.then(|| Rc::new(window::contrast_theme()));
            drop(m);
            self.refresh();
        }
    }

    /// Draws again every window that shows the shared state.
    fn refresh(&self) {
        let hub = self.hub.borrow().clone();
        if let Some(w) = hub.filter(Window::is_open) {
            w.refresh();
        }
        let card = self.card.borrow().clone();
        if let Some(w) = card.filter(Window::is_open) {
            w.refresh();
        }
        let studios: Vec<_> = self.studios.borrow().iter().map(|s| s.window.clone()).collect();
        studios.iter().filter(|w| w.is_open()).for_each(Window::refresh);
    }

    // ---- Main window ---------------------------------------------------------------------------------------------

    /// Handle of the main window, or nothing, to own dialogs.
    fn hub_window(&self) -> HWND {
        self.hub.borrow().as_ref().map(|w| w.hwnd()).unwrap_or_default()
    }

    fn open_hub(self: &Rc<Self>, page: Option<Page>) {
        self.by_windows.set(false);
        let open = self.hub.borrow().clone().filter(Window::stays_open);
        if let Some(w) = open {
            if let Some(p) = page {
                w.send(hub::Msg::Go(p));
            }
            self.hub_hidden.set(false);
            return w.bring_to_front();
        }
        // The setup opens the program beside the clock, so the first window may come much later than the first start.
        let (place, maximized, news) = {
            let mut m = self.shared.edit();
            m.system_dark = system_dark();
            let old = std::mem::replace(&mut m.state.version, version().into());
            let known = std::mem::replace(&mut m.state.welcomed, true);
            let key = hub::spoken(&m.now.primary_print_hotkey);
            let news = match old.as_str() {
                ONE => Some(t(T::FromOne).into()),
                v if v == version() && (known || key.is_empty()) => None,
                v if v == version() => Some(tf(T::FirstRun, &[("key", &key)])),
                _ => Some(tf(T::Updated, &[("v", VERSION)])),
            };
            (m.state.window, m.state.maximized, news)
        };
        let mut view = Hub::new(self.shared.clone());
        view.page = page.unwrap_or_default();
        let mut opt = Options {
            title: "Atlas ScreenShot".into(),
            size: size(1120.0, 780.0),
            min_size: hub::MIN_SIZE,
            maximized,
            ..Options::default()
        };
        // Same place as the last time, if there still is a monitor there.
        if let Some([x, y, w, h]) = place {
            let r = RECT { left: x, top: y, right: x + w, bottom: y + h };
            let at = POINT { x: x + w / 2, y: y + 20 };
            let work = window::work_area_at(at);
            if at.x > work.left && at.x < work.right && at.y >= work.top && at.y < work.bottom {
                let k = window::scale_at(at);
                opt.at = At::Px(r.left, r.top);
                opt.size = size((w as f32 / k).max(opt.min_size.w), (h as f32 / k).max(opt.min_size.h));
            }
        }
        match Window::open(opt, view) {
            Ok(w) => {
                w.on_closed(self.sweeper());
                self.hub.replace(Some(w));
                self.save_soon();
                if let Some(s) = news {
                    self.tell_hub(s, true);
                }
            }
            Err(e) => log::write("app", &format!("main window: {e}")),
        }
    }

    fn tell_hub(&self, s: String, ok: bool) {
        let hub = self.hub.borrow().clone();
        if let Some(w) = hub.filter(Window::is_open) {
            w.send(hub::Msg::Notice(s, ok));
        }
    }

    /// Short message: inside the main window when it is in front, otherwise in the corner of the screen.
    fn tell(self: &Rc<Self>, c: Content) {
        let (Content::Shot { ok, .. } | Content::Note { ok, .. }) = c;
        let line = c.line();
        let hub = self.hub_window();
        if !hub.is_invalid() && unsafe { GetForegroundWindow() } == hub {
            return self.tell_hub(line, ok);
        }
        let quiet = !self.shared.get().now.show_notifications;
        if (ok && quiet) || screen::full_screen_app() {
            if !ok {
                log::write("app", &line);
            }
            return;
        }
        let open = self.card.borrow().clone().filter(Window::is_open);
        if let Some(w) = open {
            return w.send(card::Msg::Show(c));
        }
        let view = Card::new(self.shared.clone(), c);
        let size = view.window_size();
        let r = screen::corner_of_screen(size);
        let opt = Options {
            title: "Atlas ScreenShot".into(),
            class: w!("AtlasScreenShot.Card"),
            frame: Frame::Popup { activate: false },
            size,
            at: At::Px(r.left, r.top),
            ..Options::default()
        };
        match Window::open(opt, view) {
            Ok(w) => {
                w.on_closed(self.sweeper());
                self.card.replace(Some(w));
            }
            Err(e) => log::write("app", &format!("card: {e}")),
        }
    }

    fn report(&self) -> String {
        let keys = self.keys.borrow().summary();
        let lines: Vec<String> = std::fs::read_to_string(paths::logs_dir().join("atlas.log"))
            .map(|s| s.lines().rev().take(60).map(str::to_owned).collect())
            .unwrap_or_default();
        let log: Vec<String> = lines.into_iter().rev().collect();
        let text = format!(
            "Atlas ScreenShot {VERSION} ({})\r\nshortcuts: {}\r\nopen for: {} min\r\n\r\n{}\r\n\r\n{}",
            install::label(self.shared.get().installed),
            keys,
            self.started.elapsed().as_secs() / 60,
            cli::status().replace('\n', "\r\n"),
            log.join("\r\n"),
        );
        // The message of an error may bring a folder, and with it the name of the person.
        match std::env::var("USERPROFILE") {
            Ok(home) if home.len() > 3 => text.replace(&home, "%USERPROFILE%"),
            _ => text,
        }
    }

    fn install_here(self: &Rc<Self>) {
        if self.asks_about_pictures() {
            return;
        }
        match install::install_for_me(false) {
            Ok(exe) => {
                self.keep_session();
                proc::start(&exe, "--after-update");
                self.leave(Leave::Setup);
            }
            Err(why) => self.tell(Content::note(false, &tf(T::InstallFailed, &[("why", &why)]), "")),
        }
    }

    // ---- Closing -------------------------------------------------------------------------------------------------

    /// A window closed.
    fn sweep(self: &Rc<Self>) {
        if self.hub.borrow().as_ref().is_some_and(|w| !w.is_open()) {
            let w = self.hub.take();
            if let Some((r, maximized)) = w.and_then(|w| w.last_place()) {
                let mut m = self.shared.edit();
                m.state.window = Some([r.left, r.top, r.right - r.left, r.bottom - r.top]);
                m.state.maximized = maximized;
            }
            self.save_soon();
            if self.shared.get().key_test.is_some() {
                self.test_keys(false);
            }
            if !self.shared.get().now.close_to_tray && !self.leaving.get() {
                self.exit();
            }
        }
        if self.overlay.borrow().as_ref().is_some_and(|w| !w.is_open()) {
            self.overlay.take();
        }
        if self.card.borrow().as_ref().is_some_and(|w| !w.is_open()) {
            self.card.take();
        }
        if self.flyout.borrow().as_ref().is_some_and(|w| !w.is_open()) {
            self.flyout.take();
        }
        self.pins.borrow_mut().retain(Window::is_open);
        self.studios.borrow_mut().retain(|s| s.window.is_open());
        if self.countdown.borrow().as_ref().is_some_and(|w| !w.is_open()) {
            self.countdown.take();
            let next = self.after_countdown.take();
            match next {
                Some((plan, go)) if go.get() => self.grab(plan),
                _ => self.finish_capture(true),
            }
        }
        // The overlay is gone without an answer: it could not draw, or Windows closed it.
        if self.capturing.get()
            && self.overlay.borrow().is_none()
            && self.countdown.borrow().is_none()
            && self.shared.get().asks.is_empty()
        {
            self.finish_capture(true);
        }
        if self.nothing_open() {
            self.set_timer(timer::REST, 2_000);
        }
    }

    /// No window of ours is on the screen.
    fn nothing_open(&self) -> bool {
        self.hub.borrow().is_none()
            && self.overlay.borrow().is_none()
            && self.countdown.borrow().is_none()
            && self.card.borrow().is_none()
            && self.flyout.borrow().is_none()
            && self.studios.borrow().is_empty()
            && self.pins.borrow().is_empty()
    }

    /// "Exit", or the main window closed when the person does not want the icon.
    fn exit(self: &Rc<Self>) {
        if self.shared.get().now.prevent_user_exit {
            return;
        }
        if self.close_editors() {
            return self.tell(Content::note(false, t(T::ExitBusy), ""));
        }
        self.leave(Leave::Person);
    }

    /// Each one asks what to do with its changes, and whoever wanted to leave asks for it again. False when none has any.
    fn close_editors(&self) -> bool {
        let studios: Vec<_> = self.studios.borrow().iter().map(|s| s.window.clone()).collect();
        let mut waiting = false;
        for w in studios.iter().filter(|w| w.stays_open()) {
            waiting |= w.peek(Editor::is_dirty).unwrap_or(false);
            output::post_close(w.hwnd());
        }
        waiting
    }

    /// By somebody else: another copy, a script or an installer.
    fn may_be_closed(&self) -> bool {
        !self.shared.get().now.prevent_user_exit || guard::may_close()
    }

    fn asked_to_quit(self: &Rc<Self>) {
        if !self.may_be_closed() {
            log::write("app", "a request to close was refused, because this copy is set to stay open");
            return;
        }
        self.leave(Leave::Setup);
    }

    fn leave(self: &Rc<Self>, why: Leave) {
        if self.leaving.replace(true) {
            return;
        }
        match why {
            Leave::Person => self.save(),
            Leave::Setup => {
                guard::ask_relaunch();
                self.give_back_print.set(false);
                self.keep_session();
                self.save();
            }
            Leave::Windows => {
                self.give_back_print.set(false);
                self.save_at_last();
            }
        }
        window::quit();
    }

    /// Last actions, after the messages end. Returns the new version that is waiting to take over.
    fn close_down(self: &Rc<Self>) -> Option<updater::Swap> {
        self.leaving.set(true);
        self.save_at_last();
        self.companion.take();
        self.shared.edit().wake = None;
        // Windows still open: their views may point to this structure.
        macro_rules! close {
            ($($f:ident)*) => { $( if let Some(w) = self.$f.take() { w.close(); } )* };
        }
        close!(hub overlay countdown card flyout);
        self.pins.take().iter().for_each(Window::close);
        self.studios.take().iter().for_each(|s| s.window.close());
        self.updates.borrow_mut().swap.take()
    }
}

/// A task of Windows opens the application again when a policy requires protection. The installer registers the one of
/// the whole computer; a copy of one person looks after its own.
fn settle_guardian(kind: Installed, wanted: bool) {
    if sandbox() || kind == Installed::Machine {
        return;
    }
    let t = tasks::Task::UserGuardian;
    if !wanted {
        if tasks::exists(t) {
            tasks::remove(t);
        }
    } else if let Err(e) = tasks::register(t, &proc::this_exe()) {
        log::write("guard", &format!("the protection task could not be registered: {e}"));
    }
}

/// Follows the policies, and the options of Windows that they may decide, without polling.
fn follow_windows(mail: Mailbox) {
    use reg::Root::{Machine, User};
    let places: Vec<(reg::Root, String)> = if sandbox() {
        vec![(User, guard::policies_of_the_tests()), (User, keys::keyboard())]
    } else {
        let policies = "Software\\Policies".to_owned();
        vec![(Machine, policies.clone()), (User, policies), (User, keys::keyboard()), (User, tray::ICONS.into())]
    };
    let body = move || {
        let mut all = reg::Watch::new(&places.iter().map(|(r, p)| (*r, p.as_str())).collect::<Vec<_>>());
        // Something may have changed between the start and here.
        mail.post(Note::Policy);
        while let Some(at) = all.wait() {
            let policy = places[at].1.ends_with("\\Policies");
            mail.post(if policy { Note::Policy } else { Note::Windows });
            // An update of the policies writes many values in a row.
            std::thread::sleep(Duration::from_millis(400));
        }
    };
    let _ = std::thread::Builder::new().name("atlas-registry".into()).stack_size(128 << 10).spawn(body);
}

/// Waits until what was closed is really off the screen.
fn settle_screen() {
    unsafe {
        let _ = DwmFlush();
        let _ = DwmFlush();
    }
}

/// Without the fading of Windows, a hidden window is gone in the next frame.
fn hide_at_once(h: HWND, on: bool) {
    let v = windows::core::BOOL(on as i32);
    unsafe {
        let _ = DwmSetWindowAttribute(h, DWMWA_TRANSITIONS_FORCEDISABLED, &v as *const _ as _, 4);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_is_not_opened_at_the_sign_in() {
        let choices = |away: bool, chosen: bool, policy: &[(&'static str, reg::Value)]| {
            let policies = Policies::new(policy.iter().cloned().collect(), Default::default());
            let settings = Settings { start_with_windows: chosen, ..Settings::default() };
            let unread = away.then(|| "held".to_owned());
            Choices::with(settings::Loaded { settings, first_run: false, unread }, policies, Chosen::default())
                .stays_closed()
        };
        assert!(!choices(false, true, &[]));
        assert!(choices(false, false, &[]), "this person does not want it");
        assert!(!choices(true, false, &[]), "nobody knows yet what this person wants");
        let company = |on: i64| [("StartWithWindows", reg::Value::Int(on))];
        assert!(choices(true, true, &company(0)), "the company decided, and that is known");
        assert!(!choices(true, false, &company(1)));
    }
}
