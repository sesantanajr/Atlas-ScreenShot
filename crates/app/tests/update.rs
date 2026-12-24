//! The program updates itself for real: it finds a release, downloads it, takes its place, opens again and, when the new
//! version does not open, comes back. Everything happens on a desktop that nobody sees.
#![cfg(debug_assertions)]

#[path = "common/real.rs"]
mod real;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use atlas_app::strings::{T, set_language, t, tf};
use atlas_app::{instance, tools, zip};
use atlas_core::crypto;
use atlas_core::settings::Language;
use real::*;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

const THIS: &str = env!("CARGO_PKG_VERSION");
const LIMIT: Duration = Duration::from_secs(30);

/// Number of a newer version, with the same length.
fn next() -> String {
    let (major, rest) = THIS.split_once('.').unwrap();
    format!("{}.{rest}", major.parse::<u32>().unwrap() + 1)
}

/// The same program with another version number: every text with the number is changed.
fn renumbered(exe: &[u8], version: &str) -> Vec<u8> {
    let mut b = exe.to_vec();
    let (from, mut i, mut n) = (THIS.as_bytes(), 0, 0);
    while i + from.len() <= b.len() {
        if b[i..].starts_with(from) {
            b[i..i + from.len()].copy_from_slice(version.as_bytes());
            n += 1;
        }
        i += 1;
    }
    assert!(n > 0);
    b
}

struct Case {
    lab: Lab,
    exe: PathBuf,
}

/// A test that fails must not leave a copy running: the next one would talk to it.
impl Drop for Case {
    fn drop(&mut self) {
        if instance::Primary::is_running() {
            instance::ask_to_quit();
            instance::wait_gone(Duration::from_secs(10));
        }
    }
}

/// Package with the next version. Compressing it takes a while, so all the tests share it.
fn package() -> &'static [u8] {
    static P: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let new = renumbered(&std::fs::read(real::exe()).unwrap(), &next());
        zip::pack(&[("README.md", b"Atlas"), ("AtlasScreenShot.exe", &new)])
    })
}

