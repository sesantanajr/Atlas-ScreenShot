//! Command line. The options of 1.x keep their names and answers: installers, scheduled tasks, Intune scripts and the
//! 1.x updater itself use them.

use std::path::PathBuf;

use atlas_core::policy::Enforcement;
use atlas_core::settings::{self, Language, Mode, Settings};
use atlas_core::{chosen, state};

use crate::model::{Installed, VERSION, version};
use crate::strings::{self, T, t};
use crate::tasks::{self, Task};
use crate::{guard, install, instance, keys, proc, updater};

/// How the application should open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Start {
    /// Only the icon beside the clock.
    pub background: bool,
    /// Started by Windows for everybody: leaves when this person does not want that.
    pub at_logon: bool,
    /// Capture right away, with this mode or with the default one.
    pub capture: Option<Option<Mode>>,
    /// The previous version may still be closing.
    pub after_update: bool,
    /// Process of the previous version, which waits to hear that this one works.
    pub confirm: Option<u32>,
}

impl Start {
    /// The start with Windows only opens the window for whoever prefers it, and an update never does.
    pub fn opens_window(&self, minimized: bool) -> bool {
        !self.background || self.at_logon && !self.after_update && !minimized
    }
}

/// What a person decides in the setup, before the program opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Choices {
    language: Option<Language>,
    start_with_windows: Option<bool>,
}

#[derive(Debug, PartialEq)]
enum Order {
    Version,
    Help,
    Status,
    Quit {
        forget: bool,
    },
    EnsureRunning {
        at_logon: bool,
        reopen: bool,
        gave_up: bool,
    },
    Watch(u32),
    Install {
        silent: bool,
        desktop: bool,
    },
    Uninstall,
    Update {
        silent: bool,
        by_task: bool,
    },
    /// `None` when one of the values means nothing.
    Choose(Option<Choices>),
    ApplySetup {
        msi: PathBuf,
        version: String,
        sha256: String,
    },
    SetupPrepare {
        forget: bool,
    },
    SetupFinish,
    SetupRollback,
    SetupRemove,
    Open(Start),
}

fn parse(args: &[String]) -> Order {
    let norm = |a: &String| {
        let a = a.trim().to_lowercase();
        // `/quit` was never documented, but it is what administrators of Windows try first.
        a.strip_prefix('/').filter(|r| !r.contains(['/', '\\'])).map(|r| format!("--{r}")).unwrap_or(a)
    };
    let names: Vec<String> = args.iter().map(norm).collect();
    let has = |n: &str| names.iter().any(|a| a == n);
    let after = |n: &str| {
        let i = names.iter().position(|a| a == n)?;
        args.get(i + 1).filter(|v| !v.starts_with("--")).cloned()
    };
    let silent = has("--silent") || has("--quiet");
    let forget = has("--forget");
    if has("--version") {
        Order::Version
    } else if has("--help") || has("-h") || has("-?") || has("--?") {
        Order::Help
    } else if has("--apply-setup") {
        Order::ApplySetup {
            msi: after("--apply-setup").unwrap_or_default().into(),
            version: after("--expect").unwrap_or_default(),
            sha256: after("--sha256").unwrap_or_default(),
        }
    } else if has("--setup-prepare") {
        Order::SetupPrepare { forget }
    } else if has("--setup-finish") {
        Order::SetupFinish
    } else if has("--setup-rollback") {
        Order::SetupRollback
    } else if has("--setup-remove") {
        Order::SetupRemove
    } else if has("--quit") {
        Order::Quit { forget }
    } else if has("--ensure-running") {
        Order::EnsureRunning { at_logon: has("--at-logon"), reopen: has("--reopen"), gave_up: has("--gave-up") }
    } else if has("--watchdog") {
        Order::Watch(after("--watchdog").and_then(|p| p.parse().ok()).unwrap_or(0))
    } else if has("--status") {
        Order::Status
    } else if has("--uninstall") {
        Order::Uninstall
    } else if has("--install") || has("--setup") {
        Order::Install { silent, desktop: has("--desktop") }
    } else if has("--update") {
        Order::Update { silent, by_task: has("--by-task") }
    } else if has("--language") || has("--start-with-windows") {
        let language = has("--language").then(|| {
            let tag = after("--language").unwrap_or_default();
            let l = Language::from_tag(&tag);
            (l != Language::Auto || tag.eq_ignore_ascii_case("auto")).then_some(l)
        });
        let start = has("--start-with-windows").then(|| {
            match after("--start-with-windows").unwrap_or_default().to_lowercase().as_str() {
                "on" | "1" => Some(true),
                "off" | "0" => Some(false),
                _ => None,
            }
        });
        let valid = language != Some(None) && start != Some(None);
        Order::Choose(valid.then(|| Choices { language: language.flatten(), start_with_windows: start.flatten() }))
    } else {
        Order::Open(Start {
            background: has("--background") || has("--minimized"),
            at_logon: has("--at-logon"),
            capture: has("--capture").then(|| after("--capture").and_then(|m| Mode::parse(&m))),
            after_update: has("--after-update"),
            confirm: after("--confirm").and_then(|p| p.parse().ok()),
        })
    }
}

