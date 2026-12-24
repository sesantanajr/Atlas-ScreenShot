//! Processes: starting them, starting them for each person who is using the computer, and closing older copies.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use atlas_core::rights::{self, Security};
use windows::Win32::Foundation::*;
use windows::Win32::Security::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock};
use windows::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories};
use windows::Win32::System::RemoteDesktop::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use crate::instance::{Owned, user_sid};

/// Name of the program. Installers, scheduled tasks and policies depend on it.
pub const EXE: &str = "AtlasScreenShot.exe";

pub fn this_exe() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from(EXE))
}

pub fn is_system() -> bool {
    user_sid() == "S-1-5-18"
}

pub fn is_elevated() -> bool {
    rights::is_elevated()
}

/// The first thing that the program does.
pub fn close_the_doors() {
    unsafe {
        // Libraries come from Windows and from nowhere else. A portable copy is often opened in the folder of downloads,
        // where a web page can leave a file with the name of one of them.
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
        if is_system() {
            // Set for the whole computer, it could name a folder where everybody writes.
            std::env::remove_var(atlas_core::paths::DATA_VARIABLE);
        }
    }
}

/// Program started by this one.
pub struct Child {
    handle: Owned,
    pub id: u32,
}

impl Child {
    /// Exit code, when it ends within this time.
    pub fn wait(&self, limit: Duration) -> Option<u32> {
        unsafe {
            if WaitForSingleObject(self.handle.0, limit.as_millis().min(u32::MAX as u128 - 1) as u32) != WAIT_OBJECT_0 {
                return None;
            }
            let mut code = 0;
            GetExitCodeProcess(self.handle.0, &mut code).ok().map(|_| code)
        }
    }

    pub fn end(self) {
        unsafe {
            let _ = TerminateProcess(self.handle.0, 1);
            WaitForSingleObject(self.handle.0, 5000);
        }
    }
}

/// Command line with the program between quotes.
fn line(exe: &Path, args: &str) -> Vec<u16> {
    format!("\"{}\" {}", exe.display(), args).trim_end().encode_utf16().chain(Some(0)).collect()
}

/// Starts a program that keeps running after this one ends.
pub fn start(exe: &Path, args: &str) -> Option<Child> {
    let free = CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS;
    // Some launchers put this program in a job that ends everything with it. Leaving the job is not always allowed.
    [CREATE_BREAKAWAY_FROM_JOB | free, free].into_iter().find_map(|flags| unsafe {
        let mut cmd = line(exe, args);
        let si = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
        let mut pi = PROCESS_INFORMATION::default();
        let folder = HSTRING::from(exe.parent().unwrap_or(Path::new("")).as_os_str());
        CreateProcessW(
            &HSTRING::from(exe.as_os_str()),
            Some(PWSTR(cmd.as_mut_ptr())),
            None,
            None,
            false,
            flags,
            None,
            &folder,
            &si,
            &mut pi,
        )
        .ok()?;
        drop(Owned(pi.hThread));
        Some(Child { handle: Owned(pi.hProcess), id: pi.dwProcessId })
    })
}

/// Outcome of asking Windows for administrator rights.
pub enum Elevated {
    Started(Child),
    Refused,
    Failed(String),
}

/// Starts a program as administrator. Windows asks the person.
pub fn start_elevated(owner: HWND, exe: &Path, args: &str, visible: bool) -> Elevated {
    let (file, args) = (HSTRING::from(exe.as_os_str()), HSTRING::from(args));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        hwnd: owner,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: if visible { SW_SHOWNORMAL.0 } else { SW_HIDE.0 },
        ..Default::default()
    };
    unsafe {
        match ShellExecuteExW(&mut info) {
            Ok(()) if !info.hProcess.is_invalid() => {
                Elevated::Started(Child { handle: Owned(info.hProcess), id: GetProcessId(info.hProcess) })
            }
            Ok(()) => Elevated::Failed("the program did not start".into()),
            Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => Elevated::Refused,
            Err(e) => Elevated::Failed(e.message()),
        }
    }
}

