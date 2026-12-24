//! Installs new versions by itself, without windows or questions.
//!
//! * A copy of one person (portable or installed for that person) replaces its own file. The new program has to answer
//!   before it takes the place of this one, and has to open afterwards: otherwise the previous one comes back.
//! * The copy of the whole computer asks a task of the installer, which runs as the system. That task obeys only the
//!   administrator of the computer and the published release, never the person who started it.

use std::fs::File;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use atlas_core::http::{Fetch, NetError, WinHttp};
use atlas_core::policy::Policies;
use atlas_core::reg::{self, Root};
use atlas_core::settings::{MACHINE_KEY, Settings, UpdateMode, factory};
use atlas_core::state::{self, State};
use atlas_core::update::{self, Download, Package, Release, Source, UpdateError};
use atlas_core::version::is_newer;
use atlas_core::{crypto, files, log, paths, time};
use windows::Win32::Foundation::{ERROR_SHARING_VIOLATION, HWND};
use windows::Win32::Storage::FileSystem::{DELETE, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE};

use crate::instance::{Lock, Signal, Turn, sandbox};
use crate::model::{Installed, Model, VERSION, version};
use crate::proc::{self, EXE, Elevated};
use crate::{guard, install, tasks, zip};

/// News of an update, for the interface.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Answer of a check. Nothing means that this is the newest version.
    Checked(Result<Option<Release>, String>),
    /// Part of the download that is done, from 0 to 1.
    Progress(f32),
    /// Windows is installing something else and this version goes next. Nobody has to be without the program until then.
    Waiting,
    /// The installer of Windows took over; it asks this program to close when it needs to.
    Installing,
    /// The new program is in its place: this one has to leave and hand over to it.
    Swapped(Swap),
    /// This version is installed. The file of this program is only replaced when Windows starts again.
    AfterRestart(String),
    Failed {
        why: String,
        retry: bool,
        needs_admin: bool,
    },
}

impl Step {
    fn failed(e: &UpdateError) -> Step {
        Step::Failed { why: e.to_string(), retry: e.retryable(), needs_admin: false }
    }
}

pub fn network() -> Result<Box<dyn Fetch>, UpdateError> {
    if let Some(f) = test_releases() {
        return Ok(Box::new(Folder(f)));
    }
    match WinHttp::new(&format!("AtlasScreenShot/{VERSION}")) {
        Ok(n) => Ok(Box::new(n)),
        Err(e) => Err(UpdateError::Network(e.to_string())),
    }
}

/// Folder that stands for the page of the releases in the tests. The published program does not know it.
pub fn test_releases() -> Option<PathBuf> {
    if cfg!(debug_assertions) && sandbox() { std::env::var_os("ATLAS_TEST_RELEASES").map(PathBuf::from) } else { None }
}

/// Releases in a folder: the files and a `latest.txt` with the number of the version.
struct Folder(PathBuf);

impl Folder {
    fn file(&self, url: &str) -> PathBuf {
        self.0.join(url.rsplit('/').next().unwrap_or_default())
    }
}

fn not_there(_: std::io::Error) -> NetError {
    NetError::Status(404)
}

impl Fetch for Folder {
    fn final_url(&self, url: &str) -> Result<String, NetError> {
        let v = std::fs::read_to_string(self.0.join("latest.txt")).map_err(not_there)?;
        Ok(url.replace("/latest", &format!("/tag/v{}", v.trim())))
    }

    fn get_text(&self, url: &str) -> Result<String, NetError> {
        std::fs::read_to_string(self.file(url)).map_err(not_there)
    }

    fn download(
        &self,
        url: &str,
        to: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
    ) -> Result<(), NetError> {
        let n = std::fs::copy(self.file(url), to).map_err(not_there)?;
        progress(n, Some(n));
        Ok(())
    }
}

/// Updates are turned off, by the person or by the company.
pub fn is_off(s: &Settings) -> bool {
    !s.enable_auto_update || s.auto_update_mode == UpdateMode::Off
}

/// New versions are installed without asking anybody.
pub fn is_automatic(s: &Settings) -> bool {
    !is_off(s) && s.auto_update_mode == UpdateMode::Auto
}

/// The company turned them off: nobody looks for a new version by hand either.
pub fn is_forbidden(m: &Model) -> bool {
    (!m.now.enable_auto_update && m.policies.locks("EnableAutoUpdate"))
        || (m.now.auto_update_mode == UpdateMode::Off && m.policies.locks("AutoUpdateMode"))
}

/// Newest release, when it is newer than this program.
pub fn check(net: &dyn Fetch, s: &Settings) -> Result<Option<Release>, UpdateError> {
    let source = Source::parse(&s.custom_update_url)
        .ok_or_else(|| UpdateError::Verification("the address of the updates in the policies is not valid".into()))?;
    let r = update::latest(net, &source)?;
    Ok(is_newer(&r.version, version()).then_some(r))
}

pub fn check_step(s: &Settings) -> Step {
    Step::Checked(network().and_then(|n| check(&*n, s)).map_err(|e| e.to_string()))
}

/// Turns received bytes into a few progress reports, instead of thousands.
fn progress(say: &dyn Fn(Step)) -> impl FnMut(u64, Option<u64>) -> bool + '_ {
    let mut last = -1.0;
    move |done, total| {
        let p = total.map_or(0.0, |t| done as f32 / t.max(1) as f32);
        if p - last >= 0.01 {
            last = p;
            say(Step::Progress(p));
        }
        true
    }
}

