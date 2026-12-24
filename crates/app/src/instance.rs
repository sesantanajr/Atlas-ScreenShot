//! One copy of the application per person and session. The names are the ones of the 1.x versions, so both understand
//! each other while an update replaces one with the other.

use std::os::windows::io::AsRawHandle;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use atlas_core::paths;
use atlas_core::rights::Security;
use atlas_core::settings::{Language, Mode};
use windows::Win32::Foundation::*;
use windows::Win32::Security::Authorization::*;
use windows::Win32::Security::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::IO::CancelSynchronousIo;
use windows::Win32::System::Pipes::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{HRESULT, HSTRING, PWSTR};

use crate::model::Installed;

/// Something that happened outside the interface thread.
#[derive(Debug)]
pub enum Note {
    Quit,
    /// The same, because a new version is already in the place of this one. It can also open the next time.
    Replaced,
    Activate,
    Capture(Option<Mode>),
    /// The program is being removed: Print Screen goes back to Windows.
    GiveBack,
    /// The setup, or somebody at the command line, chose it.
    Language(Language),
    StartWithWindows(bool),
    /// The files of the person, which were out of reach when the program opened.
    Settings(Box<atlas_core::settings::Settings>),
    State(Box<atlas_core::state::State>),
    /// A policy changed in the registry.
    Policy,
    /// Somebody changed an option of Windows that a policy may decide.
    Windows,
    Hotkey(atlas_core::settings::Action),
    /// Key seen by the key tester.
    Key(String),
    Job(crate::jobs::Done),
}

pub const WM_NOTE: u32 = WM_APP + 1;

/// Sends notes to the interface thread from any other thread.
#[derive(Clone)]
pub struct Mailbox {
    tx: Sender<Note>,
    window: isize,
}

impl Mailbox {
    pub fn new(window: HWND) -> (Mailbox, Receiver<Note>) {
        let (tx, rx) = channel();
        (Mailbox { tx, window: window.0 as isize }, rx)
    }

    pub fn post(&self, n: Note) {
        if self.tx.send(n).is_ok() {
            unsafe {
                let _ = PostMessageW(Some(HWND(self.window as _)), WM_NOTE, WPARAM(0), LPARAM(0));
            }
        }
    }
}

/// Development copies and tests run with `ATLAS_SANDBOX=1`: they never meet the installed application, nor change its
/// shortcuts, its start-up entry, the clipboard or the settings of Windows.
pub fn sandbox() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| isolated(std::env::var_os("ATLAS_SANDBOX"), crate::install::kind()))
}

/// The installed copy never is: anybody can create a variable, and the company may require that copy.
fn isolated(asked: Option<std::ffi::OsString>, kind: Installed) -> bool {
    asked.is_some_and(|v| v != "0") && kind == Installed::Portable
}

/// In the sandbox there is one copy, and one set of marks, for each folder of data: the tests can run at the same time.
pub fn sandbox_name() -> String {
    paths::data_dir().file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn prefix() -> String {
    if sandbox() { format!("AtlasScreenShotSandbox-{}", sandbox_name()) } else { "AtlasScreenShot".into() }
}

/// Identifier of the person, as text.
pub fn user_sid() -> &'static str {
    static SID: OnceLock<String> = OnceLock::new();
    SID.get_or_init(|| read_sid().unwrap_or_else(|| "Default".into()))
}

fn read_sid() -> Option<String> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let token = Owned(token);
        // Pointer alignment: the structure starts with a pointer.
        let mut buf = [0u64; 64];
        let mut len = 0;
        GetTokenInformation(token.0, TokenUser, Some(buf.as_mut_ptr() as _), size_of_val(&buf) as u32, &mut len)
            .ok()?;
        sid_text((*(buf.as_ptr() as *const TOKEN_USER)).User.Sid)
    }
}

fn sid_text(sid: PSID) -> Option<String> {
    unsafe {
        let mut s = PWSTR::null();
        ConvertSidToStringSidW(sid, &mut s).ok()?;
        let text = s.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(s.0 as _)));
        text
    }
}

/// The group of the administrators and the system.
const ADMINS: [&str; 2] = ["S-1-5-32-544", "S-1-5-18"];