/// Sessions with somebody signed in, including the ones that are locked or disconnected.
fn sessions() -> Vec<u32> {
    unsafe {
        let (mut list, mut n) = (std::ptr::null_mut(), 0);
        if WTSEnumerateSessionsW(None, 0, 1, &mut list, &mut n).is_err() {
            return Vec::new();
        }
        let all = std::slice::from_raw_parts(list, n as usize);
        let v = all
            .iter()
            .filter(|s| s.SessionId != 0 && (s.State == WTSActive || s.State == WTSDisconnected))
            .map(|s| s.SessionId);
        let v = v.collect();
        WTSFreeMemory(list as _);
        v
    }
}

/// Starts a program as the person of a session, without administrator rights.
fn start_in_session(session: u32, exe: &Path, args: &str) -> windows::core::Result<()> {
    unsafe {
        let mut token = HANDLE::default();
        WTSQueryUserToken(session, &mut token)?;
        let token = Owned(token);
        let mut env = std::ptr::null_mut();
        CreateEnvironmentBlock(&mut env, Some(token.0), false)?;
        let mut cmd = line(exe, args);
        let mut desktop: Vec<u16> = "winsta0\\default\0".encode_utf16().collect();
        let si = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(desktop.as_mut_ptr()),
            ..Default::default()
        };
        let mut pi = PROCESS_INFORMATION::default();
        let folder = HSTRING::from(exe.parent().unwrap_or(Path::new("")).as_os_str());
        let r = CreateProcessAsUserW(
            Some(token.0),
            &HSTRING::from(exe.as_os_str()),
            Some(PWSTR(cmd.as_mut_ptr())),
            None,
            None,
            false,
            CREATE_UNICODE_ENVIRONMENT | CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS,
            Some(env),
            &folder,
            &si,
            &mut pi,
        );
        let _ = DestroyEnvironmentBlock(env);
        r?;
        drop(Owned(pi.hThread));
        drop(Owned(pi.hProcess));
        Ok(())
    }
}

/// Starts a program for each person signed in. Only the system account may do it. Returns the sessions where it could
/// not be done.
pub fn start_for_everyone(exe: &Path, args: &str) -> Vec<u32> {
    let mut missed = Vec::new();
    for s in sessions() {
        if let Err(e) = start_in_session(s, exe, args) {
            atlas_core::log::write("setup", &format!("could not start in session {s}: {e}"));
            missed.push(s);
        }
    }
    missed
}

fn path_of(pid: u32) -> Option<PathBuf> {
    unsafe {
        let h = Owned(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
        let mut buf = vec![0u16; 1024];
        let mut n = buf.len() as u32;
        QueryFullProcessImageNameW(h.0, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n).ok()?;
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..n as usize])))
    }
}

/// Copies of the program (and of the companion of the 1.x versions) started from this folder, except this one.
pub fn copies_in(folder: &Path) -> Vec<u32> {
    let mut found = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return found };
        let snap = Owned(snap);
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap.0, &mut e).is_ok();
        while more {
            let end = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            let name = String::from_utf16_lossy(&e.szExeFile[..end]);
            let ours = name.eq_ignore_ascii_case(EXE) || name.eq_ignore_ascii_case("AtlasGuardian.exe");
            if ours
                && e.th32ProcessID != GetCurrentProcessId()
                && path_of(e.th32ProcessID).is_some_and(|p| same_folder(&p, folder))
            {
                found.push(e.th32ProcessID);
            }
            more = Process32NextW(snap.0, &mut e).is_ok();
        }
    }
    found
}

fn same_folder(file: &Path, folder: &Path) -> bool {
    let norm = |p: &Path| p.to_string_lossy().trim_end_matches('\\').to_lowercase();
    file.parent().is_some_and(|p| norm(p) == norm(folder))
}

fn session_of(pid: u32) -> u32 {
    let mut s = 0;
    // A process that has just ended is in no session.
    if unsafe { ProcessIdToSessionId(pid, &mut s) }.is_ok() { s } else { u32::MAX }
}

/// The system waits for the copies of every session, and the others only for the ones of their own.
fn waits_for(system: bool, mine: u32, theirs: u32) -> bool {
    system || mine == theirs
}

