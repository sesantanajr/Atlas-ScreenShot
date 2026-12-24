//! Scheduled tasks of the application, registered directly with the Windows service: no script and no console window.

use std::path::Path;

use windows::Win32::Security::OWNER_SECURITY_INFORMATION;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::TaskScheduler::*;
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Result};

use crate::instance::user_sid;

const FOLDER: &str = "\\AtlasScreenShot";

/// What each task is for. The names are the ones of the 1.x versions, so an upgrade replaces them in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    /// Runs as the system and installs a new version when the application asks. Without a schedule of its own.
    Updater,
    /// Brings the application back when somebody signs in and, where the company requires it, every minute.
    Guardian { every_minute: bool },
    /// The same, for one person, on computers without the task of the installer.
    UserGuardian,
}

impl Task {
    fn name(self) -> &'static str {
        match self {
            Task::Updater => "AtlasScreenShot-Updater",
            Task::Guardian { .. } => "AtlasScreenShot-Guardian",
            Task::UserGuardian => "AtlasScreenShot-UserGuardian",
        }
    }

    fn xml(self, exe: &Path) -> String {
        const MINUTE: &str = "<TimeTrigger><Repetition><Interval>PT1M</Interval></Repetition>\
            <StartBoundary>2026-01-01T00:00:00</StartBoundary></TimeTrigger>";
        let (about, args, triggers, principal, limit) = match self {
            Task::Updater => (
                "Atualiza o Atlas ScreenShot em segundo plano quando o aplicativo pede.",
                "--update --silent --by-task",
                String::new(),
                "<UserId>S-1-5-18</UserId><RunLevel>HighestAvailable</RunLevel>".to_owned(),
                "PT2H",
            ),
            Task::Guardian { every_minute } => (
                "Mantém o Atlas ScreenShot disponível para quem usa este computador.",
                "--ensure-running",
                format!("<LogonTrigger/>{}", if every_minute { MINUTE } else { "" }),
                "<GroupId>S-1-5-32-545</GroupId><RunLevel>LeastPrivilege</RunLevel>".to_owned(),
                "PT5M",
            ),
            Task::UserGuardian => (
                "Mantém o Atlas ScreenShot disponível.",
                "--ensure-running",
                MINUTE.to_owned(),
                format!(
                    "<UserId>{}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel>",
                    user_sid()
                ),
                "PT5M",
            ),
        };
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\
             <Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\
             <RegistrationInfo><Author>Jornada 365</Author><Description>{about}</Description></RegistrationInfo>\
             <Triggers>{triggers}</Triggers>\
             <Principals><Principal id=\"Author\">{principal}</Principal></Principals>\
             <Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\
             <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\
             <StartWhenAvailable>true</StartWhenAvailable><AllowStartOnDemand>true</AllowStartOnDemand><Enabled>true</Enabled>\
             <Hidden>false</Hidden><ExecutionTimeLimit>{limit}</ExecutionTimeLimit><Priority>7</Priority></Settings>\
             <Actions Context=\"Author\"><Exec><Command>{}</Command><Arguments>{args}</Arguments></Exec></Actions></Task>",
            escape(&exe.to_string_lossy())
        )
    }

    /// Who may see and start it. Everybody can ask for an update, but only the system decides what is installed.
    fn sddl(self) -> &'static str {
        match self {
            Task::Updater => "D:(A;;FA;;;SY)(A;;FA;;;BA)(A;;GRGX;;;AU)",
            _ => "",
        }
    }

    fn logon(self) -> TASK_LOGON_TYPE {
        match self {
            Task::Updater => TASK_LOGON_SERVICE_ACCOUNT,
            Task::Guardian { .. } => TASK_LOGON_GROUP,
            Task::UserGuardian => TASK_LOGON_INTERACTIVE_TOKEN,
        }
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn root() -> Result<ITaskFolder> {
    atlas_ui::gfx::init_com();
    unsafe {
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let none = VARIANT::default();
        s.Connect(&none, &none, &none, &none)?;
        s.GetFolder(&BSTR::from("\\"))
    }
}

fn find(t: Task) -> Result<IRegisteredTask> {
    unsafe { root()?.GetTask(&BSTR::from(format!("{FOLDER}\\{}", t.name()))) }
}

fn submit(t: Task, exe: &Path, flags: i32) -> Result<()> {
    let text = |s: &str| if s.is_empty() { VARIANT::default() } else { VARIANT::from(s) };
    let path = BSTR::from(format!("{FOLDER}\\{}", t.name()));
    let none = VARIANT::default();
    let r = unsafe {
        root()?.RegisterTask(&path, &BSTR::from(t.xml(exe)), flags, &none, &none, t.logon(), &text(t.sddl()))
    };
    match r {
        // Checking a definition succeeds without giving back a task.
        Err(e) if e.code().is_ok() => Ok(()),
        r => r.map(|_| ()),
    }
}

/// Creates the task, or replaces it.
pub fn register(t: Task, exe: &Path) -> Result<()> {
    if t != Task::UserGuardian {
        // Anybody could have made one with this name before, and would keep the right to delete it or to turn it off.
        let owner = find(t).and_then(|x| unsafe { x.GetSecurityDescriptor(OWNER_SECURITY_INFORMATION.0 as i32) });
        if owner.is_ok_and(|o| !made_by_admins(&o)) {
            remove(t);
        }
    }
    unsafe {
        // It usually exists already.
        let _ = root()?.CreateFolder(&BSTR::from(FOLDER), &VARIANT::default());
    }
    submit(t, exe, TASK_CREATE_OR_UPDATE.0)
}

/// Whether the owner in a text of Windows (SDDL) is the system or the group of the administrators.
fn made_by_admins(sddl: &BSTR) -> bool {
    let s = String::from_utf16_lossy(sddl);
    ["O:SY", "O:BA"].iter().any(|o| s.starts_with(o))
}

pub fn is_running(t: Task) -> bool {
    unsafe { find(t).and_then(|x| x.State()) }.is_ok_and(|s| s == TASK_STATE_RUNNING)
}

/// Whether a task runs every minute. Nothing when there is no such task.
pub fn every_minute(t: Task) -> Option<bool> {
    let definition = unsafe { find(t).ok()?.Xml() }.ok()?;
    Some(repeats(&String::from_utf16_lossy(&definition)))
}

fn repeats(definition: &str) -> bool {
    definition.contains("<Interval>PT1M</Interval>")
}

pub fn exists(t: Task) -> bool {
    find(t).is_ok()
}

pub fn remove(t: Task) {
    if let Ok(r) = root() {
        unsafe {
            let _ = r.DeleteTask(&BSTR::from(format!("{FOLDER}\\{}", t.name())), 0);
            // Only succeeds when nothing else is in it.
            let _ = r.DeleteFolder(&BSTR::from(&FOLDER[1..]), 0);
        }
    }
}

/// Starts the task now.
pub fn run(t: Task) -> Result<()> {
    unsafe { find(t)?.Run(&VARIANT::default()).map(|_| ()) }
}

/// Starts the task as the person of a session.
pub fn run_in_session(t: Task, session: u32) -> Result<()> {
    unsafe { find(t)?.RunEx(&VARIANT::default(), TASK_RUN_USE_SESSION_ID.0, session as i32, &BSTR::new()).map(|_| ()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read from tasks that every Windows has.
    #[test]
    fn tells_who_made_a_task() {
        let check = |s: &str| made_by_admins(&BSTR::from(s));
        assert!(check("O:SYG:SY") && check("O:BAG:S-1-5-21-1-2-3-513"));
        assert!(!check(&format!("O:{}G:BA", user_sid())) && !check(""));
        let path = BSTR::from("\\Microsoft\\Windows\\Time Synchronization\\SynchronizeTime");
        let owner = OWNER_SECURITY_INFORMATION.0 as i32;
        // Without the right to read it, there is nothing to compare.
        if let Ok(o) = unsafe { root().unwrap().GetTask(&path).and_then(|x| x.GetSecurityDescriptor(owner)) } {
            assert!(made_by_admins(&o), "{o:?}");
        }
    }

    /// Windows gives the definition back with its own spaces and lines.
    #[test]
    fn tells_if_a_task_runs_every_minute() {
        let exe = Path::new("C:\\AtlasScreenShot.exe");
        for (t, expected) in [
            (Task::Guardian { every_minute: true }, true),
            (Task::Guardian { every_minute: false }, false),
            (Task::UserGuardian, true),
            (Task::Updater, false),
        ] {
            assert_eq!(repeats(&t.xml(exe)), expected, "{t:?}");
        }
        let kept = "<Triggers>\r\n    <LogonTrigger />\r\n    <TimeTrigger>\r\n      <Repetition>\r\n        \
                    <Interval>PT1M</Interval>\r\n      </Repetition>";
        assert!(repeats(kept));
    }

    /// The service checks the definitions without creating anything.
    #[test]
    fn windows_accepts_the_definitions() {
        let exe = Path::new("C:\\Program Files\\Atlas & Cia\\AtlasScreenShot.exe");
        for t in [
            Task::Updater,
            Task::Guardian { every_minute: false },
            Task::Guardian { every_minute: true },
            Task::UserGuardian,
        ] {
            submit(t, exe, TASK_VALIDATE_ONLY.0).unwrap_or_else(|e| panic!("{t:?}: {e}"));
        }
        // The check is a real one: a broken definition is refused.
        let bad = BSTR::from(Task::Updater.xml(exe).replace("PT2H", "two hours"));
        let none = VARIANT::default();
        let r = unsafe {
            root().unwrap().RegisterTask(
                &BSTR::from("\\AtlasTest"),
                &bad,
                TASK_VALIDATE_ONLY.0,
                &none,
                &none,
                TASK_LOGON_SERVICE_ACCOUNT,
                &none,
            )
        };
        assert!(r.unwrap_err().code().is_err());
    }
}