/// Whether an object with a name was made by one of these. The names are no secret: any program can make an object with
/// one of ours before we do.
fn made_by(h: HANDLE, trusted: &[&str]) -> bool {
    let (mut owner, mut sd) = (PSID::default(), PSECURITY_DESCRIPTOR::default());
    unsafe {
        let (what, who) = (SE_KERNEL_OBJECT, OWNER_SECURITY_INFORMATION);
        if GetSecurityInfo(h, what, who, Some(&mut owner), None, None, None, Some(&mut sd)) != ERROR_SUCCESS {
            return false;
        }
        let text = sid_text(owner);
        let _ = LocalFree(Some(HLOCAL(sd.0)));
        text.is_some_and(|t| trusted.contains(&t.as_str()))
    }
}

/// Made by a program of this person, of an administrator or of the system.
fn is_ours(h: HANDLE) -> bool {
    made_by(h, &[user_sid(), ADMINS[0], ADMINS[1]])
}

pub(crate) struct Owned(pub HANDLE);

// Kernel handles can be used from any thread.
unsafe impl Send for Owned {}
unsafe impl Sync for Owned {}

impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

fn primary_name() -> String {
    format!("Local\\{}_Primary_{}", prefix(), user_sid())
}

pub fn pipe_name() -> String {
    format!("\\\\.\\pipe\\{}_IPC_{}", prefix(), user_sid())
}

fn quit_names() -> [String; 2] {
    [format!("Global\\{}_GracefulQuit", prefix()), format!("Local\\{}_GracefulQuit", prefix())]
}

pub(crate) fn watchdog_name() -> String {
    format!("Local\\{}_Watchdog_{}", prefix(), user_sid())
}

pub(crate) fn stop_watchdog_name() -> String {
    format!("Local\\{}_StopWatchdog_{}", prefix(), user_sid())
}

/// Named mutex owned by the current thread until it is dropped.
pub struct Lock(Owned);

impl Lock {
    pub fn acquire(name: &str, wait: Duration) -> Option<Lock> {
        unsafe {
            let h = Owned(CreateMutexW(None, false, &HSTRING::from(name)).ok()?);
            // Abandoned means that the previous owner was killed: it is ours now.
            matches!(WaitForSingleObject(h.0, wait.as_millis() as u32), WAIT_OBJECT_0 | WAIT_ABANDONED)
                .then_some(Lock(h))
        }
    }

    /// True when some other thread or process holds it.
    pub fn is_held(name: &str) -> bool {
        let name = name.to_owned();
        // From another thread: a mutex can be taken twice by the thread that owns it.
        std::thread::spawn(move || {
            let Ok(h) =
                (unsafe { OpenMutexW(SYNCHRONIZATION_ACCESS_RIGHTS(0x0010_0001), false, &HSTRING::from(name)) })
            else {
                return false;
            };
            let h = Owned(h);
            match unsafe { WaitForSingleObject(h.0, 0) } {
                WAIT_OBJECT_0 | WAIT_ABANDONED => {
                    unsafe {
                        let _ = ReleaseMutex(h.0);
                    }
                    false
                }
                r => r == WAIT_TIMEOUT,
            }
        })
        .join()
        .unwrap_or(false)
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            let _ = ReleaseMutex(self.0.0);
        }
    }
}

/// Answer to whoever wants to do something that only one program of the computer can do at a time.
pub enum Turn {
    /// Until this is dropped.
    Ours(Lock),
    /// Another program is doing it.
    Taken,
    /// Nobody can tell, because somebody without rights over the computer took the name. That does not count: otherwise
    /// any person could stop the updates of everybody.
    Unknown,
}

impl Turn {
    /// For programs with the rights of an administrator.
    pub fn of_the_computer(name: &str, wait: Duration) -> Turn {
        Turn::among(name, wait, &ADMINS)
    }