/// Runs the command, or says how the application should open.
pub fn run(args: &[String]) -> Result<Start, i32> {
    let order = parse(args);
    if !matches!(order, Order::Open(_)) {
        attach_console();
    }
    Err(match order {
        Order::Open(s) => return Ok(s),
        Order::Version => {
            println!("{VERSION}");
            0
        }
        Order::Help => {
            speak();
            println!("Atlas ScreenShot\n\n  {}", t(T::Help));
            0
        }
        Order::Status => {
            println!("{}", status());
            0
        }
        Order::Quit { forget } => install::quit(forget),
        Order::EnsureRunning { at_logon, reopen, gave_up } => guard::ensure_running(at_logon, reopen, gave_up),
        Order::Watch(pid) => guard::watch(pid),
        Order::Install { silent, desktop } => match install::install_for_me(desktop) {
            Ok(exe) => {
                if !silent {
                    proc::start(&exe, "--after-update");
                }
                0
            }
            Err(e) => {
                eprintln!("Atlas ScreenShot install failed: {e}");
                1
            }
        },
        Order::Uninstall => install::uninstall(),
        Order::Update { silent, by_task } => updater::command(silent, by_task),
        Order::Choose(c) => choose(c),
        Order::ApplySetup { msi, version, sha256 } => updater::apply_setup(&msi, &version, &sha256),
        Order::SetupPrepare { forget } => install::setup_prepare(forget),
        Order::SetupFinish => install::setup_finish(),
        Order::SetupRollback => install::setup_rollback(),
        Order::SetupRemove => install::setup_remove(),
    })
}

/// The answers are in the language of the person.
fn speak() {
    strings::set_language(guard::settings_in_force().language);
}

/// Changes these preferences of the person and opens nothing. The last page of the setup uses it.
fn choose(c: Option<Choices>) -> i32 {
    let Some(c) = c else {
        eprintln!("--language pt-BR | es-ES | en-US | Auto\n--start-with-windows on | off");
        return 1;
    };
    let policies = guard::policies();
    let locked = |chosen: bool, name: &str| chosen && policies.locks(name);
    if locked(c.language.is_some(), "AppLanguage") || locked(c.start_with_windows.is_some(), "StartWithWindows") {
        speak();
        eprintln!("{}", t(T::Managed));
        return 1;
    }
    // The open copy keeps the settings in memory: it is the one that changes them.
    let notes = [
        c.language.map(|l| format!("LANGUAGE:{}", l.as_str())),
        c.start_with_windows.map(|on| format!("STARTWITHWINDOWS:{}", on as u8)),
    ];
    let tell = || notes.iter().flatten().all(|n| instance::send(n));
    if tell() {
        return 0;
    }
    let loaded = settings::load();
    if loaded.unread.is_some() {
        speak();
        eprintln!("{}", t(T::SettingsHeld));
        return 1;
    }
    let mut s = policies.user(&loaded);
    let remembered = state::load();
    let mut state = remembered.clone().unwrap_or_default();
    if loaded.first_run {
        state.chosen.begin();
        // Settings of somebody who never opened the program would be taken for the ones of a version 1.
        if state.version.is_empty() {
            state.version = version().into();
        }
    } else if remembered.is_some() && state.may_have_orders() {
        state.chosen.complete(&s, &policies.came(&s));
        s = policies.without_orders(&s, &state.chosen);
    } else {
        state.chosen.complete(&s, &policies.seed(&settings::factory()));
    }
    let decide = |s: &mut Settings| {
        s.language = c.language.unwrap_or(s.language);
        s.start_with_windows = c.start_with_windows.unwrap_or(s.start_with_windows);
    };
    let names = chosen::touched(&s, &policies.resolve_for(&s, &state.chosen), decide);
    decide(&mut s);
    // What was chosen in the setup is also the default of the computer. Without a file, the person gets the first run.
    let news = !names.is_empty();
    state.chosen.add(names);
    // Nobody may open the program before the next sign-in.
    if c.start_with_windows.is_some() {
        guard::sync_auto_start(&policies.resolve_for(&s, &state.chosen));
    }
    if !news {
        return 0;
    }
    if let Err(e) = settings::save(&s) {
        eprintln!("{e}");
        return 1;
    }
    // Whoever cannot read it now would write another one over what it has.
    if remembered.is_some() {
        let _ = state::save(&state);
    }
    // A copy that was opening may have read the file a moment before.
    if instance::Primary::is_running() {
        tell();
    }
    0
}

