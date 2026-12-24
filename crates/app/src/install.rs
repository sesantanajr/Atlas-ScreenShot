//! How this copy got here, installation for one person and the steps that the installer of Windows (MSI) asks for.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use atlas_core::policy::{POLICY_KEY, Policies};
use atlas_core::reg::{self, Root, Value, Values};
use atlas_core::settings::{MACHINE_DEFAULTS_KEY, MACHINE_KEY, factory};
use atlas_core::{log, paths, settings, time};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile};
use windows::Win32::UI::Shell::*;
use windows::core::{HSTRING, Interface};

use crate::instance::{self, Primary, sandbox};
use crate::model::{Installed, version};
use crate::proc::{self, EXE};
use crate::tasks::{self, Task};
use crate::{guard, keys, updater};

const NAME: &str = "Atlas ScreenShot";
const PAGE: &str = "https://github.com/sesantanajr/Atlas-ScreenShot";
const UNINSTALL: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\AtlasScreenShot";
const SESSION_MANAGER: &str = "SYSTEM\\CurrentControlSet\\Control\\Session Manager";
const MOVES: &str = "PendingFileRenameOperations";

fn same(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| p.to_string_lossy().trim_end_matches('\\').to_lowercase();
    norm(a) == norm(b)
}

/// The version that is installed for the whole computer. Its program may still wait for Windows to start again.
pub fn registered() -> Option<String> {
    reg::get_text(Root::Machine, MACHINE_DEFAULTS_KEY, "InstalledVersion")
}

/// Folder of the installation for the whole computer, if there is one.
fn machine_folder() -> Option<PathBuf> {
    registered()?;
    let chosen = reg::get_text(Root::Machine, MACHINE_KEY, "InstallFolder").filter(|s| !s.trim().is_empty());
    chosen.map(PathBuf::from).or_else(|| paths::known_folder(&FOLDERID_ProgramFilesX64).map(|p| p.join(NAME)))
}

pub fn machine_exe() -> Option<PathBuf> {
    machine_folder().map(|f| f.join(EXE)).filter(|e| e.is_file())
}

/// The version that takes the place of the one of the whole computer when Windows starts again: another program was
/// reading the file while it was installed. Whatever is installed over it until then could be undone.
pub fn after_restart() -> Option<String> {
    let exe = machine_exe()?;
    let waits = replaced_at_start(&moves().ok()?, &exe);
    registered().filter(|v| waits && v != version())
}

/// What Windows moves when it starts: each file and its new name, or a blank if it only goes away.
fn moves() -> Result<Vec<OsString>, String> {
    reg::get_list(Root::Machine, SESSION_MANAGER, MOVES)
}

fn lower(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

/// A path in that list: \??\C:\…, after a mark or two that depend on the version.
fn plain(moved: &OsStr) -> String {
    moved.to_string_lossy().rsplit("\\??\\").next().unwrap_or_default().to_lowercase()
}

fn replaced_at_start(moves: &[OsString], exe: &Path) -> bool {
    moves.as_chunks::<2>().0.iter().any(|[_, name]| plain(name) == lower(exe))
}

/// The last thing that Windows would do with the program is to take it away or to bring this same one back. The list is
/// like that when an installation fails while a new version waits.
fn nothing_new_comes(moves: &[OsString], exe: &Path) -> bool {
    let about = |pair: &&[OsString]| pair.iter().any(|p| plain(p) == lower(exe));
    let Some(last) = moves.chunks(2).rfind(about) else { return false };
    let file = PathBuf::from(plain(&last[0]));
    let is_this_one = || std::fs::read(&file).is_ok_and(|new| std::fs::read(exe).is_ok_and(|now| now == new));
    same(&file, exe) || !file.exists() || is_this_one()
}

/// The same list without what an installation of before left there about the program, which would undo the one that has
/// just ended: it goes away, or an older one takes its place.
fn without_old_moves(moves: &[OsString], exe: &Path) -> Vec<OsString> {
    let exe = lower(exe);
    let mut left: Vec<Vec<OsString>> =
        moves.chunks(2).filter(|pair| plain(&pair[0]) != exe).map(<[OsString]>::to_vec).collect();
    for name in left.iter_mut().filter_map(|pair| pair.get_mut(1)).filter(|name| plain(name) == exe) {
        name.clear();
    }
    left.concat()
}

/// The files that Windows Installer left in the folder and that do not take the place of any other. It gives this name to
/// what waits, and forgets it when the installation is undone.
fn forgotten(moves: &[OsString], folder: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path());
    let waited = |path: &str| path.rsplit('\\').next().is_some_and(|n| n.starts_with("tbm") && n.ends_with(".tmp"));
    let wanted = |path: &str| moves.as_chunks::<2>().0.iter().any(|[f, name]| plain(f) == path && !name.is_empty());
    files.filter(|f| waited(&lower(f)) && !wanted(&lower(f))).collect()
}

