//! Keeping the application running where the company asks for it, and knowing when it may close.

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use atlas_core::chosen::Chosen;
use atlas_core::policy::Policies;
use atlas_core::protection::RespawnBreaker;
use atlas_core::reg::{self, Root};
use atlas_core::settings::{self, MACHINE_KEY, Settings};
use atlas_core::{log, state, time};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};

use crate::instance::{Lock, Owned, Primary, Signal, sandbox, sandbox_name, stop_watchdog_name, watchdog_name};
use crate::{install, proc};

/// Marks of this person in the registry, shared with the 1.x versions.
const UNTIL: &str = "MaintenanceUntilUtcTicks";
const SETUP: &str = "LastSetupUtcTicks";
const SETUP_SEEN: &str = "LastSetupSeenUtcTicks";
const RELAUNCH: &str = "RelaunchAfterSetupUtcTicks";
const STARTS: &str = "StartsInVain";
pub const MAINTENANCE: &str = "MaintenanceMode";
/// The companion ends with this code when no policy asks for it any more. Same number as the companion of 1.x.
const NOT_NEEDED: u32 = 3;
const HOUR: i64 = 3600 * time::TICKS_PER_SECOND;

pub fn user_key() -> &'static str {
    static KEY: OnceLock<String> = OnceLock::new();
    KEY.get_or_init(|| {
        if sandbox() { format!("Software\\AtlasScreenShotTests\\{}", sandbox_name()) } else { MACHINE_KEY.into() }
    })
}

fn ticks(root: Root, key: &str, name: &str) -> i64 {
    reg::get_text(root, key, name).and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}

fn mark(name: &str, value: i64) {
    let _ = reg::set_text(Root::User, user_key(), name, &value.to_string());
}

/// Policies in force. The tests have theirs, but only where the company requires nothing.
pub fn policies() -> Policies {
    let real = Policies::read();
    if !sandbox() || real.any() {
        return real;
    }
    let key = |of: &str| format!("{}\\{of}", policies_of_the_tests());
    Policies::read_from((Root::User, &key("Machine")), (Root::User, &key("User")))
}

pub fn policies_of_the_tests() -> String {
    format!("{}\\Policies", user_key())
}

/// Settings in force for whoever runs this, read from the files and the registry.
pub fn settings_in_force() -> Settings {
    in_force(&policies(), &settings::load())
}

pub fn in_force(policies: &Policies, file: &settings::Loaded) -> Settings {
    policies.resolve_for(&policies.user(file), &chosen(policies, file))
}

/// What the person decided. It is only read when something depends on it.
pub fn chosen(policies: &Policies, file: &settings::Loaded) -> Chosen {
    let mut chosen = match &file.unread {
        _ if !policies.suggests() => None,
        None => state::load(),
        // One wait is enough for whoever has them.
        Some(_) => state::load_now(),
    }
    .unwrap_or_default()
    .chosen;
    if file.first_run {
        chosen.begin();
    }
    chosen
}

/// For this long, closing the application is expected and nothing brings it back.
pub fn begin_maintenance(d: Duration) {
    mark(UNTIL, time::now_ticks() + d.as_secs() as i64 * time::TICKS_PER_SECOND);
    stop_companion();
}

pub fn end_maintenance() {
    reg::delete_value(Root::User, user_key(), UNTIL);
}

/// The same for the copies of everybody, even where a policy keeps them open. Only whoever has administrator rights can say
/// it, and only on a computer where the program is installed.
pub fn let_everybody_close(d: Duration) {
    if sandbox() || !proc::is_elevated() || !reg::exists(Root::Machine, MACHINE_KEY) {
        return;
    }
    if !machine_maintenance() {
        // One that was abandoned would be new again, because what gives it a date is the last change of the key.
        reg::delete_value(Root::Machine, MACHINE_KEY, MAINTENANCE);
    }
    let until = time::now_ticks() + d.as_secs() as i64 * time::TICKS_PER_SECOND;
    let _ = reg::set_text(Root::Machine, MACHINE_KEY, UNTIL, &until.to_string());
}

/// The setup is over: the copies of everybody stay open again.
pub fn end_setup() {
    for v in [MAINTENANCE, UNTIL] {
        reg::delete_value(Root::Machine, MACHINE_KEY, v);
    }
}