fn io(what: &str, e: std::io::Error) -> UpdateError {
    // A folder without permission will not have it in an hour either.
    let retry = e.kind() != std::io::ErrorKind::PermissionDenied;
    UpdateError::Install(format!("{what}: {e}"), retry)
}

/// Antivirus programs hold a new file for a moment to look at it.
fn patiently<R>(f: impl FnMut() -> std::io::Result<R>) -> std::io::Result<R> {
    files::patiently(12, Duration::from_millis(250), f)
}

// ---- Copy of one person -------------------------------------------------------------------------------------------

/// New program already in the place of this one, which waits under another name.
#[derive(Clone, Debug, PartialEq)]
pub struct Swap {
    pub version: String,
    pub exe: PathBuf,
    pub old: PathBuf,
}

/// Downloads a release, verifies it, tries the new program and puts it in the place of `exe`.
pub fn swap(
    net: &dyn Fetch,
    release: &Release,
    exe: &Path,
    staging: &Path,
    keys: &[Vec<u8>],
    say: &dyn Fn(Step),
) -> Result<Swap, UpdateError> {
    update::clean_downloads(staging);
    let d = update::download(net, release, Package::Portable, staging, keys, &mut progress(say))?;
    let result = (|| {
        // Read from the same open file that was verified.
        let bytes = zip::read_file(&d.file, EXE, 256 << 20).map_err(UpdateError::Verification)?;
        let fresh = d.folder.join(EXE);
        std::fs::write(&fresh, bytes).map_err(|e| io("could not write the new version", e))?;
        answers(&fresh, &release.version).map_err(|e| UpdateError::Install(e, true))?;
        replace(&fresh, exe).map(|old| Swap { version: release.version.clone(), exe: exe.into(), old })
    })();
    let folder = d.folder.clone();
    drop(d);
    let _ = std::fs::remove_dir_all(folder);
    result
}

/// Runs a program once. It has to say its version.
fn answers(exe: &Path, version: &str) -> Result<(), String> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut child = patiently(|| {
        Command::new(exe)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
    })
    .map_err(|e| format!("Windows did not start the new version: {e}"))?;
    let limit = Instant::now() + Duration::from_secs(20);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < limit => std::thread::sleep(Duration::from_millis(40)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("the new version did not answer".into());
            }
        }
    }
    let mut out = String::new();
    if let Some(mut o) = child.stdout.take() {
        let _ = o.read_to_string(&mut out);
    }
    if out.trim() == version { Ok(()) } else { Err(format!("the new version answered “{}”", out.trim())) }
}

/// Puts `fresh` in the place of `exe`, which may be running. Returns the new name of the previous file.
fn replace(fresh: &Path, exe: &Path) -> Result<PathBuf, UpdateError> {
    let beside = |suffix: &str| {
        let mut n = exe.file_name().unwrap_or(EXE.as_ref()).to_owned();
        n.push(suffix);
        exe.with_file_name(n)
    };
    let (new, old) = (beside(".new"), beside(&format!(".{}.old", time::now_ticks())));
    // Copied first: the download may be on another disk, and from here on there are only quick changes of name.
    paths::copy_to_disk(fresh, &new)
        .map_err(|e| io("there is no permission to write in the folder of the program", e))?;
    let r = patiently(|| std::fs::rename(exe, &old)).and_then(|()| {
        patiently(|| std::fs::rename(&new, exe)).inspect_err(|_| {
            let _ = std::fs::rename(&old, exe);
        })
    });
    match r {
        Ok(()) => Ok(old),
        Err(e) => {
            let _ = std::fs::remove_file(&new);
            Err(io("could not replace the program", e))
        }
    }
}

impl Swap {
    /// The previous program goes back to its place.
    pub fn undo(&self) -> std::io::Result<()> {
        let bad = self.exe.with_extension("exe.bad.old");
        let _ = std::fs::remove_file(&bad);
        patiently(|| std::fs::rename(&self.exe, &bad))?;
        patiently(|| std::fs::rename(&self.old, &self.exe))?;
        let _ = std::fs::remove_file(&bad);
        Ok(())
    }

    /// Starts the new version and waits until it says that it is working. If it does not, the previous one returns.
    /// To be called when this process has already let go of everything that only one copy can have.
    pub fn hand_over(&self, patience: Duration) -> bool {
        let me = std::process::id();
        let signal = Signal::create(&ready_name(me));
        let child = proc::start(&self.exe, &format!("--background --after-update --confirm {me}"));
        let limit = Instant::now() + patience;
        let works = match (&child, &signal) {
            (None, _) => false,
            (Some(_), None) => true,
            (Some(c), Some(s)) => loop {
                if s.wait(Duration::from_millis(200)) {
                    break true;
                }
                if c.wait(Duration::ZERO).is_some() || Instant::now() > limit {
                    break false;
                }
            },
        };
        if works {
            return true;
        }
        log::write("update", &format!("version {} did not open; going back to {VERSION}", self.version));
        if let Some(c) = child {
            c.end();
        }
        if let Err(e) = self.undo() {
            log::write("update", &format!("could not go back: {e}"));
        }
        if let Some(s) = state::load() {
            let _ = state::save(&State { broken_version: self.version.clone(), ..s });
        }
        proc::start(&self.exe, "--background --after-update");
        false
    }
}