/// A portable copy in a folder of its own, a page of releases with a newer version, and settings that must survive.
fn case(tag: &str) -> Case {
    let lab = Lab::new(tag);
    let (app, feed) = (lab.folder.join("app"), lab.folder.join("releases"));
    for d in [&app, &feed] {
        std::fs::create_dir_all(d).unwrap();
    }
    let exe = app.join("AtlasScreenShot.exe");
    std::fs::copy(real::exe(), &exe).unwrap();
    let name = format!("Atlas-ScreenShot-{}-portable-x64.zip", next());
    std::fs::write(feed.join("SHA256SUMS.txt"), format!("{}  {name}\n", crypto::hex(&crypto::sha256(package()))))
        .unwrap();
    std::fs::write(feed.join(name), package()).unwrap();
    std::fs::write(feed.join("latest.txt"), next()).unwrap();
    std::fs::write(lab.folder.join("settings.json"), r#"{"JpegQuality":81,"Language":"es-ES","ThemeMode":"Dark"}"#)
        .unwrap();
    unsafe {
        std::env::set_var("ATLAS_TEST_RELEASES", &feed);
        std::env::remove_var("ATLAS_TEST_BROKEN");
    }
    Case { lab, exe }
}

fn version_of(exe: &Path) -> String {
    let out = Command::new(exe).arg("--version").output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn log(lab: &Lab) -> String {
    std::fs::read_to_string(lab.folder.join("Local/Logs/atlas.log")).unwrap_or_default()
}

/// The previous program is beside it, with another name. On a very busy computer, the copy to the disk alone may take
/// many seconds.
fn wait_in_place(exe: &Path) {
    let there = || files(exe).iter().any(|f| f.ends_with(".old")).then_some(());
    wait_up_to(LIMIT, "the new version to be in place", there);
}

fn files(exe: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(exe.parent().unwrap())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

fn close() {
    assert!(instance::ask_to_quit());
    assert!(instance::wait_gone(LIMIT));
}

#[test]
fn updates_by_itself_in_silence() {
    let _only = alone();
    let c = case("sozinho");
    let start = Instant::now();
    let old = c.lab.start(&c.exe, "--background");
    // Nothing appears while it finds, downloads and replaces the version.
    loop {
        assert!(c.lab.windows().is_empty(), "something appeared: {:?}", c.lab.windows());
        if let Some(code) = old.ends(Duration::from_millis(10)) {
            assert_eq!(code, 0, "{}", log(&c.lab));
            break;
        }
        assert!(start.elapsed() < LIMIT, "{}", log(&c.lab));
    }
    println!("replaced after {} ms", start.elapsed().as_millis());
    assert!(instance::Primary::is_running(), "{}", log(&c.lab));
    assert_eq!(version_of(&c.exe), next());
    wait("the leftovers to go", || (files(&c.exe) == ["AtlasScreenShot.exe"]).then_some(()));
    // The person finds the same settings, and the window opens in the new version.
    let s = std::fs::read_to_string(c.lab.folder.join("settings.json")).unwrap();
    for part in ["\"JpegQuality\": 81", "\"Language\": \"es-ES\"", "\"ThemeMode\": \"Dark\""] {
        assert!(s.contains(part), "{part}: {s}");
    }
    assert!(instance::send("ACTIVATE"));
    c.lab.wait_window("Window");
    close();
    let state = std::fs::read_to_string(c.lab.folder.join("state.json")).unwrap();
    assert!(state.contains(&format!("\"version\": \"{}\"", next())), "{state}");
}

#[test]
fn comes_back_when_the_new_version_does_not_open() {
    let _only = alone();
    let c = case("volta");
    unsafe { std::env::set_var("ATLAS_TEST_BROKEN", "1") };
    let old = c.lab.start(&c.exe, "--background");
    assert_eq!(old.ends(LIMIT), Some(1), "{}", log(&c.lab));
    // The previous version is in its place, open, and remembers which one failed.
    wait("the previous version to open", || instance::Primary::is_running().then_some(()));
    assert_eq!(version_of(&c.exe), THIS);
    let state = || std::fs::read_to_string(c.lab.folder.join("state.json")).unwrap();
    assert!(state().contains(&format!("\"broken_version\": \"{}\"", next())), "{}", state());
    close();

    // Even when it is time to check again, that version is not installed by itself another time.
    let file = c.lab.folder.join("settings.json");
    let s = std::fs::read_to_string(&file).unwrap();
    let s: String = s
        .lines()
        .filter(|l| !l.contains("LastUpdateCheckUtc") && !l.contains("LastAttempted"))
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(&file, s).unwrap();
    let again = c.lab.start(&c.exe, "--background");
    wait("the check", || std::fs::read_to_string(&file).unwrap().contains("LastUpdateCheckUtc\": \"20").then_some(()));
    std::thread::sleep(Duration::from_millis(1500));
    assert!(again.is_running(), "{}", log(&c.lab));
    assert_eq!(version_of(&c.exe), THIS);
    close();
}

/// A release that breaks before it can look for the next one would otherwise stay for ever.
#[test]
fn a_version_that_never_opens_is_replaced() {
    let _only = alone();
    let c = case("quebrada");
    unsafe { std::env::set_var("ATLAS_TEST_BROKEN", THIS) };
    for n in 1..4 {
        assert_eq!(c.lab.start(&c.exe, "--background").ends(LIMIT), Some(3), "start {n}: {}", log(&c.lab));
    }
    assert_eq!(version_of(&c.exe), THIS);
    // The fourth start looks for a newer version before anything else.
    assert_eq!(c.lab.start(&c.exe, "--background").ends(LIMIT), Some(0), "{}", log(&c.lab));
    assert_eq!(version_of(&c.exe), next());
    wait("the new version to open", || instance::Primary::is_running().then_some(()));
    assert!(c.lab.windows().is_empty(), "it was opened in the background: {:?}", c.lab.windows());
    close();
}

/// The previous version is still there, waiting to know whether the new one works, but nobody talks to it any more.
#[test]
fn the_new_version_hears_what_is_said_during_the_change() {
    let _only = alone();
    let c = case("troca");
    let old = c.lab.start(&c.exe, "--background");
    wait("the previous version to open", || instance::Primary::is_running().then_some(()));
    let end = Instant::now() + LIMIT;
    while instance::Primary::is_running() {
        assert!(Instant::now() < end, "{}", log(&c.lab));
    }
    // Somebody opens the program from its shortcut at this moment.
    wait("somebody to hear", || instance::send("ACTIVATE").then_some(()));
    c.lab.wait_window("Window");
    assert_eq!(old.ends(LIMIT), Some(0), "{}", log(&c.lab));
    assert_eq!(version_of(&c.exe), next());
    close();
}

#[test]
fn the_command_line_updates_an_open_program() {
    let _only = alone();
    let c = case("comando");
    std::fs::write(c.lab.folder.join("settings.json"), r#"{"AutoUpdateMode":"Manual","JpegQuality":81}"#).unwrap();
    let old = c.lab.start(&c.exe, "");
    c.lab.wait_window("Window");
    let command = c.lab.start(&c.exe, "--update --silent");
    assert_eq!(command.ends(LIMIT), Some(0), "{}", log(&c.lab));
    assert_eq!(old.ends(LIMIT), Some(0), "{}", log(&c.lab));
    wait("the new version to open", || instance::Primary::is_running().then_some(()));
    assert_eq!(version_of(&c.exe), next());
    close();
    // There is nothing newer now.
    let command = c.lab.start(&c.exe, "--update --silent");
    assert_eq!(command.ends(LIMIT), Some(0));
    assert_eq!(files(&c.exe).iter().filter(|f| f.ends_with(".exe")).count(), 1);
}

/// What a portable copy from 1.1.0 to 1.2.3 does: it changes its own file, opens the new one with nothing but
/// `--background` and only then closes.
#[test]
fn waits_for_the_first_versions_to_close() {
    let _only = alone();
    let c = case("antiga");
    std::fs::write(c.lab.folder.join("settings.json"), r#"{"AutoUpdateMode":"Manual","JpegQuality":81}"#).unwrap();
    let old = c.lab.start(&c.exe, "--background");
    wait("the first copy to open", || instance::Primary::is_running().then_some(()));
    let state = c.lab.folder.join("state.json");
    // 1.x did not have this file.
    let _ = std::fs::remove_file(&state);
    std::fs::rename(&c.exe, c.exe.with_extension("exe.old")).unwrap();
    std::fs::copy(real::exe(), &c.exe).unwrap();
    let new = c.lab.start(&c.exe, "--background");
    assert_eq!(new.ends(Duration::from_millis(1500)), None, "it gave up");
    assert!(old.is_running());
    // The first one closes without waiting for anybody.
    instance::ask_to_quit();
    assert_eq!(old.ends(LIMIT), Some(0));
    wait("the new one to take its place", || instance::Primary::is_running().then_some(()));
    assert!(new.is_running());
    close();
    assert_eq!(new.ends(LIMIT), Some(0));
}

/// The company tells people when there is something to do, or does it by itself.
#[test]
fn hidden_updates_show_no_message_either() {
    let _only = alone();
    for hidden in [false, true] {
        let c = case("aviso");
        let company = Company::new();
        company.requires(&[("AutoUpdateMode", "NotifyOnly"), ("HideUpdateSettings", if hidden { "1" } else { "0" })]);
        let app = c.lab.start(&c.exe, "--background");
        let file = c.lab.folder.join("settings.json");
        wait("the check", || {
            let s: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).ok()?).ok()?;
            s["LastUpdateCheckUtc"].as_str().filter(|s| !s.is_empty()).map(|_| ())
        });
        if hidden {
            std::thread::sleep(Duration::from_millis(1500));
            assert!(c.lab.window("Card").is_none(), "{:?}", c.lab.windows());
        } else {
            c.lab.wait_window("Card");
        }
        close();
        assert_eq!(app.ends(LIMIT), Some(0));
    }
}

/// The main window is open when the new version takes its place, so the program waits.
fn in_place(c: &Case) -> (Running, HWND) {
    // Somebody opens the window after the download has begun. Until then, the file cannot change its name.
    let held = hold(&c.exe, 1);
    let app = c.lab.start(&c.exe, "--background");
    wait_up_to(LIMIT, "the download", || files(&c.exe).iter().any(|f| f.ends_with(".new")).then_some(()));
    assert!(instance::send("ACTIVATE"));
    let hub = c.lab.wait_window("Window");
    drop(held);
    wait_in_place(&c.exe);
    assert_eq!(app.ends(Duration::from_secs(1)), None, "{}", log(&c.lab));
    assert_eq!(version_of(&c.exe), next());
    (app, hub)
}

fn shows(c: &Case, window: HWND, text: &str) {
    wait(text, || words(&c.lab, window).contains(text).then_some(()));
}

/// The previous version ends and the new one opens.
fn changes(c: &Case, app: &Running) {
    assert_eq!(app.ends(LIMIT), Some(0), "{}", log(&c.lab));
    wait("the new version to open", || instance::Primary::is_running().then_some(()));
    close();
}

/// Nobody loses what is open. The page says what is missing, and whoever is in a hurry does not have to close anything.
#[test]
fn a_version_that_is_in_place_waits_for_the_windows() {
    let _only = alone();
    let c = case("janela");
    let (app, hub) = in_place(&c);
    set_language(Language::Es);
    let title = tf(T::UpdateInPlace, &[("v", &next())]);
    shows(&c, hub, &title);
    press(&c.lab, hub, &title);
    shows(&c, hub, t(T::UpdateInPlaceText));
    press(&c.lab, hub, t(T::RestartNow));
    changes(&c, &app);
}

/// The file is already the new one. A policy that turns the updates off now is about the next one.
#[test]
fn a_version_that_is_in_place_opens_after_updates_are_turned_off() {
    let _only = alone();
    for asked in [true, false] {
        let c = case("desligada");
        let company = Company::new();
        let (app, hub) = in_place(&c);
        company.requires(&[("EnableAutoUpdate", "0"), ("AppLanguage", "en-US")]);
        set_language(Language::En);
        let title = tf(T::UpdateInPlace, &[("v", &next())]);
        shows(&c, hub, &title);
        if asked {
            press(&c.lab, hub, &title);
            shows(&c, hub, t(T::UpdateInPlaceText));
            press(&c.lab, hub, t(T::RestartNow));
        } else {
            // As soon as the windows are closed: it is what the page says.
            unsafe { PostMessageW(Some(hub), WM_CLOSE, Default::default(), Default::default()).unwrap() };
        }
        changes(&c, &app);
    }
}

/// A version was found while the window was open. When it closes, what counts is what was decided last.
#[test]
fn a_version_waits_for_the_window_and_asks_again_what_to_do() {
    let _only = alone();
    for mode in ["AutoInstall", "NotifyOnly"] {
        let c = case("espera");
        let company = Company::new();
        company.requires(&[("AutoUpdateMode", "AutoInstall"), ("AppLanguage", "es-ES")]);
        let app = c.lab.start(&c.exe, "");
        let hub = c.lab.wait_window("Window");
        let found = |l: Language| {
            set_language(l);
            shows(&c, hub, &tf(T::UpdateReady, &[("v", &next())]));
        };
        found(Language::Es);
        company.requires(&[("AutoUpdateMode", mode), ("AppLanguage", "en-US")]);
        found(Language::En);
        unsafe { PostMessageW(Some(hub), WM_CLOSE, Default::default(), Default::default()).unwrap() };
        if mode == "AutoInstall" {
            changes(&c, &app);
        } else {
            assert_eq!(app.ends(Duration::from_secs(6)), None, "{}", log(&c.lab));
            assert_eq!(version_of(&c.exe), THIS);
            close();
        }
    }
}

/// With either of them, no picture goes from one version to the next.
const NOTHING_STAYS: [(&str, &str); 2] = [("DisableSaveToDisk", "1"), ("MaxHistoryItems", "0")];

/// The company keeps the pictures out of the disk.
fn without_saving(c: &Case, more: &[(&str, &str)]) -> (Company, Running, HWND) {
    where_nothing_stays(c, NOTHING_STAYS[0], more)
}

fn where_nothing_stays(c: &Case, why: (&str, &str), more: &[(&str, &str)]) -> (Company, Running, HWND) {
    std::fs::write(c.lab.folder.join("settings.json"), r#"{"AutoUpdateMode":"NotifyOnly"}"#).unwrap();
    let company = Company::new();
    let all = [why, ("PostCaptureWorkflow", "Annotate"), ("AppLanguage", "en-US")];
    company.requires(&[&all, more].concat());
    set_language(Language::En);
    let app = c.lab.start(&c.exe, "");
    let hub = c.lab.wait_window("Window");
    let title = tf(T::UpdateReady, &[("v", &next())]);
    shows(c, hub, &title);
    press(&c.lab, hub, &title);
    shows(c, hub, t(T::InstallNow));
    (company, app, hub)
}

/// Somebody selects an area and draws a rectangle there.
fn draw(c: &Case) -> HWND {
    assert!(instance::send("CAPTURE:Region"));
    let overlay = c.lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    drag(overlay, (100, 100), (900, 600));
    key(overlay, b'R' as u16);
    drag(overlay, (200, 200), (400, 300));
    std::thread::sleep(Duration::from_millis(200));
    overlay
}

#[test]
fn an_update_does_not_take_a_drawing_that_cannot_be_kept() {
    let _only = alone();
    // Whoever does not copy each capture by itself has the drawing nowhere else, even before changing it in the editor.
    for copies in ["1", "0"] {
        let c = case("desenho");
        let (_company, app, hub) = without_saving(&c, &[("AutoCopyToClipboard", copies)]);

        // Somebody asks for the update and draws while it is on its way. The window stays out of the picture.
        let held = hold(&c.exe, 1);
        press(&c.lab, hub, t(T::InstallNow));
        let overlay = draw(&c);
        drop(held);
        wait_in_place(&c.exe);
        std::thread::sleep(Duration::from_secs(1));
        assert!(c.lab.window("Overlay").is_some(), "the capture went away: {}", log(&c.lab));

        // It goes on in the editor, which asks before it closes.
        press(&c.lab, overlay, &tools::with_key(t(T::OpenEditor), "Ctrl+E"));
        let editor = c.lab.wait_window("Editor");
        if copies == "1" {
            draw_in_the_editor(editor);
        }
        let hub = c.lab.wait_window("Window");
        shows(&c, hub, t(T::UpdateInPlaceText));
        press(&c.lab, hub, t(T::RestartNow));
        shows(&c, editor, t(T::DiscardTitle));
        assert!(app.is_running(), "{}", log(&c.lab));
        press(&c.lab, editor, t(T::DiscardClose));
        c.lab.wait_no_window("Editor");
        press(&c.lab, hub, t(T::RestartNow));
        changes(&c, &app);
    }
}

/// It is on the screen because somebody needs it there, and it is nowhere else.
#[test]
fn an_update_does_not_take_a_picture_that_is_pinned() {
    let _only = alone();
    for why in NOTHING_STAYS {
        let c = case("fixada");
        let (_company, app, hub) = where_nothing_stays(&c, why, &[]);
        let overlay = draw(&c);
        press(&c.lab, overlay, &tools::with_key(t(T::Pin), "Ctrl+P"));
        let pin = c.lab.wait_window("Pin");
        press(&c.lab, hub, t(T::InstallNow));
        let card = c.lab.wait_window("Card");
        shows(&c, card, t(T::PinsBusy));
        assert!(app.is_running() && c.lab.window("Pin").is_some(), "{}", log(&c.lab));
        assert_eq!(version_of(&c.exe), THIS);
        unsafe { PostMessageW(Some(pin), WM_CLOSE, Default::default(), Default::default()).unwrap() };
        c.lab.wait_no_window("Pin");
        press(&c.lab, hub, t(T::InstallNow));
        changes(&c, &app);
    }
}

/// A script updates the program while somebody draws. The new version is in its place, and opens the next time.
#[test]
fn the_command_line_does_not_take_a_drawing_that_cannot_be_kept() {
    let _only = alone();
    let c = case("script");
    let (_company, app, _) = where_nothing_stays(&c, NOTHING_STAYS[1], &[]);
    let overlay = draw(&c);
    press(&c.lab, overlay, &tools::with_key(t(T::OpenEditor), "Ctrl+E"));
    let editor = c.lab.wait_window("Editor");
    draw_in_the_editor(editor);
    let command = c.lab.start(&c.exe, "--update --silent");
    shows(&c, editor, t(T::DiscardTitle));
    assert_eq!(command.ends(LIMIT), Some(0), "{}", log(&c.lab));
    assert!(app.is_running() && c.lab.window("Editor").is_some(), "{}", log(&c.lab));
    assert_eq!(version_of(&c.exe), next());
    press(&c.lab, editor, t(T::DiscardClose));
    c.lab.wait_no_window("Editor");
    // The program that is open does not know what the script did, and the button still takes it to the new version.
    let hub = c.lab.wait_window("Window");
    press(&c.lab, hub, t(T::InstallNow));
    changes(&c, &app);
    assert_eq!(version_of(&c.exe), next());
}

/// The company wants this copy open, and a script cannot close it. Then there is no reason to ask about the drawing.
#[test]
fn a_copy_that_stays_open_asks_nothing() {
    let _only = alone();
    let c = case("protegida");
    let (company, app, _) = without_saving(&c, &[("PreventUserExit", "1")]);
    let overlay = draw(&c);
    press(&c.lab, overlay, &tools::with_key(t(T::OpenEditor), "Ctrl+E"));
    let editor = c.lab.wait_window("Editor");
    draw_in_the_editor(editor);
    let command = c.lab.start(&c.exe, "--update --silent");
    wait_in_place(&c.exe);
    wait("the answer", || log(&c.lab).contains("a request to close was refused").then_some(()));
    assert!(!words(&c.lab, editor).contains(t(T::DiscardTitle)));
    assert!(app.is_running());
    // It waits a while for the copy that does not close.
    command.end();
    company.requires(&[]);
    close();
}

/// For an instant it hears nobody. A plain request to close would take the drawing, and it is not asked then either.
#[test]
fn a_busy_copy_is_asked_again_before_it_loses_a_drawing() {
    let _only = alone();
    let c = case("ocupada");
    let (_company, app, _) = without_saving(&c, &[]);
    let overlay = draw(&c);
    press(&c.lab, overlay, &tools::with_key(t(T::OpenEditor), "Ctrl+E"));
    let editor = c.lab.wait_window("Editor");
    draw_in_the_editor(editor);
    let in_place = || files(&c.exe).iter().any(|f| f.ends_with(".old"));
    let command = c.lab.start(&c.exe, "--update --silent");
    // Somebody who says nothing holds the line until a while after the new version is in its place.
    let mut end = None;
    while end.is_none_or(|e| Instant::now() < e) {
        let line = std::fs::OpenOptions::new().write(true).open(instance::pipe_name());
        let part = Instant::now();
        while line.is_ok() && part.elapsed() < Duration::from_millis(1400) && end.is_none_or(|e| Instant::now() < e) {
            if end.is_none() && in_place() {
                end = Some(Instant::now() + Duration::from_millis(1500));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    shows(&c, editor, t(T::DiscardTitle));
    assert!(app.is_running(), "{}", log(&c.lab));
    command.end();
    press(&c.lab, editor, t(T::DiscardClose));
    c.lab.wait_no_window("Editor");
    close();
}

/// Somebody who does not want updates does not get one because the file that says so was out of reach.
#[test]
fn nothing_is_updated_before_the_settings_are_known() {
    let _only = alone();
    let c = case("aguarda");
    let file = c.lab.folder.join("settings.json");
    std::fs::write(&file, r#"{"AutoUpdateMode":"Off","EnableAutoUpdate":false,"JpegQuality":81}"#).unwrap();
    let written = || std::fs::metadata(&file).unwrap().modified().unwrap();
    let (held, before) = (hold(&file, 0), written());
    let app = c.lab.start(&c.exe, "--background");
    wait("the program to open", || instance::send("ANYBODY").then_some(()));
    assert_eq!(app.ends(Duration::from_secs(5)), None, "{}", log(&c.lab));
    drop(held);
    wait("the program to read them", || (written() != before).then_some(()));
    assert_eq!(app.ends(Duration::from_secs(2)), None, "{}", log(&c.lab));
    assert_eq!(version_of(&c.exe), THIS);
    close();
}

#[test]
fn damaged_downloads_change_nothing() {
    let _only = alone();
    let c = case("estragado");
    let name = c.lab.folder.join("releases").join(format!("Atlas-ScreenShot-{}-portable-x64.zip", next()));
    let mut b = std::fs::read(&name).unwrap();
    let middle = b.len() / 2;
    b[middle] ^= 1;
    std::fs::write(&name, b).unwrap();
    let app = c.lab.start(&c.exe, "--background");
    wait("the refusal", || log(&c.lab).contains("SHA-256").then_some(()));
    assert!(app.is_running());
    assert_eq!(version_of(&c.exe), THIS);
    assert_eq!(files(&c.exe), ["AtlasScreenShot.exe"]);
    let left = std::fs::read_dir(c.lab.folder.join("Local/Updates")).map_or(0, |d| d.count());
    assert_eq!(left, 0, "the refused package is deleted");
    close();
}