/// The setup reopens the application of this person when it ends, even if it does not start with Windows.
pub fn ask_relaunch() {
    mark(RELAUNCH, time::now_ticks());
}

/// Asks the companion of this session to end.
pub fn stop_companion() {
    if let Some(s) = Signal::open(&stop_watchdog_name()) {
        s.set();
    }
}

fn machine_maintenance() -> bool {
    reg::get(Root::Machine, MACHINE_KEY, MAINTENANCE).and_then(|v| v.as_bool()).unwrap_or(false)
        && !reg::last_write(Root::Machine, MACHINE_KEY)
            .is_some_and(|marked| abandoned(marked, time::booted_ticks(), time::now_ticks()))
}

/// A setup that was cut in the middle never takes its mark away, and the packages of 1.x forget it after a change. None
/// goes on after Windows starts again, nor takes this long.
fn abandoned(marked: i64, booted: i64, now: i64) -> bool {
    marked < booted || now - marked > 2 * HOUR
}

/// The time until which an administrator lets the copies close. No setup asks for more than a moment.
fn closing_now(until: i64, now: i64) -> bool {
    until > now && until - now <= HOUR / 6
}

/// Counts this start. True when the last ones ended before the program was working and it is time to look for a newer
/// version: at the fourth start, the eighth, the sixteenth...
pub fn starts_in_vain() -> bool {
    let n = ticks(Root::User, user_key(), STARTS).clamp(0, 1 << 40) + 1;
    mark(STARTS, n);
    n >= 4 && (n as u64).is_power_of_two()
}

/// The program is working, or closed because somebody asked.
pub fn works() {
    reg::delete_value(Root::User, user_key(), STARTS);
}

/// Closing is authorized: Windows is shutting down or an installer is working.
pub fn may_close() -> bool {
    windows_ends() || maintenance()
}

fn windows_ends() -> bool {
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}

/// The marks of an installer that is working.
fn maintenance() -> bool {
    let now = time::now_ticks();
    machine_maintenance()
        || closing_now(ticks(Root::Machine, MACHINE_KEY, UNTIL), now)
        // What a person can write does not turn off what the company requires.
        || (ticks(Root::User, user_key(), UNTIL) > now && !install::protects(&policies()))
}

/// A setup finished since the last time this was asked.
fn setup_finished() -> bool {
    let done = ticks(Root::Machine, MACHINE_KEY, SETUP);
    if done <= ticks(Root::User, user_key(), SETUP_SEEN) {
        return false;
    }
    mark(SETUP_SEEN, done);
    end_maintenance();
    // Whoever signs in much later is covered by the normal start with Windows.
    time::now_ticks() - done < 12 * HOUR
}

fn relaunch_asked() -> bool {
    let t = ticks(Root::User, user_key(), RELAUNCH);
    reg::delete_value(Root::User, user_key(), RELAUNCH);
    t != 0 && time::now_ticks() - t < 6 * HOUR
}

/// What `--ensure-running` should do, apart from where the facts come from.
#[derive(Clone, Copy, Debug, Default)]
struct Facts {
    at_logon: bool,
    /// A setup has just finished.
    after_setup: bool,
    /// It is the setup itself that says so.
    reopen: bool,
    /// The person did not let the setup go on, or it met a failure.
    gave_up: bool,
    /// The settings are out of reach, and these are not the ones of the person.
    unread: bool,
    /// The application was open when the setup closed it.
    asked: bool,
    auto_start: bool,
    protected: bool,
    windows_ends: bool,
    maintenance: bool,
    running: bool,
}

/// Arguments to start the application with, or nothing to start.
fn decide(f: Facts) -> Option<&'static str> {
    if f.running || f.windows_ends || f.maintenance && !f.reopen {
        return None;
    }
    // Whoever gave the setup up finds everything as it was: closed, if it was closed.
    let wanted = f.asked || f.auto_start && !f.gave_up;
    if !wanted || !(f.at_logon || f.after_setup) {
        return f.protected.then_some("--background");
    }
    // It leaves by itself if the settings say, when they can be read, that the person does not want it.
    let unsure = f.unread && !f.asked;
    Some(match (f.after_setup, unsure) {
        (false, false) => "--background",
        (false, true) => "--background --at-logon",
        (true, false) => "--background --after-update",
        (true, true) => "--background --after-update --at-logon",
    })
}