fn ready_name(pid: u32) -> String {
    format!("Local\\AtlasScreenShot_UpdateOk_{pid}")
}

/// Tells the previous version, which is waiting, that this one is working.
pub fn confirm(pid: u32) {
    if let Some(s) = Signal::open(&ready_name(pid)) {
        s.set();
    }
}

/// Whether a portable copy of 1.x has just put this one in its place: it keeps itself beside, with this name.
pub fn left_by_one(exe: &Path) -> bool {
    exe.with_extension("exe.old").exists()
}

/// Deletes the files that earlier updates left beside the program, from 1.x too.
pub fn clean_leftovers(exe: &Path) {
    let Some(list) = exe.parent().and_then(|d| std::fs::read_dir(d).ok()) else { return };
    // A portable copy may have any name.
    let own = exe.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    for e in list.flatten() {
        let n = e.file_name().to_string_lossy().to_lowercase();
        let ours = [&*own, "atlasscreenshot.exe", "atlasguardian.exe"].iter().any(|p| n.starts_with(p));
        if ours && (n.ends_with(".old") || n.ends_with(".new")) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// The last starts of this version did not work, so the interface never had the chance to look for a newer one. True
/// when it is already in the place of this one, and open.
pub fn rescue(s: &Settings, background: bool) -> bool {
    if is_off(s) || s.auto_update_mode != UpdateMode::Auto {
        return false;
    }
    log::write("update", &format!("the last starts of {VERSION} did not work; looking for a newer version"));
    let exe = proc::this_exe();
    let found = if install::kind() == Installed::Machine {
        tasks::run(tasks::Task::Updater).map(|()| None).map_err(|e| UpdateError::Install(e.message(), true))
    } else {
        let broken = state::load().unwrap_or_default().broken_version;
        network().and_then(|net| match check(&*net, s)?.filter(|r| r.version != broken) {
            None => Ok(None),
            Some(r) => swap(&*net, &r, &exe, &paths::updates_dir(), &update::trusted_keys(), &|_| {}).map(Some),
        })
    };
    match found {
        Ok(None) => false,
        Ok(Some(_)) => {
            guard::works();
            proc::start(&exe, if background { "--background --after-update" } else { "--after-update" }).is_some()
        }
        Err(e) => {
            log::write("update", &e.to_string());
            false
        }
    }
}

// ---- Copy of the whole computer -----------------------------------------------------------------------------------

/// One update of the whole computer at a time.
const TURN: &str = "Global\\AtlasScreenShot_Updater";

const STATUS_KEY: &str = "Software\\AtlasScreenShot\\Updater";

/// What the task of the system said last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub state: String,
    pub version: String,
    pub message: String,
    pub ran: i64,
    pub percent: u32,
}

pub fn status() -> Status {
    let v = reg::values(Root::Machine, STATUS_KEY);
    let text = |n: &str| v.text(n).unwrap_or_default();
    Status {
        state: text("State"),
        version: text("Version"),
        message: text("Message"),
        ran: time::Date::parse_iso(&text("LastRunUtc")).map_or(0, |d| d.ticks()),
        percent: v.int("Percent").unwrap_or(0) as u32,
    }
}

/// Only the system and administrators can write there. 1.2.7 reads the same values.
fn record(state: &str, version: &str, message: &str, log_file: Option<&Path>) {
    if sandbox() {
        return;
    }
    let short: String = message.chars().take(600).collect();
    let set = |n: &str, v: &str| {
        let _ = reg::set_text(Root::Machine, STATUS_KEY, n, v);
    };
    set("State", state);
    set("Version", version);
    set("Message", &short);
    if let Some(l) = log_file {
        set("LogPath", &l.to_string_lossy());
    }
    set("LastRunUtc", &time::utc_now().iso());
}

fn record_percent(p: u32) {
    if !sandbox() {
        let _ = reg::set_u32(Root::Machine, STATUS_KEY, "Percent", p);
        let _ = reg::set_text(Root::Machine, STATUS_KEY, "LastRunUtc", &time::utc_now().iso());
    }
}

/// The program is not on this computer any more, and nothing about its updates stays there.
pub fn forget() {
    reg::delete_tree(Root::Machine, STATUS_KEY);
    // The setup leaves a key that has something inside.
    if reg::values(Root::Machine, MACHINE_KEY).is_empty() && reg::subkeys(Root::Machine, MACHINE_KEY).is_empty() {
        reg::delete_tree(Root::Machine, MACHINE_KEY);
    }
}

/// The setup of this version ended. The updater of 1.x is closed by the setup before it can write how it went.
pub fn setup_done() {
    if status().state == "installing" {
        record("installed", VERSION, "", None);
    }
}

/// A package that failed is not downloaded again for a day.
fn is_blocked(version: &str) -> bool {
    let v = reg::values(Root::Machine, STATUS_KEY);
    blocked(
        &v.text("BlockedVersion").unwrap_or_default(),
        &v.text("BlockedUntilUtcTicks").unwrap_or_default(),
        version,
        time::now_ticks(),
    )
}

fn blocked(blocked_version: &str, until: &str, version: &str, now: i64) -> bool {
    blocked_version.eq_ignore_ascii_case(version) && until.trim().parse().is_ok_and(|t: i64| now < t)
}

fn block(version: &str) {
    if !sandbox() {
        let _ = reg::set_text(Root::Machine, STATUS_KEY, "BlockedVersion", version);
        let until = time::now_ticks() + 24 * 3600 * time::TICKS_PER_SECOND;
        let _ = reg::set_text(Root::Machine, STATUS_KEY, "BlockedUntilUtcTicks", &until.to_string());
    }
}

/// How the answer of the task looks to a person who is waiting for a version.
fn read_status(s: &Status, asked_at: i64) -> Option<Step> {
    // The clock of the marks is the same as ours; a second covers the rounding.
    if s.ran < asked_at - time::TICKS_PER_SECOND {
        return None;
    }
    let failed = |retry| Step::Failed { why: s.message.clone(), retry, needs_admin: false };
    Some(match s.state.as_str() {
        "checking" => Step::Progress(0.0),
        "downloading" => Step::Progress(s.percent.min(100) as f32 / 100.0),
        "waiting" => Step::Waiting,
        // The setup ended and left something to say.
        "installed" if !s.message.is_empty() => Step::AfterRestart(s.version.clone()),
        "installing" | "installed" => Step::Installing,
        "failed" => failed(true),
        "skipped" | "up-to-date" => failed(false),
        // The system does not do it by itself in this computer. An administrator still can.
        "disabled" => Step::Failed { why: s.message.clone(), retry: false, needs_admin: true },
        _ => return None,
    })
}

/// Asks the task of the installer for an update and follows it until the setup closes this program.
pub fn by_task(say: &dyn Fn(Step)) -> Step {
    // Protection comes from the same task, in a run of its own.
    install::ask_for_protection(install::protects(&guard::policies()), false);
    let asked_at = time::now_ticks();
    let ask = || tasks::run(tasks::Task::Updater).map_err(|e| e.message());
    if let Err(why) = ask() {
        log::write("update", &format!("the task of the installer did not start: {why}"));
        return Step::Failed { why, retry: false, needs_admin: true };
    }
    let ask_again = || {
        if !tasks::is_running(tasks::Task::Updater) {
            let _ = ask();
        }
    };
    follow(|| read_status(&status(), asked_at), ask_again, say, Duration::from_millis(700))
}

/// Says what the task is doing until there is nothing else to wait for.
fn follow(hear: impl Fn() -> Option<Step>, ask_again: impl Fn(), say: &dyn Fn(Step), pause: Duration) -> Step {
    let (mut heard, mut last, mut looks) = (Instant::now(), None, 0);
    loop {
        std::thread::sleep(pause);
        looks += 1;
        // One run does one thing, and somebody else may have asked the same task for protection at that moment.
        if looks == 15 && last.is_none() {
            ask_again();
        }
        let now = hear();
        if now != last
            && let Some(step) = now.clone()
        {
            heard = Instant::now();
            if matches!(step, Step::Failed { .. } | Step::AfterRestart(_)) {
                return step;
            }
            say(step);
            last = now;
        }
        let limit = if matches!(last, Some(Step::Waiting | Step::Installing)) { 45 * 60 } else { 5 * 60 };
        if heard.elapsed() > Duration::from_secs(limit) {
            return Step::Failed {
                why: "the updater of the system stopped answering".into(),
                retry: true,
                needs_admin: false,
            };
        }
    }
}

fn msiexec() -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32\\msiexec.exe")
}