/// True when there was something of before.
fn drop_moves(
    folder: &Path,
    read: impl Fn() -> Result<Vec<OsString>, String>,
    write: impl Fn(&[OsString]) -> Result<(), String>,
) -> Result<bool, String> {
    let moves = read()?;
    let left = without_old_moves(&moves, &folder.join(EXE));
    if left != moves {
        write(&left)?;
    }
    // Only now. If the list could not be written, Windows would still take the program away, and one of these files is what
    // comes in its place. The ones that somebody reads stay in the list, and go away when Windows starts.
    let files = forgotten(&left, folder).into_iter().filter(|f| std::fs::remove_file(f).is_ok());
    let gone: Vec<String> = files.map(|f| lower(&f)).collect();
    // It takes a moment, and others write in the same list.
    let now = read()?;
    let last = now.chunks(2).filter(|pair| !gone.contains(&plain(&pair[0]))).collect::<Vec<_>>().concat();
    if last != now {
        write(&last)?;
    }
    Ok(left != moves || last != now)
}

fn drop_old_moves() {
    let Some(folder) = machine_folder() else { return };
    let write = |left: &[OsString]| reg::set_list(Root::Machine, SESSION_MANAGER, MOVES, left);
    let r = drop_moves(&folder, moves, write);
    if r != Ok(false) {
        log::write("setup", &format!("an installation of before was waiting for Windows to start again: {r:?}"));
    }
}

/// Folder of the installation for one person.
pub fn user_folder() -> PathBuf {
    paths::known_folder(&FOLDERID_LocalAppData).unwrap_or_default().join("Programs").join(NAME)
}

/// Decided by where the program is, so a portable copy on a computer that also has the installed one updates itself.
pub fn kind() -> Installed {
    kind_of(proc::this_exe().parent().unwrap_or("".as_ref()), machine_folder().as_deref(), &user_folder())
}

fn kind_of(here: &Path, machine: Option<&Path>, user: &Path) -> Installed {
    if machine.is_some_and(|m| same(m, here)) {
        Installed::Machine
    } else if same(user, here) {
        Installed::User
    } else {
        Installed::Portable
    }
}

/// Same words as in 1.x: the scripts of Intune look for them.
pub fn label(k: Installed) -> &'static str {
    match k {
        Installed::Machine => "MSI (Program Files · Sistema)",
        Installed::User => "Per-User (LocalAppData)",
        Installed::Portable => "Portable",
    }
}

// ---- For one person -----------------------------------------------------------------------------------------------

fn shortcut_files() -> [Option<PathBuf>; 2] {
    let file = format!("{NAME}.lnk");
    [
        paths::known_folder(&FOLDERID_Programs).map(|p| p.join(&file)),
        paths::known_folder(&FOLDERID_Desktop).map(|p| p.join(&file)),
    ]
}

fn create_shortcut(at: &Path, exe: &Path) -> windows::core::Result<()> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&HSTRING::from(exe.as_os_str()))?;
        link.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe).as_os_str()))?;
        link.SetDescription(&HSTRING::from(NAME))?;
        link.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0)?;
        link.cast::<IPersistFile>()?.Save(&HSTRING::from(at.as_os_str()), true)
    }
}