    fn among(name: &str, wait: Duration, trusted: &[&str]) -> Turn {
        let sddl = format!("O:{0}D:P(A;;GA;;;SY)(A;;GA;;;{0})", trusted[0]);
        let Some(security) = Security::new(&sddl) else { return Turn::Unknown };
        let sa = security.attributes();
        let Ok(h) = (unsafe { CreateMutexW(Some(&sa), false, &HSTRING::from(name)) }) else { return Turn::Unknown };
        let h = Owned(h);
        if !made_by(h.0, trusted) {
            return Turn::Unknown;
        }
        match unsafe { WaitForSingleObject(h.0, wait.as_millis() as u32) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => Turn::Ours(Lock(h)),
            _ => Turn::Taken,
        }
    }
}

/// Named event with manual reset.
pub struct Signal(pub(crate) Owned);

impl Signal {
    /// Nothing when a program of somebody else already has an event with this name.
    pub fn create(name: &str) -> Option<Signal> {
        let security = Security::new(&format!("D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;{})", user_sid()))?;
        let sa = security.attributes();
        let h = Owned(unsafe { CreateEventW(Some(&sa), true, false, &HSTRING::from(name)) }.ok()?);
        is_ours(h.0).then_some(Signal(h))
    }

    /// Only for the threads of this program.
    pub fn unnamed() -> Option<Signal> {
        unsafe { CreateEventW(None, true, false, None).ok().map(|h| Signal(Owned(h))) }
    }

    pub fn open(name: &str) -> Option<Signal> {
        unsafe {
            OpenEventW(EVENT_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(name))
                .ok()
                .map(|h| Signal(Owned(h)))
        }
    }

    pub fn set(&self) {
        unsafe {
            let _ = SetEvent(self.0.0);
        }
    }

    pub fn reset(&self) {
        unsafe {
            let _ = ResetEvent(self.0.0);
        }
    }

    /// Waits up to this long. True when it is set.
    pub fn wait(&self, d: Duration) -> bool {
        unsafe { WaitForSingleObject(self.0.0, d.as_millis().min(u32::MAX as u128 - 1) as u32) == WAIT_OBJECT_0 }
    }
}

const SYNCHRONIZATION_SYNCHRONIZE: SYNCHRONIZATION_ACCESS_RIGHTS = SYNCHRONIZATION_ACCESS_RIGHTS(0x0010_0000);

/// The running copy. Held by the main thread until the application ends.
pub struct Primary {
    lock: Option<Lock>,
    /// Requests to close this copy.
    requests: Arc<Vec<Signal>>,
    /// Set when it stops listening.
    deaf: Arc<Signal>,
    listeners: Vec<JoinHandle<()>>,
}

impl Primary {
    /// Nothing when another copy is running. After an update the previous one may still be closing, so it can wait.
    pub fn acquire(wait: Duration) -> Option<Primary> {
        let deaf = Arc::new(Signal::unnamed()?);
        let lock = Lock::acquire(&primary_name(), wait)?;
        // The others already see this copy, and can ask it to close long before it has time to listen.
        let requests = quit_names().into_iter().filter_map(|n| {
            let there_was = Signal::open(&n).is_some();
            let s = Signal::create(&n)?;
            // What was asked of a copy that is gone must not close this one.
            if there_was {
                s.reset();
            }
            Some(s)
        });
        Some(Primary { lock: Some(lock), requests: Arc::new(requests.collect()), deaf, listeners: Vec::new() })
    }