/// Brings the application back when it should be running. Used by the scheduled tasks and by the setup, which says so
/// with `reopen`, and with `gave_up` when it changed nothing.
pub fn ensure_running(at_logon: bool, reopen: bool, gave_up: bool) -> i32 {
    let after_setup = setup_finished() | reopen;
    if reopen {
        // The setup is over even when it failed, and then there is no new date to tell. Whoever is not an administrator
        // cannot take away the marks of the computer, which end by themselves.
        end_maintenance();
        end_setup();
    }
    let asked = after_setup && relaunch_asked();
    let file = settings::load();
    let s = in_force(&policies(), &file);
    let p = s.protection();
    let args = decide(Facts {
        at_logon,
        after_setup,
        reopen,
        gave_up,
        unread: file.unread.is_some(),
        asked,
        auto_start: s.start_with_windows,
        protected: p.prevent_exit || p.watchdog,
        windows_ends: windows_ends(),
        maintenance: maintenance(),
        running: Primary::is_running(),
    });
    match args {
        None => 0,
        Some(a) if proc::start(&proc::this_exe(), a).is_some() => 0,
        Some(_) => 1,
    }
}

/// Loop of the companion process (`--watchdog`): it starts the application again when something closes it.
pub fn watch(pid: u32) -> i32 {
    let Some(_only_one) = Lock::acquire(&watchdog_name(), Duration::ZERO) else { return 0 };
    let stop = Signal::create(&stop_watchdog_name());
    let mut target = open(pid);
    let clock = Instant::now();
    let mut breaker = RespawnBreaker::new(8, Duration::from_secs(300), Duration::from_secs(300));
    let mut paused = false;
    loop {
        let policies = policies();
        let p = policies.resolve(&settings::load().settings).protection();
        if !p.watchdog {
            return NOT_NEEDED as i32;
        }
        proc::harden(p.dacl);
        let enforced = install::protects(&policies);
        if may_close() || (!enforced && stop.as_ref().is_some_and(|s| s.wait(Duration::ZERO))) {
            return 0;
        }
        if let Some(t) = &target {
            // Wakes up when the application ends; the time limit is only to notice a policy that changed.
            let ended = match &stop {
                Some(s) if !enforced => {
                    let r = unsafe { WaitForMultipleObjects(&[t.0, s.0.0], false, 30_000) };
                    r == WAIT_OBJECT_0
                }
                _ => unsafe { WaitForSingleObject(t.0, 5_000) == WAIT_OBJECT_0 },
            };
            if ended {
                target = None;
                // The setup and the end of the session close it a moment before they say so.
                std::thread::sleep(Duration::from_millis(180));
            }
            continue;
        }
        if Primary::is_running() {
            target = proc::copies_in(proc::this_exe().parent().unwrap_or("".as_ref())).into_iter().find_map(open_here);
            std::thread::sleep(Duration::from_millis(300));
            continue;
        }
        let pause = breaker.delay(clock.elapsed());
        if !pause.is_zero() && !paused {
            log::write(
                "guard",
                &format!("the application keeps closing; waiting {} s before starting it again", pause.as_secs()),
            );
            paused = true;
            let end = Instant::now() + pause;
            while Instant::now() < end && !may_close() {
                std::thread::sleep(Duration::from_millis(500));
            }
            continue;
        }
        breaker.record(clock.elapsed(), paused);
        paused = false;
        target = proc::start(&proc::this_exe(), "--background").and_then(|c| open(c.id));
        std::thread::sleep(Duration::from_millis(if target.is_some() { 450 } else { 1000 }));
    }
}

fn open(pid: u32) -> Option<Owned> {
    unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok().map(Owned) }
}

/// Only this session: with several people signed in, the copy of somebody else is not ours.
fn open_here(pid: u32) -> Option<Owned> {
    use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    let session = |p: u32| {
        let mut s = 0;
        unsafe { ProcessIdToSessionId(p, &mut s) }.ok().map(|_| s)
    };
    (session(pid).is_some() && session(pid) == session(std::process::id())).then(|| open(pid)).flatten()
}