/// Copies this program to the folder of the person, with shortcuts and an entry in the list of installed programs. No
/// administrator is needed.
pub fn install_for_me(desktop: bool) -> Result<PathBuf, String> {
    let folder = if sandbox() { paths::local_dir().join("Programs").join(NAME) } else { user_folder() };
    install_to(&folder, desktop, !sandbox())
}

fn install_to(folder: &Path, desktop: bool, integrate: bool) -> Result<PathBuf, String> {
    let (me, exe) = (proc::this_exe(), folder.join(EXE));
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    if !same(&me, &exe) {
        if exe.exists() {
            // It may be running: a file in use can change its name, but not be written.
            let old = folder.join(format!("{EXE}.{}.old", time::now_ticks()));
            std::fs::rename(&exe, &old).map_err(|e| e.to_string())?;
            if let Err(e) = paths::copy_to_disk(&me, &exe) {
                let _ = std::fs::rename(&old, &exe);
                return Err(e.to_string());
            }
        } else {
            paths::copy_to_disk(&me, &exe).map_err(|e| e.to_string())?;
        }
    }
    if integrate {
        atlas_ui::gfx::init_com();
        for (at, wanted) in shortcut_files().into_iter().zip([true, desktop]) {
            if let Some(at) = at.filter(|_| wanted)
                && let Err(e) = create_shortcut(&at, &exe)
            {
                log::write("install", &format!("shortcut: {e}"));
            }
        }
        register(&exe);
    }
    Ok(exe)
}

fn register(exe: &Path) {
    let path = exe.display().to_string();
    let folder = exe.parent().unwrap_or(exe).display().to_string();
    for (name, value) in [
        ("DisplayName", NAME),
        ("DisplayVersion", version()),
        ("Publisher", "Jornada 365"),
        ("DisplayIcon", &path),
        ("InstallLocation", &folder),
        ("UninstallString", &format!("\"{path}\" --uninstall")),
        ("QuietUninstallString", &format!("\"{path}\" --uninstall --silent")),
        ("URLInfoAbout", PAGE),
    ] {
        let _ = reg::set_text(Root::User, UNINSTALL, name, value);
    }
    let size = std::fs::metadata(exe).map_or(0, |m| (m.len() / 1024) as u32);
    for (name, value) in [("NoModify", 1), ("NoRepair", 1), ("EstimatedSize", size)] {
        let _ = reg::set_u32(Root::User, UNINSTALL, name, value);
    }
}

/// First steps of a new version on an existing copy of one person: its number in the list of programs, and the
/// companion program of 1.x, which this version does not need.
pub fn settle(k: Installed) {
    if sandbox() || k == Installed::Machine {
        return;
    }
    let exe = proc::this_exe();
    if k == Installed::User
        && reg::exists(Root::User, UNINSTALL)
        && reg::get_text(Root::User, UNINSTALL, "DisplayVersion").as_deref() != Some(version())
    {
        register(&exe);
    }
    let old = exe.with_file_name("AtlasGuardian.exe");
    if old.exists() {
        guard::stop_companion();
        let gone = old.with_file_name(format!("AtlasGuardian.exe.{}.old", time::now_ticks()));
        let _ = std::fs::rename(&old, gone);
    }
}

/// `--uninstall`: removes the installation of this person. Settings and captures stay.
pub fn uninstall() -> i32 {
    let s = guard::settings_in_force();
    if s.prevent_user_exit && !proc::is_elevated() && !guard::may_close() {
        eprintln!("Uninstall blocked by policy (PreventUserExit).");
        return 1;
    }
    guard::begin_maintenance(Duration::from_secs(120));
    if Primary::is_running() {
        instance::ask_to_forget();
        instance::ask_to_quit();
        instance::wait_gone(Duration::from_secs(10));
    }
    if sandbox() {
        return 0;
    }
    give_key_back();
    guard::remove_auto_start();
    tasks::remove(Task::UserGuardian);
    reg::delete_tree(Root::User, UNINSTALL);
    for f in shortcut_files().into_iter().flatten() {
        let _ = std::fs::remove_file(f);
    }
    let folder = user_folder();
    if folder.is_dir() {
        // This program is in that folder: a command waits for it to end and deletes the rest.
        let cmd =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32\\cmd.exe");
        let line = format!("/c ping -n 3 127.0.0.1 >nul & rmdir /s /q \"{}\"", folder.display());
        start_hidden(&cmd, &line);
    }
    0
}