/// Windows Installer holds it while it changes the computer, for whoever asked.
const INSTALLER: &str = "Global\\_MSIExecute";

/// Waits while `busy`, looking every `pause`, and says so each time, because somebody may begin to listen later. False
/// when the time ends before our turn comes.
fn wait_for_turn(busy: impl Fn() -> bool, say: impl Fn(), pause: Duration, limit: Duration) -> bool {
    let end = Instant::now() + limit;
    while busy() {
        if Instant::now() > end {
            return false;
        }
        say();
        std::thread::sleep(pause);
    }
    true
}

/// Somebody is reading the program and lets nobody replace it, as an inventory or a script of the company does.
fn is_held(exe: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    let all = (FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).0;
    let as_the_installer = std::fs::OpenOptions::new().access_mode(DELETE.0).share_mode(all).open(exe);
    as_the_installer.is_err_and(|e| e.raw_os_error() == Some(ERROR_SHARING_VIOLATION.0 as i32))
}

const AFTER_RESTART: &str = "It takes the place of the previous version when Windows restarts.";

fn after_restart(version: &str) -> String {
    format!("v{version} is installed. {AFTER_RESTART}")
}

/// This program only closes when the package that is being installed is its own.
fn wait_for_installer(say: impl Fn()) {
    wait_for_turn(|| Lock::is_held(INSTALLER), say, Duration::from_secs(1), Duration::from_secs(30 * 60));
}

/// The number is the one of this version and the program is not: what waited for Windows to start never took its place.
/// Windows Installer has it already, and without being told it would copy nothing. See AGAIN in the package.
fn install_again(version: &str) -> bool {
    install::registered().as_deref() == Some(version)
}

fn msi_args(msi: &Path, quiet: bool, log_file: &Path, again: bool) -> String {
    let ui = if quiet { "/qn" } else { "/passive" };
    let again = if again { " AGAIN=1 REINSTALLMODE=amus" } else { "" };
    format!("/i \"{}\" {ui} /norestart /l*v \"{}\"{again}", msi.display(), log_file.display())
}