/// Waits for the copies of a folder to leave by themselves.
pub fn wait_copies_in(folder: &Path, patience: Duration) {
    let limit = Instant::now() + patience;
    let (system, mine) = (is_system(), session_of(unsafe { GetCurrentProcessId() }));
    while copies_in(folder).iter().any(|p| waits_for(system, mine, session_of(*p))) && Instant::now() < limit {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Ends the copies of a folder that did not leave by themselves.
pub fn end_copies_in(folder: &Path) -> usize {
    let left = copies_in(folder);
    for pid in &left {
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, *pid) {
                let h = Owned(h);
                let _ = TerminateProcess(h.0, 0);
                WaitForSingleObject(h.0, 5000);
            }
        }
    }
    left.len()
}

/// Security the process had before it was restricted.
static BEFORE: Mutex<Option<Vec<u64>>> = Mutex::new(None);

/// Makes it harder for a person without administrator rights to end this process, or undoes it.
pub fn harden(on: bool) {
    let Ok(mut before) = BEFORE.lock() else { return };
    if on == before.is_some() {
        return;
    }
    unsafe {
        let me = GetCurrentProcess();
        if !on {
            if let Some(b) = before.take() {
                let _ = SetKernelObjectSecurity(me, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR(b.as_ptr() as _));
            }
            return;
        }
        let mut n = 0;
        let _ = GetKernelObjectSecurity(me, DACL_SECURITY_INFORMATION.0, None, 0, &mut n);
        let mut old = vec![0u64; (n as usize).div_ceil(8).max(1)];
        let place = Some(PSECURITY_DESCRIPTOR(old.as_mut_ptr() as _));
        if GetKernelObjectSecurity(me, DACL_SECURITY_INFORMATION.0, place, (old.len() * 8) as u32, &mut n).is_err() {
            return;
        }
        // SYNCHRONIZE, READ_CONTROL and PROCESS_QUERY_LIMITED_INFORMATION. The owner (OW) would otherwise be allowed to
        // give the rights back.
        let sddl = format!("D:P(A;;0x1FFFFF;;;SY)(A;;0x1FFFFF;;;BA)(A;;0x121000;;;{})(A;;0x121000;;;OW)", user_sid());
        if let Some(s) = Security::new(&sddl)
            && SetKernelObjectSecurity(me, DACL_SECURITY_INFORMATION, s.descriptor()).is_ok()
        {
            *before = Some(old);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_programs_and_reads_their_exit_code() {
        let cmd = PathBuf::from(std::env::var("SystemRoot").unwrap()).join("System32\\cmd.exe");
        let c = start(&cmd, "/c exit 7").unwrap();
        assert_eq!(c.wait(Duration::from_secs(20)), Some(7));
        assert!(start(Path::new("C:\\does\\not\\exist.exe"), "").is_none());
    }

    #[test]
    fn folders_are_compared_without_case() {
        assert!(same_folder(
            Path::new("C:\\Program Files\\Atlas ScreenShot\\x.exe"),
            Path::new("c:\\program files\\atlas screenshot\\")
        ));
        assert!(!same_folder(
            Path::new("C:\\Program Files\\Atlas ScreenShot\\a\\x.exe"),
            Path::new("C:\\Program Files\\Atlas ScreenShot")
        ));
        assert!(copies_in(&std::env::temp_dir()).is_empty());
    }

    #[test]
    fn who_asks_in_the_name_of_a_person_does_not_wait_for_the_system() {
        assert!(waits_for(true, 0, 3), "the system waits for everybody, also for the copy that asks in their name");
        assert!(waits_for(false, 3, 3));
        assert!(!waits_for(false, 3, 0), "each one would be waiting for the other");
    }

    /// Rights that somebody else with the same account gets over this process.
    fn can_end_me() -> bool {
        unsafe { OpenProcess(PROCESS_TERMINATE, false, GetCurrentProcessId()).map(Owned).is_ok() }
    }

    #[test]
    fn hardening_can_be_undone() {
        // An administrator keeps every right.
        if is_elevated() {
            return;
        }
        assert!(can_end_me());
        harden(true);
        assert!(!can_end_me());
        harden(true);
        harden(false);
        assert!(can_end_me());
    }
}