fn start_hidden(exe: &Path, args: &str) {
    use std::os::windows::process::CommandExt;
    let mut c = std::process::Command::new(exe);
    // Outside the folder that is about to be deleted.
    let _ = c.raw_arg(args).current_dir(std::env::temp_dir()).creation_flags(0x0800_0000).spawn();
}

/// Print Screen goes back to what it did before Atlas.
fn give_key_back() {
    let mut l = settings::load();
    if l.unread.is_some() {
        keys::give_print_key(false, keys::as_in_a_new_windows());
        return;
    }
    let (previous, _) = keys::give_print_key(false, l.settings.previous_windows_snipping_setting);
    if previous != l.settings.previous_windows_snipping_setting && !l.first_run {
        l.settings.previous_windows_snipping_setting = previous;
        let _ = settings::save(&l.settings);
    }
}

/// `--quit`: closes the running copy, whatever its version. With `forget`, because the program is being removed. The
/// system asks for it in the name of everybody.
pub fn quit(forget: bool) -> i32 {
    let system = proc::is_system();
    if !system && guard::settings_in_force().prevent_user_exit && !proc::is_elevated() && !guard::may_close() {
        eprintln!("Quit blocked by policy (PreventUserExit).");
        return 1;
    }
    let exe = proc::this_exe();
    let folder = exe.parent().unwrap_or(&exe);
    guard::begin_maintenance(Duration::from_secs(45));
    guard::let_everybody_close(Duration::from_secs(45));
    // The copies of the other sessions only listen to their own person.
    if system && (forget || !proc::copies_in(folder).is_empty()) {
        proc::start_for_everyone(&exe, if forget { "--quit --forget" } else { "--quit" });
    }
    if forget {
        instance::ask_to_forget();
    }
    instance::ask_to_quit();
    instance::wait_gone(Duration::from_secs(10));
    // The setup is about to look for whoever uses the files, and a program lasts a little longer than its last word. With
    // one still there, Windows may spend minutes looking at every program of the computer.
    proc::wait_copies_in(folder, Duration::from_secs(if system { 10 } else { 2 }));
    if system {
        end_the_rest(folder);
    }
    if forget && !system {
        give_key_back();
    }
    0
}

/// One that stopped answering does not leave when it is asked to.
fn end_the_rest(folder: &Path) {
    let left = proc::end_copies_in(folder);
    if left > 0 {
        log::write("setup", &format!("{left} copies did not close by themselves"));
    }
}

// ---- Steps of the MSI ---------------------------------------------------------------------------------------------

/// `--setup-prepare`: before an upgrade, a repair or a removal. Runs as the system.
pub fn setup_prepare(forget: bool) -> i32 {
    if !proc::is_elevated() || sandbox() {
        return 1;
    }
    let _ = reg::set_text(Root::Machine, MACHINE_KEY, guard::MAINTENANCE, "1");
    tasks::remove(GUARDIAN);
    quit(forget);
    if let Some(folder) = proc::this_exe().parent() {
        end_the_rest(folder);
    }
    0
}

/// Somebody who manages the computer asks for protection, in the setup or by a policy. What the person chose is not here.
pub fn protects(p: &Policies) -> bool {
    let p = p.resolve(&factory()).protection();
    p.prevent_exit || p.watchdog
}

