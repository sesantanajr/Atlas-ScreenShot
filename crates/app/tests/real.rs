//! The real program, from the start to the end: windows, one copy at a time, captures and memory.

#[path = "common/real.rs"]
mod real;

use std::time::{Duration, Instant};

use atlas_app::instance;
use real::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const SOON: Duration = Duration::from_secs(12);

#[test]
fn opens_captures_and_closes() {
    let _only = alone();
    let lab = Lab::new("abrir");
    std::fs::write(lab.folder.join("settings.json"), r#"{"PostCaptureWorkflow":"Annotate","AutoUpdateMode":"Off","EnableAutoUpdate":false}"#).unwrap();
    let start = Instant::now();
    let app = lab.start(&exe(), "");
    let hub = lab.wait_window("Window");
    println!("main window after {} ms", start.elapsed().as_millis());
    assert!(instance::Primary::is_running());

    // A second copy only asks the first one to show itself.
    let second = lab.start(&exe(), "");
    assert_eq!(second.ends(SOON), Some(0));
    assert!(app.is_running());

    // Closing the window leaves the program beside the clock.
    unsafe { PostMessageW(Some(hub), WM_CLOSE, Default::default(), Default::default()).unwrap() };
    lab.wait_no_window("Window");
    std::thread::sleep(Duration::from_millis(500));
    assert!(app.is_running());
    println!("idle: {:.1} MB private, {:.1} MB in use", app.memory().0, app.memory().1);

    // A capture is asked for, an area is selected and Esc gives up twice: the area and then the capture.
    assert!(instance::send("CAPTURE:Region"));
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    mouse(overlay, WM_MOUSEMOVE, 100, 100, 0);
    mouse(overlay, WM_LBUTTONDOWN, 100, 100, 1);
    mouse(overlay, WM_MOUSEMOVE, 300, 220, 1);
    mouse(overlay, WM_LBUTTONUP, 300, 220, 0);
    std::thread::sleep(Duration::from_millis(300));
    println!("capturing: {:.1} MB private, {:.1} MB in use", app.memory().0, app.memory().1);
    key(overlay, 0x1B);
    std::thread::sleep(Duration::from_millis(150));
    if lab.window("Overlay").is_some() {
        key(overlay, 0x1B);
    }
    lab.wait_no_window("Overlay");
    std::thread::sleep(Duration::from_millis(3000));
    println!("idle again: {:.1} MB private, {:.1} MB in use", app.memory().0, app.memory().1);

    // The command line closes it.
    let quit = lab.start(&exe(), "--quit");
    assert_eq!(quit.ends(SOON), Some(0));
    assert_eq!(app.ends(SOON), Some(0));
    assert!(!instance::Primary::is_running());
    let saved = std::fs::read_to_string(lab.folder.join("state.json")).unwrap();
    assert!(saved.contains(&format!("\"version\": \"{}\"", env!("CARGO_PKG_VERSION"))), "{saved}");
}

/// Many captures in a row do not leave memory behind.
#[test]
fn captures_leave_no_memory_behind() {
    let _only = alone();
    let lab = Lab::new("memoria");
    std::fs::write(lab.folder.join("settings.json"), r#"{"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#).unwrap();
    let app = lab.start(&exe(), "--background");
    wait("the program to be ready", || instance::Primary::is_running().then_some(()));
    std::thread::sleep(Duration::from_millis(500));
    println!("before: {:.1} MB private, {:.1} MB in use", app.memory().0, app.memory().1);
    let mut after = Vec::new();
    for i in 0..9 {
        assert!(instance::send("CAPTURE:Region"));
        let overlay = lab.wait_window("Overlay");
        std::thread::sleep(Duration::from_millis(200));
        mouse(overlay, WM_MOUSEMOVE, 100, 100, 0);
        mouse(overlay, WM_LBUTTONDOWN, 100, 100, 1);
        mouse(overlay, WM_MOUSEMOVE, 700, 500, 1);
        mouse(overlay, WM_LBUTTONUP, 700, 500, 0);
        std::thread::sleep(Duration::from_millis(150));
        while lab.window("Overlay").is_some() {
            key(overlay, 0x1B);
            std::thread::sleep(Duration::from_millis(80));
        }
        // The graphics rest a while after the last window closes.
        if i % 3 == 2 {
            std::thread::sleep(Duration::from_millis(3000));
            after.push(app.memory().0);
        }
    }
    println!("after every three captures: {after:.1?} MB private, {:.1} MB in use", app.memory().1);
    assert!(after[2] < after[0] + 12.0, "{after:?}");
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// Looks at the real screen, so it only runs when asked for, and says nothing about what is on it.
#[test]
#[ignore = "reads the screen"]
fn copies_the_screen() {
    use atlas_app::screen::Desktop;
    unsafe { std::env::remove_var("ATLAS_TEST_SCREEN") };
    for with_pointer in [false, true] {
        let t = Instant::now();
        let d = Desktop::grab(with_pointer, 16_384).unwrap();
        let ms = t.elapsed().as_millis();
        let px = d.image.px();
        let opaque = px.data.chunks_exact(4).all(|p| p[3] == 255);
        let colors: std::collections::HashSet<&[u8]> = px.data.chunks_exact(4).step_by(997).collect();
        println!("{} x {} px, {} monitor(s) at {:?}, {} windows, {ms} ms", px.w, px.h, d.monitors.len(), d.monitors.iter().map(|m| m.scale).collect::<Vec<_>>(), d.windows.len());
        assert!(opaque && colors.len() > 1 && !d.monitors.is_empty());
        assert!(d.area().contains(d.pointer));
    }
}

#[test]
fn background_shows_nothing() {
    let _only = alone();
    let lab = Lab::new("fundo");
    std::fs::write(lab.folder.join("settings.json"), r#"{"StartWithWindows":false,"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#).unwrap();
    // The entry of the installer, for somebody who turned the start with Windows off.
    let not_wanted = lab.start(&exe(), "--background --at-logon");
    assert_eq!(not_wanted.ends(SOON), Some(0));

    let app = lab.start(&exe(), "--background");
    wait("the program to be ready", || instance::Primary::is_running().then_some(()));
    std::thread::sleep(Duration::from_millis(1500));
    assert!(lab.windows().is_empty(), "{:?}", lab.windows());
    println!("in the background: {:.1} MB private, {:.1} MB in use", app.memory().0, app.memory().1);
    assert!(instance::send("ACTIVATE"));
    lab.wait_window("Window");
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}