/// The program has no console of its own. When it is called from one, without redirection, the answer goes there.
fn attach_console() {
    use windows::Win32::System::Console::*;
    unsafe {
        let redirected = GetStdHandle(STD_OUTPUT_HANDLE).is_ok_and(|h| !h.is_invalid() && !h.0.is_null());
        if !redirected {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

/// `--status`: inventory for Intune and support. Field names and order are the ones of 1.x; new ones go at the end.
pub fn status() -> String {
    let policies = guard::policies();
    let s = guard::in_force(&policies, &settings::load());
    let k = install::kind();
    let mut keys = keys::Table::build(&s, |_| false).lines();
    keys.sort();
    let mode = match policies.mode {
        Enforcement::Enforced => "Enforced",
        Enforcement::Seed => "SeedDefaults",
        Enforcement::Kiosk => "EnforcedLockedUi",
    };
    let u = updater::status();
    let guardian = tasks::every_minute(if k == Installed::Machine {
        Task::Guardian { every_minute: false }
    } else {
        Task::UserGuardian
    });
    let fields: Vec<(&str, serde_json::Value)> = vec![
        ("product", "Atlas ScreenShot".into()),
        ("version", version().into()),
        ("installScope", install::label(k).into()),
        ("machineMsiInstalled", install::machine_exe().is_some().into()),
        ("language", s.language.as_str().into()),
        ("themeMode", s.theme_mode.as_str().into()),
        ("accentColor", s.accent_color.as_str().into()),
        ("startWithWindows", s.start_with_windows.into()),
        ("replacePrintScreen", s.replace_print_screen.into()),
        ("forcePrintScreenKey", s.force_print_screen_key.into()),
        ("allowPrintScreenFallbacks", s.allow_print_screen_fallbacks.into()),
        ("interceptWinShiftS", s.intercept_win_shift_s.into()),
        ("lockHotkeys", s.lock_hotkeys.into()),
        ("primaryHotkey", s.primary_print_hotkey.as_str().into()),
        ("freeformHotkey", s.freeform_hotkey.as_str().into()),
        ("repeatLastRegionHotkey", s.repeat_last_region_hotkey.as_str().into()),
        ("hotkeyEngine", keys::engine(&s).into()),
        ("osHotkeysRegistered", keys.len().into()),
        ("defaultCaptureMode", s.default_capture_mode.as_str().into()),
        ("postCaptureWorkflow", s.post_capture_workflow.as_str().into()),
        ("defaultDelaySeconds", s.default_delay_seconds.into()),
        ("alwaysShowTrayIcon", s.always_show_tray_icon.into()),
        ("trayClickAction", s.tray_click_action.as_str().into()),
        ("companyName", s.company_name.as_str().into()),
        ("enableAutoUpdate", s.enable_auto_update.into()),
        ("autoUpdateMode", s.auto_update_mode.as_str().into()),
        ("updateChannel", s.update_channel.as_str().into()),
        ("preventUserExit", s.prevent_user_exit.into()),
        ("protectionProfile", s.protection_profile.into()),
        ("watchdogEnabled", s.enable_watchdog_guardian.into()),
        ("protectProcessDacl", s.protect_process_dacl.into()),
        ("disableSaveToDisk", s.disable_save_to_disk.into()),
        ("disableQrScanner", s.disable_qr_scanner.into()),
        ("jpegQuality", s.jpeg_quality.into()),
        // The companion is this same program since 2.0: it is always present.
        ("guardianHostPresent", true.into()),
        ("policyEnforcementMode", mode.into()),
        ("activePolicyCount", policies.entries().len().into()),
        ("running", crate::instance::Primary::is_running().into()),
        ("updaterTaskPresent", tasks::exists(Task::Updater).into()),
        ("updaterState", u.state.into()),
        ("updaterVersion", u.version.into()),
        ("updaterMessage", u.message.into()),
        // Since 2.0.2.
        ("recommendedPolicyCount", policies.entries().iter().filter(|e| !e.enforced).count().into()),
        ("unknownPolicies", policies.unknown().into()),
        ("windowsOpensSnippingWithPrintScreen", keys::windows_opens_its_tool().into()),
        ("protectionTaskPresent", guardian.is_some().into()),
        ("protectionTaskEveryMinute", (guardian == Some(true)).into()),
        ("versionAfterRestart", install::after_restart().unwrap_or_default().into()),
    ];
    let body: Vec<String> = fields.iter().map(|(k, v)| format!("  \"{k}\": {v}")).collect();
    format!("{{\n{}\n}}", body.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(line: &str) -> Order {
        parse(&line.split_whitespace().map(str::to_owned).collect::<Vec<_>>())
    }

    fn open(s: Start) -> Order {
        Order::Open(s)
    }

    #[test]
    fn the_window_only_opens_by_itself_for_whoever_prefers_it() {
        let opens = |line: &str, minimized| matches!(p(line), Order::Open(s) if s.opens_window(minimized));
        assert!(opens("", true), "somebody opened the program");
        assert!(!opens("--background", false));
        assert!(!opens("--background --at-logon", true));
        assert!(opens("--background --at-logon", false));
        assert!(!opens("--background --after-update --at-logon", false), "nobody asked for an update");
    }

    #[test]
    fn options_of_the_1x_versions() {
        let s = Start::default();
        assert_eq!(p(""), open(s));
        assert_eq!(p("--background"), open(Start { background: true, ..s }));
        assert_eq!(p("--MINIMIZED"), open(Start { background: true, ..s }));
        assert_eq!(p("--background --after-update"), open(Start { background: true, after_update: true, ..s }));
        assert_eq!(p("--capture Window"), open(Start { capture: Some(Some(Mode::Window)), ..s }));
        assert_eq!(p("--capture"), open(Start { capture: Some(None), ..s }));
        assert_eq!(p("--capture --background"), open(Start { capture: Some(None), background: true, ..s }));
        assert_eq!(p("--version"), Order::Version);
        assert_eq!(p("--status"), Order::Status);
        assert_eq!(p("--quit"), Order::Quit { forget: false });
        assert_eq!(p("/quit"), Order::Quit { forget: false });
        let back = |at_logon, reopen, gave_up| Order::EnsureRunning { at_logon, reopen, gave_up };
        assert_eq!(p("--ensure-running --at-logon"), back(true, false, false));
        assert_eq!(p("--ensure-running --reopen"), back(false, true, false));
        assert_eq!(p("--ensure-running --reopen --gave-up"), back(false, true, true));
        assert_eq!(p("--watchdog 812"), Order::Watch(812));
        assert_eq!(p("--install --quiet"), Order::Install { silent: true, desktop: false });
        assert_eq!(p("--setup"), Order::Install { silent: false, desktop: false });
        assert_eq!(p("--uninstall --silent"), Order::Uninstall);
        assert_eq!(p("--update --silent"), Order::Update { silent: true, by_task: false });
    }

    #[test]
    fn options_between_versions_and_from_the_setup() {
        let s = Start { background: true, after_update: true, confirm: Some(77), ..Start::default() };
        assert_eq!(p("--background --after-update --confirm 77"), open(s));
        assert_eq!(p("--background --at-logon"), open(Start { background: true, at_logon: true, ..Start::default() }));
        assert_eq!(p("--setup-prepare --forget"), Order::SetupPrepare { forget: true });
        assert_eq!(p("--setup-finish"), Order::SetupFinish);
        assert_eq!(p("--setup-remove"), Order::SetupRemove);
        assert_eq!(p("--update --silent --by-task"), Order::Update { silent: true, by_task: true });
        assert_eq!(p("--setup-rollback"), Order::SetupRollback);
        let args = ["--apply-setup", "C:\\x y\\a.msi", "--expect", "2.0.1", "--sha256", "ab"].map(str::to_owned);
        let want = Order::ApplySetup { msi: "C:\\x y\\a.msi".into(), version: "2.0.1".into(), sha256: "ab".into() };
        assert_eq!(parse(&args), want);
    }

    #[test]
    fn choices_of_the_setup() {
        let language = |l| Order::Choose(Some(Choices { language: Some(l), ..Choices::default() }));
        assert_eq!(p("--language en-US"), language(Language::En));
        assert_eq!(p("--language ES"), language(Language::Es));
        assert_eq!(p("--language auto"), language(Language::Auto));
        let start = |on| Order::Choose(Some(Choices { start_with_windows: Some(on), ..Choices::default() }));
        for (line, on) in [("on", true), ("1", true), ("OFF", false), ("0", false)] {
            assert_eq!(p(&format!("--start-with-windows {line}")), start(on));
        }
        let both = Choices { language: Some(Language::Pt), start_with_windows: Some(false) };
        assert_eq!(p("--language pt-BR --start-with-windows 0"), Order::Choose(Some(both)));
        for wrong in [
            "--language",
            "--language fr-FR",
            "--language --background",
            "--start-with-windows",
            "--language pt-BR --start-with-windows maybe",
        ] {
            assert_eq!(p(wrong), Order::Choose(None), "{wrong}");
        }
    }

    #[test]
    fn status_is_json_with_the_fields_of_1x_first() {
        let text = status();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["product"], "Atlas ScreenShot");
        assert_eq!(v["version"], VERSION);
        assert!(v["activePolicyCount"].is_u64());
        let at = |k: &str| text.find(&format!("\"{k}\"")).unwrap();
        assert!(
            at("version") < at("installScope")
                && at("installScope") < at("language")
                && at("jpegQuality") < at("running")
        );
    }
}