/// The same for the system, which looks at the policies of the computer and at the ones of everybody who is signed in. None
/// of them can be written without rights.
fn protection_required() -> bool {
    let theirs = |id: &String| reg::values(Root::People, &format!("{id}\\{POLICY_KEY}"));
    let people = reg::subkeys(Root::People, "").into_iter().map(|id| (theirs(&id), id));
    required_for(&reg::values(Root::Machine, POLICY_KEY), people)
}

fn required_for(computer: &Values, people: impl Iterator<Item = (Values, String)>) -> bool {
    // Each person also has a key for the programs, where anybody can write.
    let people = people.filter(|(_, id)| !id.to_ascii_lowercase().ends_with("_classes"));
    let nobody = (Values::default(), String::new());
    people.chain([nobody]).any(|(theirs, _)| protects(&Policies::new(computer.clone(), theirs)))
}

const GUARDIAN: Task = Task::Guardian { every_minute: false };

/// A policy may come, or go, after the setup. Only the system changes the task that brings the application back, and this
/// is what it does when it is asked. True when there is protection from now on. Without the task there is nothing to do:
/// somebody chose not to have it, or a setup is working and makes it again when it ends.
pub fn settle_guardian() -> bool {
    let every_minute = protection_required();
    if tasks::every_minute(GUARDIAN).is_none_or(|now| now == every_minute) {
        return false;
    }
    if let Err(e) = tasks::register(Task::Guardian { every_minute }, &proc::this_exe()) {
        log::write("guard", &format!("the task of the computer: {e}"));
        return false;
    }
    every_minute
}