/// Side of the application: starts the companion and replaces it if it is closed.
#[derive(Default)]
pub struct Companion {
    /// Set to end the thread that looks after it.
    stop: Option<Arc<Signal>>,
}

impl Companion {
    pub fn set(&mut self, on: bool) {
        if on == self.stop.is_some() || sandbox() {
            return;
        }
        if !on {
            if let Some(s) = self.stop.take() {
                s.set();
            }
            stop_companion();
            return;
        }
        let Some(stop) = Signal::unnamed().map(Arc::new) else { return };
        self.stop = Some(stop.clone());
        let body = move || {
            // A request to end that was meant for an earlier one.
            if let Some(s) = Signal::open(&stop_watchdog_name()) {
                s.reset();
            }
            look_after(&stop);
        };
        let _ = std::thread::Builder::new().name("atlas-companion".into()).stack_size(256 << 10).spawn(body);
    }
}

impl Drop for Companion {
    fn drop(&mut self) {
        self.set(false);
    }
}

fn look_after(stop: &Signal) {
    let clock = Instant::now();
    let mut breaker = RespawnBreaker::new(6, Duration::from_secs(60), Duration::from_secs(300));
    let mut after_pause = false;
    while !stop.wait(Duration::ZERO) {
        // One started by a scheduled task, or by a copy that was closed, is as good as ours.
        if Lock::is_held(&watchdog_name()) {
            stop.wait(Duration::from_secs(3));
            continue;
        }
        let pause = breaker.delay(clock.elapsed());
        if !pause.is_zero() && !after_pause {
            log::write("guard", "the companion keeps closing; waiting before starting it again");
            after_pause = true;
            stop.wait(pause);
            continue;
        }
        breaker.record(clock.elapsed(), after_pause);
        after_pause = false;
        let Some(c) = proc::start(&proc::this_exe(), &format!("--watchdog {}", std::process::id())) else {
            stop.wait(Duration::from_secs(30));
            continue;
        };
        loop {
            if stop.wait(Duration::from_millis(900)) {
                return;
            }
            match c.wait(Duration::ZERO) {
                None => {}
                // The policy changed a moment ago and this side has not heard yet.
                Some(NOT_NEEDED) => {
                    stop.wait(Duration::from_secs(10));
                    break;
                }
                Some(_) => break,
            }
        }
    }
}

// ---- Start with Windows -------------------------------------------------------------------------------------------

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_NAME: &str = "AtlasScreenShot";

/// What Windows starts for this person. In the sandbox it is a list of the tests, that Windows does not read.
fn run_key() -> String {
    if sandbox() { format!("{}\\Run", user_key()) } else { RUN.into() }
}

/// Makes the entry of this person match the settings in force. The one of the installer, for the whole computer, stays:
/// it starts the program with `--at-logon`, which leaves at once when the person does not want it.
pub fn sync_auto_start(s: &Settings) {
    let on = s.start_with_windows || s.protection().auto_start;
    let for_everyone = !sandbox() && reg::get(Root::Machine, RUN, RUN_NAME).is_some();
    let key = run_key();
    if on && !for_everyone {
        let line = format!("\"{}\" --background --at-logon", proc::this_exe().display());
        if reg::get_text(Root::User, &key, RUN_NAME).as_deref() != Some(&line) {
            let _ = reg::set_text(Root::User, &key, RUN_NAME, &line);
        }
    } else if reg::get(Root::User, &key, RUN_NAME).is_some() {
        reg::delete_value(Root::User, &key, RUN_NAME);
    }
}