/// What there is to say about the code of the installer. With 3010 something waits for Windows to start again, and only
/// when it is the program (`waits`) somebody has to know it.
fn said(code: u32, waits: bool, log_file: &Path) -> String {
    match code {
        3010 if waits => AFTER_RESTART.into(),
        _ if update::msi_result(code).0 => String::new(),
        _ => format!("msiexec {code}. Log: {}", log_file.display()),
    }
}

fn msi_log(version: &str) -> PathBuf {
    let dir = paths::logs_dir();
    let _ = std::fs::create_dir_all(&dir);
    let now = time::utc_now();
    dir.join(format!("msi-update-{version}-{}{}.log", now.ymd().replace('-', ""), now.hms('-').replace('-', "")))
}

/// Without the task: this program downloads the installer and Windows asks for an administrator.
pub fn with_permission(owner: isize, release: &Release, say: &dyn Fn(Step)) -> Step {
    let net = match network() {
        Ok(n) => n,
        Err(e) => return Step::failed(&e),
    };
    let staging = paths::updates_dir();
    update::clean_downloads(&staging);
    let keys = update::trusted_keys();
    let d = match update::download(&*net, release, Package::Msi, &staging, &keys, &mut progress(say)) {
        Ok(d) => d,
        Err(e) => return Step::failed(&e),
    };
    wait_for_installer(|| say(Step::Waiting));
    guard::begin_maintenance(Duration::from_secs(30 * 60));
    guard::ask_relaunch();
    let log_file = msi_log(&release.version);
    let elevated = proc::is_elevated();
    let args = msi_args(&d.path, elevated, &log_file, install_again(&release.version));
    let started = if elevated {
        proc::start(&msiexec(), &args).map_or(Elevated::Failed("msiexec did not start".into()), Elevated::Started)
    } else {
        proc::start_elevated(HWND(owner as _), &msiexec(), &args, true)
    };
    // Until an administrator says yes nothing happens, and this program does not close.
    if matches!(started, Elevated::Started(_)) {
        say(Step::Installing);
    }
    let (why, retry) = match started {
        Elevated::Started(c) => match c.wait(Duration::from_secs(45 * 60)) {
            Some(3010) if install::after_restart().is_some() => return Step::AfterRestart(release.version.clone()),
            // The setup closes this program before it ends, so this line is rarely reached.
            Some(code) if update::msi_result(code).0 => return Step::Installing,
            Some(code) => (format!("msiexec {code}"), update::msi_result(code).1),
            None => ("the setup is still running after 45 minutes".into(), false),
        },
        Elevated::Refused => (crate::strings::t(crate::strings::T::UpdateRefused).to_owned(), true),
        Elevated::Failed(e) => (e, true),
    };
    guard::end_maintenance();
    Step::Failed { why, retry, needs_admin: true }
}

// ---- Command line and task of the system --------------------------------------------------------------------------

/// The system never installs a new version on this computer.
pub fn is_off_for_the_computer() -> bool {
    is_off(&machine_settings())
}

/// Settings that decide for the whole computer. Nothing that a person without rights can write takes part.
fn machine_settings() -> Settings {
    Policies::read_machine().resolve(&factory())
}

fn say_line(ok: bool, s: &str) -> i32 {
    if ok {
        println!("{s}")
    } else {
        eprintln!("{s}")
    }
    !ok as i32
}

/// `--update`: checks and installs without any window. The answers and their texts are the ones of 1.2.7.
pub fn command(silent: bool, asked_by_task: bool) -> i32 {
    let elevated = proc::is_elevated();
    let for_everyone = install::kind() == Installed::Machine;
    // Two at the same time (the task and a management tool) would fight for the installer of Windows.
    let turn = elevated.then(|| Turn::of_the_computer(TURN, Duration::ZERO));
    if matches!(turn, Some(Turn::Taken)) {
        return say_line(true, "Another update is already running.");
    }
    // Any program of any person can start the task. When what it wants is protection, nobody is expecting an update.
    if elevated && for_everyone && install::settle_guardian() && asked_by_task {
        return say_line(true, "The task that keeps the application open follows the policies again.");
    }
    let s = if elevated && for_everyone { machine_settings() } else { guard::settings_in_force() };
    let note = |state: &str, version: &str, message: &str| {
        if elevated {
            record(state, version, message, None);
        }
    };
    if is_off(&s) {
        note("disabled", VERSION, "Updates disabled by policy.");
        return say_line(true, "Updates disabled by policy.");
    }
    if for_everyone && let Some(v) = install::after_restart() {
        note("installed", &v, AFTER_RESTART);
        return say_line(true, &after_restart(&v));
    }
    note("checking", VERSION, "");
    let found = network().and_then(|n| check(&*n, &s).map(|r| (n, r)));
    let (net, release) = match found {
        Err(e) => {
            note("failed", VERSION, &e.to_string());
            return say_line(false, &e.to_string());
        }
        Ok((_, None)) => {
            let m = format!("Up to date (v{VERSION}).");
            note("up-to-date", VERSION, &m);
            return say_line(true, &m);
        }
        Ok((n, Some(r))) => (n, r),
    };
    let target = release.version.clone();
    if elevated && is_blocked(&target) {
        let m = format!("v{target} failed verification recently; it is not downloaded again before 24 hours.");
        note("skipped", &target, &m);
        return say_line(false, &m);
    }
    if !for_everyone {
        return match swap(&*net, &release, &proc::this_exe(), &paths::updates_dir(), &update::trusted_keys(), &|_| {}) {
            Ok(_) => {
                note("installed", &target, "");
                restart_running_copy();
                say_line(true, &format!("Updated to v{target}."))
            }
            Err(e) => {
                note("failed", &target, &e.to_string());
                say_line(false, &e.to_string())
            }
        };
    }
    if !elevated {
        // Whoever has no administrator rights can still ask the task of the installer.
        return match by_task(&|_| {}) {
            Step::Failed { needs_admin: true, .. } if !silent => match with_permission(0, &release, &|_| {}) {
                Step::Failed { why, .. } => say_line(false, &why),
                Step::AfterRestart(v) => say_line(true, &after_restart(&v)),
                _ => say_line(true, &format!("Updated to v{target}.")),
            },
            Step::Failed { why, .. } => say_line(false, &why),
            Step::AfterRestart(v) => say_line(true, &after_restart(&v)),
            _ => say_line(true, &format!("Updated to v{target}.")),
        };
    }
    note("downloading", &target, "");
    let mut last = 0;
    let mut report = |done: u64, total: Option<u64>| {
        let p = total.map_or(0, |t| (done * 100 / t.max(1)) as u32);
        if p >= last + 5 {
            last = p;
            record_percent(p);
        }
        true
    };
    let staging = paths::updates_dir();
    update::clean_downloads(&staging);
    let d = match update::download(&*net, &release, Package::Msi, &staging, &update::trusted_keys(), &mut report) {
        Ok(d) => d,
        Err(e) => {
            if !e.retryable() {
                block(&target);
            }
            note("failed", &target, &e.to_string());
            return say_line(false, &e.to_string());
        }
    };
    match hand_to_helper(&d, &target) {
        Ok(()) => say_line(true, &format!("Installing v{target}.")),
        // Without the helper this program runs the setup itself, which ends it halfway: the result is not recorded.
        Err(e) => {
            log::write("update", &format!("the helper did not start: {e}"));
            apply(&d.file, &d.path, &target)
        }
    }
}