/// For the program of a person: asks the system for it, and waits until it is done. More protection is asked for at once.
/// Less can wait for a moment when the system has nothing to install, because somebody else may still need it, and then
/// what the system does is to look for a new version.
pub fn ask_for_protection(required: bool, nothing_to_install: bool) {
    let late = || tasks::every_minute(GUARDIAN) == Some(!required);
    if kind() != Installed::Machine || !(required || nothing_to_install) || !late() {
        return;
    }
    if let Err(e) = tasks::run(Task::Updater) {
        return log::write("guard", &format!("the system could not be asked for the task of the computer: {e}"));
    }
    // It takes a moment to begin, and when it ends there is nothing else to wait for.
    let (begun, moment) = (Instant::now(), Duration::from_secs(3));
    while begun.elapsed() < 5 * moment && (tasks::is_running(Task::Updater) || late() && begun.elapsed() < moment) {
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// `--setup-finish`: the files are in place.
pub fn setup_finish() -> i32 {
    if !proc::is_elevated() || sandbox() {
        return 1;
    }
    let _ = reg::set_text(Root::Machine, MACHINE_KEY, "LastSetupUtcTicks", &time::now_ticks().to_string());
    if is_the_installed_one() {
        updater::setup_done();
    }
    end_setup();
    0
}

/// `--setup-rollback`: an installation failed and Windows has already put this version back in its place.
pub fn setup_rollback() -> i32 {
    if !proc::is_elevated() || sandbox() {
        return 1;
    }
    end_setup();
    0
}

/// With another number there, this copy is the one of before and the new one waits for Windows.
fn is_the_installed_one() -> bool {
    registered().as_deref() == Some(version())
}

/// Registers the tasks again and brings the application back for whoever had it open or starts it with Windows.
fn end_setup() {
    let exe = proc::this_exe();
    // With the number of another version, this program stays until that one arrives. If it is not going to, what the list
    // says would only take this one away, and the next update installs that version again.
    if is_the_installed_one() || moves().is_ok_and(|m| nothing_new_comes(&m, &exe)) {
        drop_old_moves();
    }
    guard::end_setup();
    let guardian = Task::Guardian { every_minute: protection_required() };
    let mut wanted = vec![Task::Updater];
    // GUARDIANTASK=0 in the command line of the setup.
    if reg::get_text(Root::Machine, MACHINE_DEFAULTS_KEY, "GuardianTask").as_deref() != Some("0") {
        wanted.push(guardian);
    }
    for t in wanted {
        if let Err(e) = tasks::register(t, &exe) {
            log::write("setup", &format!("{t:?}: {e}"));
        }
    }
    for session in proc::start_for_everyone(&exe, "--ensure-running --reopen") {
        if let Err(e) = tasks::run_in_session(guardian, session) {
            log::write("setup", &format!("session {session}: {e}"));
        }
    }
}

/// `--setup-remove`: only when the program is really being removed.
pub fn setup_remove() -> i32 {
    if !proc::is_elevated() || sandbox() {
        return 1;
    }
    tasks::remove(Task::Updater);
    tasks::remove(GUARDIAN);
    drop_old_moves();
    updater::forget();
    guard::end_setup();
    reg::delete_value(Root::Machine, MACHINE_KEY, "LastSetupUtcTicks");
    0
}

/// True when Windows starts the program for everybody and the person can only opt out inside it.
pub fn starts_for_everyone() -> bool {
    matches!(
        reg::get(Root::Machine, "Software\\Microsoft\\Windows\\CurrentVersion\\Run", "AtlasScreenShot"),
        Some(Value::Str(_))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    #[test]
    fn the_folder_decides_how_it_was_installed() {
        let (m, u) = (
            Path::new("C:\\Program Files\\Atlas ScreenShot"),
            Path::new("C:\\Users\\ana\\AppData\\Local\\Programs\\Atlas ScreenShot"),
        );
        assert_eq!(kind_of(Path::new("c:\\program files\\atlas screenshot\\"), Some(m), u), Installed::Machine);
        assert_eq!(kind_of(u, Some(m), u), Installed::User);
        assert_eq!(
            kind_of(Path::new("D:\\Ferramentas"), Some(m), u),
            Installed::Portable,
            "even with the MSI installed"
        );
        assert_eq!(kind_of(m, None, u), Installed::Portable, "copied by hand: there is no MSI to update it");
    }

    /// Another program was reading the old one, and Windows Installer left the new one beside it, with another name.
    #[test]
    fn knows_the_program_that_waits_for_windows_to_start_again() {
        let folder = "C:\\Program Files\\Atlas ScreenShot";
        let exe = Path::new(folder).join(EXE);
        let waits = |moves: &[String]| replaced_at_start(&moves.iter().map(OsString::from).collect::<Vec<_>>(), &exe);
        // Each version of Windows has its marks: this is the one of 24H2, and the other one is of the versions of before.
        for mark in ["*1", "!", ""] {
            let ours = |s: &str| format!("{mark}\\??\\{folder}\\{s}");
            let moves = [ours(EXE), "".into(), ours("TBM5F93.tmp"), ours("ATLASSCREENSHOT.EXE")];
            assert!(waits(&moves), "{mark}");
            assert!(!waits(&moves[..2]), "it only goes away");
            assert!(!waits(&[ours("a.tmp"), ours("LICENSE")]), "another file");
            assert!(!waits(&[ours(EXE), ours("a.tmp")]), "another name");
        }
        assert!(!waits(&["\\??\\D:\\x.tmp".into(), format!("!\\??\\D:\\{EXE}")]), "another folder");
        assert!(!waits(&[]));
    }

    /// Windows Installer leaves the list as it is when another version arrives before Windows starts again.
    #[test]
    fn what_waited_for_windows_to_start_again_does_not_undo_a_newer_installation() {
        let folder = "C:\\Program Files\\Atlas ScreenShot";
        let ours = |s: &str| format!("*1\\??\\{folder}\\{s}");
        let list = |all: &[String]| all.iter().map(OsString::from).collect::<Vec<_>>();
        let left = |all: &[String]| without_old_moves(&list(all), &Path::new(folder).join(EXE));
        // Of other programs, and of this one: what the installation that has just ended left there about its other files.
        let others: [String; 8] = [
            "\\??\\C:\\Windows\\Temp\\a.tmp".into(),
            "".into(),
            "\\??\\C:\\Other\\new.dll".into(),
            "!\\??\\C:\\Other\\old.dll".into(),
            format!("\\??\\{folder} 2\\{EXE}"),
            "".into(),
            ours("TBM1.tmp"),
            ours("LICENSE"),
        ];
        // As they are after a replacement and after a removal.
        let replaced = [ours(EXE), "".into(), ours(EXE), "".into(), ours("TBMC7E.tmp"), ours(EXE)];
        let removed = [ours("atlasscreenshot.exe"), "".into()];
        let file_goes = [ours("TBMC7E.tmp"), "".into()];
        let all = [&others[..2], &replaced, &others[2..], &removed].concat();
        assert_eq!(left(&all), list(&[&others[..2], &file_goes, &others[2..]].concat()));
        // What stays of a rollback, which is kept in another folder.
        let back = ["\\??\\C:\\Config.Msi\\12ab.rbf".into(), ours(EXE)];
        assert_eq!(left(&back), list(&[back[0].clone(), "".into()]));
        for nothing in [&others[..], &file_goes, &[], &others[..1]] {
            assert_eq!(left(nothing), list(nothing));
        }
    }

    /// A new version waited, and another installation failed. Windows Installer puts the program of before back after the
    /// new one in the list, or takes the wrong line away from it.
    #[test]
    fn knows_when_nothing_new_comes_with_the_restart() {
        let dir = std::env::temp_dir().join(format!("atlas-comes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (name, what) in [(EXE, "this one"), ("TBM1.tmp", "a new one"), ("TBM2.tmp", "this one")] {
            std::fs::write(dir.join(name), what).unwrap();
        }
        let ours = |s: &str| OsString::from(format!("*1\\??\\{}", dir.join(s).display()));
        let goes = [ours("ATLASSCREENSHOT.exe"), "".into()];
        let comes = |file: &str| [ours(file), ours(EXE)];
        let (new, same, other) = (comes("TBM1.tmp"), comes("TBM2.tmp"), [ours("TBM2.tmp"), ours("LICENSE")]);
        let nothing_new = |all: &[&[OsString]]| nothing_new_comes(&all.concat(), &dir.join(EXE));
        assert!(!nothing_new(&[&goes, &new]) && !nothing_new(&[&goes, &same, &goes, &new, &other]));
        assert!(nothing_new(&[&goes, &new, &goes, &same]), "it is the program that is there already");
        assert!(nothing_new(&[&new, &goes, &other]) && nothing_new(&[&goes]), "it goes away");
        assert!(nothing_new(&[&goes, &comes("TBM9.tmp")]), "it goes away, and what would come is not there");
        assert!(!nothing_new(&[&other]) && !nothing_new(&[]), "Windows does nothing with it");
        let held = std::fs::OpenOptions::new().write(true).share_mode(0).open(dir.join("TBM1.tmp")).unwrap();
        assert!(!nothing_new(&[&goes, &new]), "nobody can tell which one it is");
        drop(held);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// An installation that is undone leaves the new program there, with another name, and nothing ever takes it away.
    #[test]
    fn what_waited_beside_the_program_goes_away() {
        let dir = std::env::temp_dir().join(format!("atlas-moves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Policies")).unwrap();
        let stay = [EXE, "LICENSE", "TBM1.tmp", "TBM5.txt", "other.tmp"];
        for f in stay.iter().chain(&["TBM2292.tmp", "tbm23bd.TMP", "TBM242C.tmp"]) {
            std::fs::write(dir.join(f), f).unwrap();
        }
        let ours = |s: &str| OsString::from(format!("*1\\??\\{}", dir.join(s).display()));
        // The first one still takes the place of the license when Windows starts.
        let license = [ours("TBM1.tmp"), ours("LICENSE")];
        let program = [ours(EXE), "".into(), ours("TBM23BD.tmp"), ours(EXE), ours("TBM242C.tmp"), "".into()];
        let clean = |moves: &[OsString]| {
            let list = std::cell::RefCell::new(moves.to_vec());
            let write = |left: &[OsString]| {
                list.replace(left.to_vec());
                Ok(())
            };
            drop_moves(&dir, || Ok(list.borrow().clone()), write).unwrap();
            list.into_inner()
        };
        // Somebody reads this one, so it goes away later.
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(dir.join("TBM242C.tmp")).unwrap();
        assert_eq!(clean(&[&license[..], &program].concat()), [&license[..], &program[4..]].concat());
        assert!(!dir.join("TBM2292.tmp").exists() && dir.join("TBM242C.tmp").exists());
        drop(held);
        assert_eq!(clean(&[&license[..], &program[4..]].concat()), license);
        let mut left: Vec<_> =
            std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        left.retain(|f| f != "Policies");
        left.sort();
        assert_eq!(left, stay);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Windows would delete the program and find nothing to put in its place.
    #[test]
    fn a_file_goes_away_only_after_windows_stops_waiting_for_it() {
        let dir = std::env::temp_dir().join(format!("atlas-order-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for f in [EXE, "TBM1.tmp"] {
            std::fs::write(dir.join(f), f).unwrap();
        }
        let ours = |s: &str| OsString::from(format!("*1\\??\\{}", dir.join(s).display()));
        let moves = [ours(EXE), "".into(), ours("TBM1.tmp"), ours(EXE)];
        let waits = || dir.join("TBM1.tmp").exists();
        assert_eq!(drop_moves(&dir, || Ok(moves.to_vec()), |_| Err("no".into())), Err("no".into()));
        assert!(waits(), "somebody did not let the list be written");
        let list = std::cell::RefCell::new(moves.to_vec());
        let written = std::cell::RefCell::new(vec![]);
        // Somebody else writes there too, while the file goes away.
        let others = [OsString::from("\\??\\C:\\Windows\\Temp\\a.tmp"), "".into()];
        let read = || Ok(if waits() { list.borrow().clone() } else { [&list.borrow()[..], &others].concat() });
        let write = |left: &[OsString]| {
            written.borrow_mut().push((left.to_vec(), waits()));
            list.replace(left.to_vec());
            Ok(())
        };
        assert_eq!(drop_moves(&dir, read, write), Ok(true));
        // If the program ended here, Windows would take it away.
        assert_eq!(written.into_inner(), [(vec![ours("TBM1.tmp"), "".into()], true), (others.to_vec(), false)]);
        assert_eq!(drop_moves(&dir, || Ok(vec![]), |_| Err("nothing to write".into())), Ok(false));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_computer_decides_who_is_protected() {
        let asks = |on: i64| -> Values { [("PreventUserExit", Value::Int(on))].into_iter().collect() };
        let nothing = Values::default;
        let ana = |theirs: Values| std::iter::once((theirs, "S-1-5-21-1-2-3-1001".to_owned()));
        assert!(!required_for(&nothing(), ana(nothing())));
        assert!(required_for(&nothing(), ana(asks(1))));
        assert!(required_for(&asks(1), ana(nothing())));
        assert!(required_for(&asks(1), std::iter::empty()), "nobody is signed in");
        assert!(!required_for(&asks(0), ana(asks(1))), "the computer wins");
        // The programs of each person are in a key of their own, where anybody writes.
        let programs = std::iter::once((asks(1), "S-1-5-21-1-2-3-1001_Classes".to_owned()));
        assert!(!required_for(&nothing(), programs));
    }

    #[test]
    fn installs_over_an_older_copy() {
        let dir = std::env::temp_dir().join(format!("atlas-install-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let exe = install_to(&dir, false, false).unwrap();
        assert!(exe.is_file());
        std::fs::write(&exe, b"older").unwrap();
        install_to(&dir, false, false).unwrap();
        assert!(std::fs::metadata(&exe).unwrap().len() > 1000);
        let old = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".old"))
            .count();
        assert_eq!(old, 1);
        updater::clean_leftovers(&exe);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn shortcuts_can_be_created() {
        atlas_ui::gfx::init_com();
        let at = std::env::temp_dir().join(format!("atlas-{}.lnk", std::process::id()));
        create_shortcut(&at, &proc::this_exe()).unwrap();
        assert!(std::fs::metadata(&at).unwrap().len() > 100);
        std::fs::remove_file(at).unwrap();
    }
}