pub fn remove_auto_start() {
    reg::delete_value(Root::User, &run_key(), RUN_NAME);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_is_brought_back() {
        let f = Facts::default();
        assert_eq!(decide(f), None, "nothing asks for it");
        assert_eq!(
            decide(Facts { auto_start: true, ..f }),
            None,
            "the minute check does not reopen what a person closed"
        );
        assert_eq!(decide(Facts { auto_start: true, at_logon: true, ..f }), Some("--background"));
        assert_eq!(decide(Facts { at_logon: true, ..f }), None, "start with Windows is off");
        let setup = Facts { after_setup: true, ..f };
        assert_eq!(decide(setup), None);
        assert_eq!(decide(Facts { asked: true, ..setup }), Some("--background --after-update"), "it was open before");
        assert_eq!(decide(Facts { auto_start: true, ..setup }), Some("--background --after-update"));
        let protected = Facts { protected: true, ..f };
        assert_eq!(decide(protected), Some("--background"));
        assert_eq!(decide(Facts { running: true, ..protected }), None);
        assert_eq!(decide(Facts { maintenance: true, ..protected }), None, "a setup is working");
        let over = Facts { reopen: true, asked: true, ..setup };
        let back = Some("--background --after-update");
        assert_eq!(decide(Facts { maintenance: true, ..over }), back, "its mark for the computer may outlive it");
        assert_eq!(decide(Facts { windows_ends: true, ..over }), None);
        let gave_up = Facts { reopen: true, gave_up: true, auto_start: true, ..setup };
        assert_eq!(decide(gave_up), None, "nothing changed, and the person had closed it");
        assert_eq!(decide(Facts { asked: true, ..gave_up }), back);
        // It leaves by itself when it can read that the person does not want it.
        let unread = Facts { unread: true, auto_start: true, ..setup };
        assert_eq!(decide(unread), Some("--background --after-update --at-logon"));
        assert_eq!(decide(Facts { asked: true, ..unread }), back);
        let entry = Facts { after_setup: false, at_logon: true, ..unread };
        assert_eq!(decide(entry), Some("--background --at-logon"));
    }

    #[test]
    fn a_setup_that_was_cut_is_over() {
        let now = 1000 * HOUR;
        assert!(!abandoned(now - HOUR / 60, now - 10 * HOUR, now), "it is working");
        assert!(abandoned(now - 3 * HOUR, now - 10 * HOUR, now), "none takes three hours");
        assert!(abandoned(now - HOUR / 2, now - HOUR / 4, now), "Windows started again after it");
    }

    #[test]
    fn a_setup_lets_everybody_close_for_a_moment() {
        let now = 1000 * HOUR;
        let minute = HOUR / 60;
        assert!(closing_now(now + minute, now), "a setup has just asked");
        assert!(!closing_now(now, now), "its time is over");
        assert!(!closing_now(0, now), "nobody asked");
        assert!(!closing_now(now + HOUR, now), "no setup asks for so long: somebody wrote it, or the clock went back");
    }

    #[test]
    fn starts_that_do_not_work_are_counted() {
        if !sandbox() {
            return;
        }
        works();
        let asked: Vec<usize> = (1..=20).filter(|_| starts_in_vain()).collect();
        assert_eq!(asked, [4, 8, 16]);
        works();
        assert!(!starts_in_vain());
        works();
    }

    #[test]
    fn requests_of_this_person_are_used_once() {
        // In the sandbox these marks live in a key of the tests.
        if !sandbox() {
            return;
        }
        assert!(!relaunch_asked());
        ask_relaunch();
        assert!(relaunch_asked());
        assert!(!relaunch_asked());
        mark(RELAUNCH, time::now_ticks() - 7 * HOUR);
        assert!(!relaunch_asked(), "too old");
        begin_maintenance(Duration::from_secs(60));
        assert!(ticks(Root::User, user_key(), UNTIL) > time::now_ticks());
        // Not against the company, for a computer or for a person. When it wants no protection, the person decides.
        for (level, policy, on) in [
            ("Machine", "PreventUserExit", 1),
            ("User", "PreventUserExit", 1),
            ("Machine", "EnableWatchdogGuardian", 0),
        ] {
            let key = format!("{}\\{level}", policies_of_the_tests());
            assert!(maintenance());
            reg::set_u32(Root::User, &key, policy, on).unwrap();
            let closes = maintenance();
            reg::delete_value(Root::User, &key, policy);
            assert_eq!(closes, on == 0, "{level}: {policy} = {on}");
        }
        end_maintenance();
        assert_eq!(ticks(Root::User, user_key(), UNTIL), 0);
        for v in [UNTIL, RELAUNCH] {
            reg::delete_value(Root::User, user_key(), v);
        }
    }
}