/// The program in Program Files cannot run while it is replaced, so a copy of it runs the setup from the folder of the
/// download, where only the system can write.
fn hand_to_helper(d: &Download, version: &str) -> Result<(), String> {
    let helper = d.folder.join("AtlasUpdate.exe");
    std::fs::copy(proc::this_exe(), &helper).map_err(|e| e.to_string())?;
    let hash = crypto::sha256_reader(&mut (&d.file)).map_err(|e| e.to_string())?;
    let args = format!("--apply-setup \"{}\" --expect {version} --sha256 {}", d.path.display(), crypto::hex(&hash));
    let c = proc::start(&helper, &args).ok_or("it could not be created")?;
    // Long enough to see that it did not die at once (blocked by an application control policy, for example).
    match c.wait(Duration::from_secs(2)) {
        Some(code) if code != 0 => Err(format!("it ended with code {code}")),
        _ => Ok(()),
    }
}

/// `--apply-setup`: the helper. Checks the installer again and runs it.
pub fn apply_setup(msi: &Path, version: &str, sha256: &str) -> i32 {
    use std::os::windows::fs::OpenOptionsExt;
    if !proc::is_elevated() {
        return 1;
    }
    // Whoever started this program is about to let go of it.
    let turn = Turn::of_the_computer(TURN, Duration::from_secs(60));
    if matches!(turn, Turn::Taken) {
        log::write("update", "another update is already running");
        return 1;
    }
    // Others may read it, and nobody may change it from here on.
    let checked = std::fs::OpenOptions::new().read(true).share_mode(1).open(msi).and_then(|mut f| {
        let h = crypto::sha256_reader(&mut f)?;
        Ok((f, crypto::hex(&h).eq_ignore_ascii_case(sha256)))
    });
    match checked {
        Ok((f, true)) => apply(&f, msi, version),
        Ok(_) => {
            block(version);
            record("failed", version, "the installer changed after it was verified", None);
            1
        }
        Err(e) => {
            record("failed", version, &e.to_string(), None);
            1
        }
    }
}