    /// Whoever has something to say waits for the next copy.
    pub fn stop_listening(&mut self) {
        self.deaf.set();
        let end = Instant::now() + Duration::from_secs(2);
        for t in self.listeners.drain(..) {
            while !t.is_finished() && Instant::now() < end {
                // Whoever waits for the pipe hears nothing else.
                unsafe {
                    let _ = CancelSynchronousIo(HANDLE(t.as_raw_handle()));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        self.requests = Arc::default();
    }

    /// Lets a new copy start while this one is still closing.
    pub fn release(&mut self) {
        self.stop_listening();
        self.lock = None;
    }

    pub fn is_running() -> bool {
        Lock::is_held(&primary_name())
    }

    /// Listens for the other copies and for requests to quit, in the background.
    pub fn listen(&mut self, mail: Mailbox) {
        let thread = |name: &str| std::thread::Builder::new().name(name.into()).stack_size(128 << 10);
        let (to, requests, deaf) = (mail.clone(), self.requests.clone(), self.deaf.clone());
        self.listeners.extend(thread("atlas-quit").spawn(move || listen_quit(&to, &requests, &deaf)));
        let deaf = self.deaf.clone();
        self.listeners.extend(thread("atlas-pipe").spawn(move || listen_pipe(&mail, &deaf)));
    }
}

fn listen_quit(mail: &Mailbox, requests: &[Signal], deaf: &Signal) {
    let handles: Vec<HANDLE> = requests.iter().chain([deaf]).map(|s| s.0.0).collect();
    loop {
        let r = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
        if r.0 >= WAIT_OBJECT_0.0 + requests.len() as u32 {
            return;
        }
        requests.iter().for_each(Signal::reset);
        mail.post(Note::Quit);
        if deaf.wait(Duration::from_millis(150)) {
            return;
        }
    }
}

/// What a command from another copy asks for.
fn parse(command: &str) -> Option<Note> {
    let c = command.lines().next()?.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}' || c == '\0');
    let (verb, arg) = c.split_once(':').unwrap_or((c, ""));
    match verb.to_ascii_uppercase().as_str() {
        "QUIT" if arg.eq_ignore_ascii_case("REPLACED") => Some(Note::Replaced),
        "QUIT" => Some(Note::Quit),
        "ACTIVATE" => Some(Note::Activate),
        "CAPTURE" => Some(Note::Capture(Mode::parse(arg))),
        "GIVEBACK" => Some(Note::GiveBack),
        "LANGUAGE" => match Language::from_tag(arg) {
            Language::Auto if !arg.eq_ignore_ascii_case("auto") => None,
            l => Some(Note::Language(l)),
        },
        "STARTWITHWINDOWS" => match arg {
            "1" => Some(Note::StartWithWindows(true)),
            "0" => Some(Note::StartWithWindows(false)),
            _ => None,
        },
        _ => None,
    }
}

fn listen_pipe(mail: &Mailbox, deaf: &Signal) {
    const SHORT: Duration = Duration::from_millis(50);
    let mut pause = SHORT;
    loop {
        if let Some(pipe) = create_pipe(&pipe_name()) {
            // Always the same pipe: its name is never free for a program of somebody else.
            while let Some(command) = next_command(&pipe) {
                pause = SHORT;
                if let Some(n) = command.as_deref().and_then(parse) {
                    mail.post(n);
                }
            }
        }
        // The copy that this one replaces may still have it. Whoever else took the name lets go of it some day.
        if deaf.wait(pause) {
            return;
        }
        pause = (pause * 2).min(Duration::from_secs(5));
    }
}

/// Nothing while another program has a pipe with this name.
fn create_pipe(name: &str) -> Option<Owned> {
    // The owner matters: the 1.x versions only talk to a pipe that belongs to the same person.
    let security = Security::new(&format!("O:{0}D:P(A;;GA;;;{0})(A;;GA;;;SY)", user_sid()));
    let sa = security.as_ref().map(Security::attributes);
    let pipe = unsafe {
        CreateNamedPipeW(
            &HSTRING::from(name),
            PIPE_ACCESS_INBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            0,
            512,
            0,
            sa.as_ref().map(|s| s as *const _),
        )
    };
    (!pipe.is_invalid()).then_some(Owned(pipe))
}

/// Waits for somebody and reads what they say. Nothing when the pipe does not work any more.
fn next_command(pipe: &Owned) -> Option<Option<String>> {
    let connected = unsafe { ConnectNamedPipe(pipe.0, None) };
    // Somebody can arrive, and even leave, before anybody waits for them. What they wrote is still there.
    let early = |c: HRESULT| [ERROR_PIPE_CONNECTED, ERROR_NO_DATA].iter().any(|e| e.to_hresult() == c);
    if connected.is_err_and(|e| !early(e.code())) {
        return None;
    }
    let command = read_command(pipe);
    unsafe {
        let _ = DisconnectNamedPipe(pipe.0);
    }
    Some(command)
}

/// Reads one short line. A client that says nothing cannot hold the pipe for long.
fn read_command(pipe: &Owned) -> Option<String> {
    let end = Instant::now() + Duration::from_millis(1500);
    let mut got = Vec::new();
    while Instant::now() < end && got.len() < 256 {
        let mut available = 0;
        if unsafe { PeekNamedPipe(pipe.0, None, 0, None, Some(&mut available), None) }.is_err() {
            break;
        }
        if available == 0 {
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }
        let mut buf = [0u8; 256];
        let mut n = 0;
        if unsafe { ReadFile(pipe.0, Some(&mut buf[..(available as usize).min(256)]), Some(&mut n), None) }.is_err() {
            break;
        }
        got.extend_from_slice(&buf[..n as usize]);
        if got.contains(&b'\n') {
            break;
        }
    }
    (!got.is_empty()).then(|| String::from_utf8_lossy(&got).into_owned())
}

/// Sends a command to the running copy, 1.x included.
pub fn send(command: &str) -> bool {
    send_to(&pipe_name(), command)
}

fn send_to(name: &str, command: &str) -> bool {
    let name = HSTRING::from(name);
    let thread = unsafe { OpenThread(THREAD_TERMINATE, false, GetCurrentThreadId()) }.map(Owned);
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    // A stuck server must not freeze whoever is calling (a shortcut, the installer).
    if let Ok(t) = thread {
        let done = done.clone();
        std::thread::spawn(move || {
            let t: Owned = t;
            std::thread::sleep(Duration::from_secs(2));
            if !done.load(std::sync::atomic::Ordering::Relaxed) {
                unsafe {
                    let _ = CancelSynchronousIo(t.0);
                }
            }
        });
    }
    let end = Instant::now() + Duration::from_millis(700);
    let ok = loop {
        let h = unsafe {
            CreateFileW(
                &name,
                GENERIC_WRITE.0 | READ_CONTROL.0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                None,
            )
        };
        match h {
            Ok(h) => {
                let h = Owned(h);
                let line = format!("{}\n", command.trim());
                break is_ours(h.0) && unsafe { WriteFile(h.0, Some(line.as_bytes()), None, None) }.is_ok();
            }
            Err(e) if e.code() == ERROR_PIPE_BUSY.to_hresult() && Instant::now() < end => unsafe {
                let _ = WaitNamedPipeW(&name, 200);
            },
            Err(_) if Instant::now() < end && Primary::is_running() => std::thread::sleep(Duration::from_millis(60)),
            Err(_) => break false,
        }
    };
    done.store(true, std::sync::atomic::Ordering::Relaxed);
    ok
}

/// The program is being removed. The copy that is open knows what Print Screen did before it, even if it could not write it.
/// Then it quits, and hears it by the same way: a request that comes by the other one may arrive first.
pub fn ask_to_forget() {
    if send("GIVEBACK") {
        send("QUIT");
    }
}

/// Asks the running copy to close, whatever its version. The events reach a copy of another integrity level; the pipe
/// is for when this session has none.
pub fn ask_to_quit() -> bool {
    let [everywhere, here] = quit_names().map(|n| Signal::open(&n).inspect(Signal::set).is_some());
    here || send("QUIT") || everywhere
}

/// Waits for the running copy to be gone.
pub fn wait_gone(limit: Duration) -> bool {
    let end = Instant::now() + limit;
    while Primary::is_running() {
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_of_both_versions() {
        assert!(matches!(parse("QUIT\n"), Some(Note::Quit)));
        assert!(matches!(parse("QUIT:REPLACED\n"), Some(Note::Replaced)));
        assert!(matches!(parse("\u{feff}ACTIVATE\r\nx"), Some(Note::Activate)));
        assert!(matches!(parse("CAPTURE:Window\n"), Some(Note::Capture(Some(Mode::Window)))));
        assert!(matches!(parse("capture:fullscreen"), Some(Note::Capture(Some(Mode::FullScreen)))));
        assert!(matches!(parse("CAPTURE"), Some(Note::Capture(None))));
        assert!(matches!(parse("LANGUAGE:es-ES\n"), Some(Note::Language(Language::Es))));
        assert!(parse("LANGUAGE:xx").is_none());
        assert!(matches!(parse("STARTWITHWINDOWS:0"), Some(Note::StartWithWindows(false))));
        assert!(matches!(parse("STARTWITHWINDOWS:1"), Some(Note::StartWithWindows(true))));
        assert!(parse("STARTWITHWINDOWS:").is_none());
        assert!(parse("FORMAT C:").is_none());
        assert!(parse("").is_none());
    }

    /// Whoever could put the installed copy in the sandbox would close what the company keeps open.
    #[test]
    fn only_copies_that_are_not_installed_run_in_the_sandbox() {
        use Installed::*;
        for (asked, kind, expected) in [
            (Some("1"), Portable, true),
            (Some("0"), Portable, false),
            (None, Portable, false),
            (Some("1"), Machine, false),
            (Some("1"), User, false),
        ] {
            assert_eq!(isolated(asked.map(Into::into), kind), expected, "{asked:?} {kind:?}");
        }
    }

    #[test]
    fn person_has_an_identifier() {
        assert!(user_sid().starts_with("S-1-"), "{}", user_sid());
    }

    #[test]
    fn lock_is_seen_by_others() {
        let name = format!("Local\\AtlasTest_{}", std::process::id());
        assert!(!Lock::is_held(&name));
        let l = Lock::acquire(&name, Duration::ZERO).unwrap();
        assert!(Lock::is_held(&name));
        let n = name.clone();
        assert!(std::thread::spawn(move || Lock::acquire(&n, Duration::ZERO).is_none()).join().unwrap());
        drop(l);
        assert!(!Lock::is_held(&name));
    }

    #[test]
    fn a_stranger_cannot_hold_the_turn_of_the_computer() {
        let name = format!("Local\\AtlasTestTurn_{}", std::process::id());
        let turn = |trusted: &[&str]| {
            let (name, trusted) = (name.clone(), trusted.iter().map(|s| s.to_string()).collect::<Vec<_>>());
            let ask =
                move || Turn::among(&name, Duration::ZERO, &trusted.iter().map(|s| s.as_str()).collect::<Vec<_>>());
            // From another thread, as another program would.
            std::thread::spawn(move || match ask() {
                Turn::Ours(_) => "ours",
                Turn::Taken => "taken",
                Turn::Unknown => "unknown",
            })
            .join()
            .unwrap()
        };
        let me = [user_sid()];
        assert_eq!(turn(&me), "ours");
        let Turn::Ours(held) = Turn::among(&name, Duration::ZERO, &me) else { panic!() };
        assert_eq!(turn(&me), "taken");
        assert_eq!(turn(&["S-1-5-19"]), "unknown", "for them, this one was made by a stranger");
        drop(held);
        assert_eq!(turn(&me), "ours");
    }

    /// The commands arrive one after the other, also from whoever does not wait to be heard.
    #[test]
    fn the_pipe_hears_everybody() {
        let name = format!("\\\\.\\pipe\\AtlasTest_{}", std::process::id());
        let pipe = create_pipe(&name).unwrap();
        assert!(create_pipe(&name).is_none(), "there is only one");
        assert!(send_to(&name, "ACTIVATE"));
        assert_eq!(next_command(&pipe), Some(Some("ACTIVATE\n".into())), "it left before anybody listened");
        for c in ["QUIT", "CAPTURE:Window"] {
            let n = name.clone();
            let client = std::thread::spawn(move || send_to(&n, c));
            assert_eq!(next_command(&pipe), Some(Some(format!("{c}\n"))));
            assert!(client.join().unwrap());
        }
        drop(pipe);
        assert!(create_pipe(&name).is_some());
    }

    #[test]
    fn signals_cross_threads() {
        let name = format!("Local\\AtlasTestSignal_{}", std::process::id());
        assert!(Signal::open(&name).is_none());
        let s = Signal::create(&name).unwrap();
        assert!(!s.wait(Duration::ZERO));
        Signal::open(&name).unwrap().set();
        assert!(s.wait(Duration::from_secs(1)));
        s.reset();
        assert!(!s.wait(Duration::ZERO));
    }
}
