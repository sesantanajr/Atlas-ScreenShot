//! One copy of the application per person and session. The names are the ones of the 1.x versions, so both understand
//! each other while an update replaces one with the other.

use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use atlas_core::settings::Mode;
use windows::Win32::Foundation::*;
use windows::Win32::Security::Authorization::*;
use windows::Win32::Security::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::IO::CancelSynchronousIo;
use windows::Win32::System::Pipes::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{HSTRING, PWSTR};

/// Something that happened outside the interface thread.
#[derive(Debug)]
pub enum Note {
    Quit,
    Activate,
    Capture(Option<Mode>),
    /// The program is being removed: Print Screen goes back to Windows.
    GiveBack,
    /// A policy changed in the registry.
    Policy,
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
/// shortcuts, its start-up entry or the settings of Windows.
pub fn sandbox() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ATLAS_SANDBOX").is_some_and(|v| v != "0"))
}

fn prefix() -> &'static str {
    if sandbox() { "AtlasScreenShotSandbox" } else { "AtlasScreenShot" }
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
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut s = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut s).ok()?;
        let text = s.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(s.0 as _)));
        text
    }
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

/// Security of our named objects: the person, administrators and the system.
struct Guard(PSECURITY_DESCRIPTOR);

impl Guard {
    fn new(sddl: &str) -> Option<Guard> {
        let mut sd = PSECURITY_DESCRIPTOR::default();
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(&HSTRING::from(sddl), SDDL_REVISION_1, &mut sd, None)
                .ok()?;
        }
        Some(Guard(sd))
    }

    fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0.0,
            bInheritHandle: false.into(),
        }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            let _ = LocalFree(Some(HLOCAL(self.0.0)));
        }
    }
}

fn primary_name() -> String {
    format!("Local\\{}_Primary_{}", prefix(), user_sid())
}

fn pipe_name() -> String {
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

/// Named event with manual reset.
pub struct Signal(pub(crate) Owned);

impl Signal {
    pub fn create(name: &str) -> Option<Signal> {
        let guard = Guard::new(&format!("D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;{})", user_sid()))?;
        let sa = guard.attributes();
        unsafe { CreateEventW(Some(&sa), true, false, &HSTRING::from(name)).ok().map(|h| Signal(Owned(h))) }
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
}

impl Primary {
    /// Nothing when another copy is running. After an update the previous one may still be closing, so it can wait.
    pub fn acquire(wait: Duration) -> Option<Primary> {
        Lock::acquire(&primary_name(), wait).map(|l| Primary { lock: Some(l) })
    }

    /// Lets a new copy start while this one is still closing.
    pub fn release(&mut self) {
        self.lock = None;
    }

    pub fn is_running() -> bool {
        Lock::is_held(&primary_name())
    }

    /// Listens for the other copies and for requests to quit, in the background.
    pub fn listen(&self, mail: Mailbox) {
        let (a, b) = (mail.clone(), mail);
        let _ =
            std::thread::Builder::new().name("atlas-quit".into()).stack_size(128 << 10).spawn(move || listen_quit(a));
        let _ =
            std::thread::Builder::new().name("atlas-pipe".into()).stack_size(128 << 10).spawn(move || listen_pipe(b));
    }
}

fn listen_quit(mail: Mailbox) {
    let signals: Vec<Signal> = quit_names().iter().filter_map(|n| Signal::create(n)).collect();
    if signals.is_empty() {
        return;
    }
    // A request sent to a copy that is already gone must not close this one.
    signals.iter().for_each(Signal::reset);
    let handles: Vec<HANDLE> = signals.iter().map(|s| s.0.0).collect();
    loop {
        let r = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
        if r.0 >= WAIT_OBJECT_0.0 + handles.len() as u32 {
            return;
        }
        signals.iter().for_each(Signal::reset);
        mail.post(Note::Quit);
        std::thread::sleep(Duration::from_millis(150));
    }
}

/// What a command from another copy asks for.
fn parse(command: &str) -> Option<Note> {
    let c = command.lines().next()?.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}' || c == '\0');
    let (verb, arg) = c.split_once(':').unwrap_or((c, ""));
    match verb.to_ascii_uppercase().as_str() {
        "QUIT" => Some(Note::Quit),
        "ACTIVATE" => Some(Note::Activate),
        "CAPTURE" => Some(Note::Capture(Mode::parse(arg))),
        "GIVEBACK" => Some(Note::GiveBack),
        _ => None,
    }
}

fn listen_pipe(mail: Mailbox) {
    let name = HSTRING::from(pipe_name());
    // The owner matters: the 1.x versions only talk to a pipe that belongs to the same person.
    let guard = Guard::new(&format!("O:{0}D:P(A;;GA;;;{0})(A;;GA;;;SY)", user_sid()));
    let mut failures = 0;
    while failures < 20 {
        let sa = guard.as_ref().map(Guard::attributes);
        let pipe = unsafe {
            CreateNamedPipeW(
                &name,
                PIPE_ACCESS_INBOUND,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                0,
                512,
                0,
                sa.as_ref().map(|s| s as *const _),
            )
        };
        if pipe.is_invalid() {
            failures += 1;
            std::thread::sleep(Duration::from_millis(250));
            continue;
        }
        failures = 0;
        let pipe = Owned(pipe);
        let connected = unsafe { ConnectNamedPipe(pipe.0, None) };
        if connected.is_err() && unsafe { GetLastError() } != ERROR_PIPE_CONNECTED {
            continue;
        }
        if let Some(n) = read_command(&pipe).as_deref().and_then(parse) {
            mail.post(n);
        }
        unsafe {
            let _ = DisconnectNamedPipe(pipe.0);
        }
    }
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
    let name = HSTRING::from(pipe_name());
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
                GENERIC_WRITE.0,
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
                break unsafe { WriteFile(h.0, Some(line.as_bytes()), None, None) }.is_ok();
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

/// Asks the running copy to close, whatever its version. The events reach a copy of another integrity level; the pipe
/// is for when there is no event to open.
pub fn ask_to_quit() -> bool {
    let mut any = false;
    for n in quit_names() {
        if let Some(s) = Signal::open(&n) {
            s.set();
            any = true;
        }
    }
    any || send("QUIT")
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
        assert!(matches!(parse("\u{feff}ACTIVATE\r\nx"), Some(Note::Activate)));
        assert!(matches!(parse("CAPTURE:Window\n"), Some(Note::Capture(Some(Mode::Window)))));
        assert!(matches!(parse("capture:fullscreen"), Some(Note::Capture(Some(Mode::FullScreen)))));
        assert!(matches!(parse("CAPTURE"), Some(Note::Capture(None))));
        assert!(parse("FORMAT C:").is_none());
        assert!(parse("").is_none());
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