/// Runs the installer, records how it went and makes sure that the application comes back.
fn apply(_held_open: &File, msi: &Path, version: &str) -> i32 {
    #[derive(PartialEq)]
    enum No {
        Program,
        Answer,
        Restart(String),
    }
    let log_file = msi_log(version);
    let run = || {
        let next = "Windows is installing something else. This version goes next.";
        wait_for_installer(|| record("waiting", version, next, Some(&log_file)));
        let exe = install::machine_exe().ok_or(No::Program)?;
        // It may have been this same version, from whoever manages the computer.
        if answers(&exe, version).is_ok() {
            return Ok(0);
        }
        if let Some(v) = install::after_restart() {
            return Err(No::Restart(v));
        }
        // Reading takes a moment. If the setup begins before it ends, the new version waits for Windows to start again.
        let reading = "Another program is reading AtlasScreenShot.exe. This version goes next.";
        let say = || record("waiting", version, reading, Some(&log_file));
        wait_for_turn(|| is_held(&exe), say, Duration::from_secs(1), Duration::from_secs(10 * 60));
        let now = "msiexec started; the setup closes Atlas ScreenShot and installs the new version.";
        record("installing", version, now, Some(&log_file));
        let setup = proc::start(&msiexec(), &msi_args(msi, true, &log_file, install_again(version)));
        setup.and_then(|c| c.wait(Duration::from_secs(45 * 60))).ok_or(No::Answer)
    };
    let mut end = run();
    // Another installation began between one thing and the other.
    for _ in 0..10 {
        if end != Ok(1618) {
            break;
        }
        std::thread::sleep(Duration::from_secs(10));
        end = run();
    }
    let ok = match end {
        Ok(c) => {
            let (ok, retry) = update::msi_result(c);
            if !ok && !retry {
                block(version);
            }
            let m = said(c, install::after_restart().is_some(), &log_file);
            record(if ok { "installed" } else { "failed" }, version, &m, Some(&log_file));
            ok
        }
        // What was being installed took this program away: somebody removed it, and does not want it back.
        Err(No::Program) => {
            forget();
            return 0;
        }
        // Whoever manages the computer installed one while this one waited.
        Err(No::Restart(v)) => {
            record("installed", &v, AFTER_RESTART, Some(&log_file));
            return 0;
        }
        Err(No::Answer) => {
            record("failed", version, &format!("msiexec did not finish. Log: {}", log_file.display()), Some(&log_file));
            false
        }
    };
    // After a failure the previous version is back in its place, but the setup had already closed it.
    if let Some(exe) = install::machine_exe() {
        guard::end_setup();
        proc::start_for_everyone(&exe, "--ensure-running --reopen");
    }
    !ok as i32
}

/// After `--update` on a copy that is open: it closes, and the new file starts in its place. One with pictures that the
/// company does not let it keep asks the person about them and stays open, and the new version opens the next time.
fn restart_running_copy() {
    if !crate::instance::Primary::is_running() {
        return;
    }
    guard::begin_maintenance(Duration::from_secs(60));
    // 2.0.0 and 2.0.1 only understand the first word, and close. Somebody else may be talking to it at this moment, and
    // whoever gets a plain request to close asks nothing.
    if !(0..5).any(|_| crate::instance::send("QUIT:REPLACED")) {
        crate::instance::ask_to_quit();
    }
    if crate::instance::wait_gone(Duration::from_secs(20)) {
        proc::start(&proc::this_exe(), "--background --after-update");
    }
    guard::end_maintenance();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_task_of_the_system() {
        let asked = 1_000 * time::TICKS_PER_SECOND;
        let s = |state: &str, percent, ran| Status {
            state: state.into(),
            version: "2.1.0".into(),
            message: "why".into(),
            ran,
            percent,
        };
        let now = asked + 1;
        assert_eq!(read_status(&s("checking", 0, now), asked), Some(Step::Progress(0.0)));
        assert_eq!(read_status(&s("downloading", 40, now), asked), Some(Step::Progress(0.4)));
        assert_eq!(read_status(&s("downloading", 900, now), asked), Some(Step::Progress(1.0)));
        assert_eq!(read_status(&s("waiting", 0, now), asked), Some(Step::Waiting));
        assert_eq!(read_status(&s("installing", 0, now), asked), Some(Step::Installing));
        let failed = |retry| Some(Step::Failed { why: "why".into(), retry, needs_admin: false });
        assert_eq!(read_status(&s("failed", 0, now), asked), failed(true));
        for state in ["skipped", "up-to-date"] {
            assert_eq!(read_status(&s(state, 0, now), asked), failed(false), "{state}");
        }
        // Another program was reading the file of this one.
        let mut later = s("installed", 0, now);
        assert_eq!(read_status(&later, asked), Some(Step::AfterRestart("2.1.0".into())));
        later.message.clear();
        assert_eq!(read_status(&later, asked), Some(Step::Installing), "the setup is about to close this one");
        // The setup was told that the system does not update by itself. An administrator still can.
        let ask_somebody = Step::Failed { why: "why".into(), retry: false, needs_admin: true };
        assert_eq!(read_status(&s("disabled", 0, now), asked), Some(ask_somebody));
        // The answer to somebody else, before this request.
        assert_eq!(read_status(&s("failed", 0, asked - 5 * time::TICKS_PER_SECOND), asked), None);
        assert_eq!(read_status(&s("something new", 0, now), asked), None);
    }

    /// One run of the task does one thing, and somebody else may have asked it for protection at this moment.
    #[test]
    fn asks_again_when_the_task_says_nothing() {
        use std::cell::{Cell, RefCell};
        let end = Step::Failed { why: "why".into(), retry: false, needs_admin: false };
        for silent in [true, false] {
            let (looks, asked, said) = (Cell::new(0), Cell::new(0), RefCell::new(vec![]));
            let hear = || {
                looks.set(looks.get() + 1);
                assert!(looks.get() < 200, "nobody asked again");
                match looks.get() {
                    n if n > 100 && asked.get() > 0 || n > 100 && !silent => Some(end.clone()),
                    _ if silent => None,
                    _ => Some(Step::Waiting),
                }
            };
            let last =
                follow(hear, || asked.set(asked.get() + 1), &|s| said.borrow_mut().push(s), Duration::from_millis(1));
            assert_eq!((last, asked.get()), (end.clone(), silent as i32));
            assert_eq!(*said.borrow(), if silent { vec![] } else { vec![Step::Waiting] });
        }
    }

    /// The remediation of Intune follows the same words from outside, and says how it ended.
    #[test]
    fn the_remediation_of_intune_waits_while_the_task_works() {
        let script = include_str!("../../../packaging/intune/Remediate-AtlasScreenShot.ps1");
        let working = script.lines().find(|l| l.trim_start().starts_with("$working =")).unwrap();
        for state in ["checking", "downloading", "waiting", "installing"] {
            assert!(working.contains(&format!("\"{state}\"")), "{state}: {working}");
        }
    }

    /// Windows installs one thing at a time. Until it is our turn nobody has to be without the program.
    #[test]
    fn waits_for_its_turn_without_closing_anything() {
        use std::cell::Cell;
        let (asked, said) = (Cell::new(0), Cell::new(0));
        let busy = |times: u32| {
            asked.set(0);
            let asked = &asked;
            move || {
                asked.set(asked.get() + 1);
                asked.get() <= times
            }
        };
        let say = || said.set(said.get() + 1);
        let (moment, long) = (Duration::from_millis(1), Duration::from_secs(30));
        assert!(wait_for_turn(busy(0), say, moment, long));
        assert_eq!((asked.get(), said.get()), (1, 0), "nobody hears about a wait that did not happen");
        assert!(wait_for_turn(busy(5), say, moment, long));
        assert_eq!((asked.get(), said.get()), (6, 5), "whoever begins to look later hears it too");
        assert!(!wait_for_turn(busy(u32::MAX), say, moment, Duration::from_millis(20)), "not for ever");
    }

    #[test]
    fn knows_when_somebody_lets_nobody_replace_the_program() {
        use std::os::windows::fs::OpenOptionsExt;
        let file = std::env::temp_dir().join(format!("atlas-held-{}.exe", std::process::id()));
        std::fs::copy(std::env::current_exe().unwrap(), &file).unwrap();
        let read = |share| std::fs::OpenOptions::new().read(true).share_mode(share).open(&file).unwrap();
        let (reads, writes, goes_away) = (1, 2, 4);
        assert!(!is_held(&file), "nobody has it");
        for (share, held) in [(reads, true), (reads | writes, true), (reads | writes | goes_away, false)] {
            let _reader = read(share);
            assert_eq!(is_held(&file), held, "{share}");
        }
        // Windows lets the file of an open program change its name.
        let mut open = Command::new(&file).arg("--list").stdout(Stdio::piped()).spawn().unwrap();
        let held = is_held(&file);
        open.kill().unwrap();
        open.wait().unwrap();
        assert!(!held, "only because it is open");
        files::patiently(20, Duration::from_millis(50), || std::fs::remove_file(&file)).unwrap();
        assert!(!is_held(&file), "it is not there");
    }

    #[test]
    fn a_package_that_failed_rests_for_a_day() {
        let until = (100 * time::TICKS_PER_SECOND).to_string();
        assert!(blocked("2.1.0", &until, "2.1.0", 99 * time::TICKS_PER_SECOND));
        assert!(!blocked("2.1.0", &until, "2.1.0", 101 * time::TICKS_PER_SECOND));
        assert!(!blocked("2.1.0", &until, "2.1.1", 99 * time::TICKS_PER_SECOND), "another version is not blocked");
        assert!(!blocked("", "", "2.1.0", 0));
        assert!(!blocked("2.1.0", "tomorrow", "2.1.0", 0));
    }

    #[test]
    fn the_command_of_the_installer_is_silent_only_as_the_system() {
        let (msi, log) = (Path::new("C:\\a b\\x.msi"), Path::new("C:\\l\\x.log"));
        let args = msi_args(msi, true, log, false);
        assert_eq!(args, r#"/i "C:\a b\x.msi" /qn /norestart /l*v "C:\l\x.log""#);
        assert!(msi_args(msi, false, log, false).contains(" /passive "));
        // Windows Installer has this number already, maybe from another package.
        assert_eq!(msi_args(msi, true, log, true), args + " AGAIN=1 REINSTALLMODE=amus");
    }

    #[test]
    fn says_what_the_code_of_the_installer_means() {
        let log = Path::new("C:\\l\\x.log");
        assert_eq!(said(0, false, log), "");
        assert_eq!(said(3010, true, log), AFTER_RESTART);
        assert_eq!(said(3010, false, log), "", "somebody was reading another file, and the program is in its place");
        assert_eq!(said(1603, false, log), "msiexec 1603. Log: C:\\l\\x.log");
    }

    #[test]
    fn recognizes_the_file_that_one_leaves_beside() {
        let dir = std::env::temp_dir().join(format!("atlas-um-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("AtlasScreenShot.exe");
        std::fs::write(&exe, b"2").unwrap();
        assert!(!left_by_one(&exe));
        std::fs::write(dir.join("AtlasScreenShot.exe.old"), b"1").unwrap();
        std::fs::write(dir.join("AtlasGuardian.exe.7.old"), b"1").unwrap();
        std::fs::write(dir.join("other.old"), b"1").unwrap();
        assert!(left_by_one(&exe));
        clean_leftovers(&exe);
        assert!(!left_by_one(&exe) && exe.exists() && dir.join("other.old").exists());
        // Somebody changed the name of a portable copy.
        let (mine, old) = (dir.join("Captura.exe"), dir.join("Captura.exe.7.old"));
        for f in [&mine, &old] {
            std::fs::write(f, b"2").unwrap();
        }
        clean_leftovers(&mine);
        assert!(mine.exists() && !old.exists() && dir.join("other.old").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
