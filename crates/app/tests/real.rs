//! The real program, from the start to the end: windows, one copy at a time, captures and memory.

#[path = "common/real.rs"]
mod real;

use std::time::{Duration, Instant};

use atlas_app::strings::{T, set_language, t};
use atlas_app::tray::WM_TRAY;
use atlas_app::{instance, tools};
use atlas_core::reg;
use atlas_core::settings::Language;
use real::*;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;

const SOON: Duration = Duration::from_secs(12);

#[test]
fn opens_captures_and_closes() {
    let _only = alone();
    let lab = Lab::new("abrir");
    std::fs::write(
        lab.folder.join("settings.json"),
        r#"{"PostCaptureWorkflow":"Annotate","AutoUpdateMode":"Off","EnableAutoUpdate":false}"#,
    )
    .unwrap();
    let start = Instant::now();
    let app = lab.start(&exe(), "");
    let hub = lab.wait_window("Window");
    println!("main window after {} ms", start.elapsed().as_millis());
    assert!(instance::Primary::is_running());

    // A second copy only asks the first one to show itself.
    let second = lab.start(&exe(), "");
    assert_eq!(second.ends(SOON), Some(0));
    assert!(app.is_running());
    // It does not wait for the first one to hear it, and a window that is closed before that opens again.
    std::thread::sleep(Duration::from_millis(300));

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

/// The whole way, as a person does it: chooses each tool, drags over the picture, sees the mark at once and gets a file
/// with everything that was on the screen.
#[test]
fn every_tool_marks_the_screen_and_the_file() {
    use atlas_app::markup::Tool;
    use atlas_ui::Pixels;
    let _only = alone();
    let lab = Lab::new("ferramentas");
    let out = lab.folder.join("capturas");
    let choices = serde_json::json!({
        "Language": "pt-BR", "EnableAutoUpdate": false, "AutoUpdateMode": "Off", "PostCaptureWorkflow": "Annotate",
        "AutoCopyToClipboard": false, "AutoSaveCaptures": true, "SaveFolder": out,
    });
    std::fs::write(lab.folder.join("settings.json"), choices.to_string()).unwrap();
    let app = lab.start(&exe(), "--capture region");
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    // One place for each tool, in the selection that goes from (100, 100) to (1300, 900).
    let (left, top, w, h) = (100, 100, 1200, 800);
    drag(overlay, (left, top), (left + w - 1, top + h - 1));
    let place = |i: usize| (left + 40 + (i as i32 % 4) * 290, top + 40 + (i as i32 / 4) * 190);
    let part = |px: &Pixels, (x, y): (i32, i32)| px.crop(x - 10, y - 10, 260, 150).data;
    let changed = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).filter(|(p, q)| p != q).count();
    std::thread::sleep(Duration::from_millis(500));
    let tools: Vec<Tool> = Tool::ALL.into_iter().filter(|t| *t != Tool::Select).collect();
    for (i, tool) in tools.iter().enumerate() {
        let at = place(i);
        // The buttons beside the previous mark go away.
        key(overlay, tool.info().2 as u16);
        std::thread::sleep(Duration::from_millis(100));
        let before = part(&picture(overlay), at);
        let end = if matches!(tool, Tool::Step | Tool::Text) { at } else { (at.0 + 220, at.1 + 110) };
        drag(overlay, at, end);
        if *tool == Tool::Text {
            for c in "Atlas".encode_utf16() {
                unsafe { PostMessageW(Some(overlay), WM_CHAR, WPARAM(c as usize), LPARAM(1)).unwrap() };
            }
            // Until then, the letters belong to the text.
            key(overlay, 0x1B);
        }
        wait(&format!("the mark of {tool:?}"), || (changed(&before, &part(&picture(overlay), at)) > 200).then_some(()));
    }
    // Nothing selected, nothing under the pointer: what is left is what goes to the file.
    key(overlay, Tool::Select.info().2 as u16);
    mouse(overlay, WM_MOUSEMOVE, 1500, 60, 0);
    std::thread::sleep(Duration::from_millis(700));
    let screen = picture(overlay);
    keep("real-ferramentas", &screen);
    press(&lab, overlay, "Fixar na tela  (Ctrl+P)");
    lab.wait_no_window("Overlay");
    let file = wait("the file", || {
        let f = std::fs::read_dir(&out).ok()?.next()?.ok()?.path();
        atlas_ui::gfx::init_com();
        atlas_ui::gfx::decode_image_file(&f).ok()
    });
    keep("real-ferramentas-arquivo", &file);
    assert_eq!((file.w, file.h), (w as u32, h as u32));
    for (i, tool) in tools.iter().enumerate() {
        let (x, y) = place(i);
        let (a, b) = (part(&screen, (x, y)), part(&file, (x - left, y - top)));
        let far = a.chunks(4).zip(b.chunks(4)).filter(|(p, q)| (0..3).any(|c| p[c].abs_diff(q[c]) > 40)).count();
        assert!(far < 60, "{tool:?}: {far} pixels of the file are not like the screen");
    }
    assert_eq!(lab.start(&exe(), "--quit").ends(SOON), Some(0));
    assert_eq!(app.ends(SOON), Some(0));
}

/// A portable copy is often opened in the folder of downloads, where a web page can leave a file with the name of a
/// library of Windows.
#[test]
fn ignores_libraries_left_beside_it() {
    use windows::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SetErrorMode};
    let _only = alone();
    let lab = Lab::new("biblioteca");
    let copy = lab.folder.join("AtlasScreenShot.exe");
    std::fs::copy(exe(), &copy).unwrap();
    for name in ["bcrypt", "d2d1", "d3d11", "dcomp", "dwmapi", "dwrite", "uiautomationcore", "userenv", "winhttp"] {
        std::fs::write(lab.folder.join(format!("{name}.dll")), "this is not a library").unwrap();
    }
    // Without a message on the screen when it goes wrong.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS) };
    let out = std::process::Command::new(&copy).arg("--version").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), env!("CARGO_PKG_VERSION"), "{:?}", out.status);
}

/// A screen reader finds the controls by name and uses them.
#[test]
fn assistive_technologies_can_use_it() {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::*;
    let _only = alone();
    let lab = Lab::new("leitor");
    std::fs::write(
        lab.folder.join("settings.json"),
        r#"{"Language":"pt-BR","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#,
    )
    .unwrap();
    let app = lab.start(&exe(), "");
    let hub = lab.wait_window("Window").0 as isize;
    lab.there(|| unsafe {
        let uia: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).unwrap();
        // A hidden window cannot come to the front, and each action would wait two seconds for it.
        uia.SetAutoSetFocus(false).unwrap();
        // Name and type come together with the list: one question for each would take long.
        let cache = uia.CreateCacheRequest().unwrap();
        cache.AddProperty(UIA_NamePropertyId).unwrap();
        cache.AddProperty(UIA_ControlTypePropertyId).unwrap();
        let list = || {
            let root = uia.ElementFromHandle(HWND(hub as _)).unwrap();
            let all =
                root.FindAllBuildCache(TreeScope_Descendants, &uia.CreateTrueCondition().unwrap(), &cache).unwrap();
            (0..all.Length().unwrap()).map(|i| all.GetElement(i).unwrap()).collect::<Vec<_>>()
        };
        let name = |e: &IUIAutomationElement| String::from_utf16_lossy(&e.CachedName().unwrap());
        let find = |n: &str, kind: UIA_CONTROLTYPE_ID| {
            wait(&format!("element {n}"), || {
                list().into_iter().find(|e| name(e) == n && e.CachedControlType().unwrap() == kind)
            })
        };
        let all = list();
        println!("{} elements: {:?}", all.len(), all.iter().map(name).collect::<Vec<_>>());
        // The title bar is the one that Windows describes for every window.
        let ours = |e: &&IUIAutomationElement| e.CachedControlType().unwrap() != UIA_TitleBarControlTypeId;
        let nameless = |page: &str| {
            let all = list();
            let v: Vec<_> = all
                .iter()
                .filter(ours)
                .filter(|e| name(e).trim().is_empty())
                .map(|e| e.CachedControlType().unwrap().0)
                .collect();
            assert!(v.is_empty(), "{page}: elements without a name, of types {v:?}");
        };
        nameless("Capturar");
        for page in ["Recentes", "Atalhos", "Atualizações", "Organização", "Sobre"] {
            let p: IUIAutomationSelectionItemPattern =
                find(page, UIA_TabItemControlTypeId).GetCurrentPatternAs(UIA_SelectionItemPatternId).unwrap();
            p.Select().unwrap();
            wait(page, || p.CurrentIsSelected().unwrap().as_bool().then_some(()));
            nameless(page);
        }

        // Opens a page and turns a preference on.
        let tab = find("Preferências", UIA_TabItemControlTypeId);
        let r = tab.CurrentBoundingRectangle().unwrap();
        assert!(r.right > r.left && r.bottom > r.top, "{r:?}");
        let select: IUIAutomationSelectionItemPattern = tab.GetCurrentPatternAs(UIA_SelectionItemPatternId).unwrap();
        assert!(!select.CurrentIsSelected().unwrap().as_bool());
        select.Select().unwrap();
        wait("the page to open", || select.CurrentIsSelected().unwrap().as_bool().then_some(()));
        nameless("Preferências");
        let toggles: Vec<_> =
            list().into_iter().filter(|e| e.CachedControlType().unwrap() == UIA_CheckBoxControlTypeId).collect();
        println!("{:?}", toggles.iter().map(name).collect::<Vec<_>>());
        let one = toggles.iter().find(|e| e.CurrentIsEnabled().unwrap().as_bool()).unwrap();
        let toggle: IUIAutomationTogglePattern = one.GetCurrentPatternAs(UIA_TogglePatternId).unwrap();
        let before = toggle.CurrentToggleState().unwrap();
        toggle.Toggle().unwrap();
        wait("the preference to change", || (toggle.CurrentToggleState().unwrap() != before).then_some(()));

        // The keyboard focus can be read and moved.
        one.SetFocus().unwrap();
        wait("the focus", || one.CurrentHasKeyboardFocus().unwrap().as_bool().then_some(()));
    });
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// One key does not close a capture with something drawn. Whoever cannot see the warning has to hear it.
#[test]
fn a_warning_is_read_out_loud() {
    let _only = alone();
    let lab = Lab::new("aviso");
    std::fs::write(
        lab.folder.join("settings.json"),
        r#"{"PostCaptureWorkflow":"Annotate","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#,
    )
    .unwrap();
    let app = lab.start(&exe(), "--background");
    wait("the program to be ready", || instance::Primary::is_running().then_some(()));
    assert!(instance::send("CAPTURE:Region"));
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    drag(overlay, (100, 100), (900, 600));
    key(overlay, b'R' as u16);
    drag(overlay, (200, 200), (400, 300));
    // The first one leaves the object.
    key(overlay, 0x1B);
    let h = overlay.0 as isize;
    let said = heard(&lab, overlay, || key(HWND(h as _), 0x1B));
    assert_eq!(said.as_deref(), Some(t(T::EscAgain)));
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// Another monitor, or the setup of a new version, may arrive in the middle of a drawing.
#[test]
fn a_drawing_survives_what_closes_the_capture() {
    let _only = alone();
    let lab = Lab::new("interrompida");
    std::fs::write(
        lab.folder.join("settings.json"),
        r#"{"PostCaptureWorkflow":"Annotate","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#,
    )
    .unwrap();
    let app = lab.start(&exe(), "--background");
    wait("the program to be ready", || instance::Primary::is_running().then_some(()));
    let draw = || {
        assert!(instance::send("CAPTURE:Region"));
        let overlay = lab.wait_window("Overlay");
        std::thread::sleep(Duration::from_millis(300));
        drag(overlay, (100, 100), (900, 600));
        key(overlay, b'R' as u16);
        drag(overlay, (200, 200), (400, 300));
        std::thread::sleep(Duration::from_millis(100));
    };
    draw();
    let post = |w, m| unsafe { PostMessageW(Some(w), m, Default::default(), Default::default()).unwrap() };
    post(lab.host(), WM_DISPLAYCHANGE);
    let editor = lab.wait_window("Editor");
    lab.wait_no_window("Overlay");
    std::thread::sleep(Duration::from_millis(400));
    keep("real-interrompida", &picture(editor));
    post(editor, WM_CLOSE);
    std::thread::sleep(Duration::from_millis(400));
    assert!(lab.window("Editor").is_some(), "nobody saved it: it asks before closing");

    // The version that opens next finds the one of the editor and the one that was still on the screen.
    draw();
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
    let kept = std::fs::read_to_string(lab.folder.join("Local/Session/index.json")).unwrap_or_default();
    assert_eq!(kept.matches(".png").count(), 2, "{kept}");
}

/// A picture leaves in many ways, and the company wants its watermark in all of them.
#[test]
fn the_watermark_of_the_company_is_in_everything_that_leaves() {
    let _only = alone();
    let lab = Lab::new("marca");
    let company = Company::new();
    let require = |workflow: &str, language: &str| {
        company.requires(&[
            ("EnforceWatermark", "1"),
            ("AutoSaveCaptures", "1"),
            ("PostCaptureWorkflow", workflow),
            ("AppLanguage", language),
        ]);
    };
    require("OpenStudio", "en-US");
    let out = lab.folder.join("capturas");
    let choices = serde_json::json!({ "AutoCopyToClipboard": false, "EnableAutoUpdate": false, "SaveFolder": out });
    std::fs::write(lab.folder.join("settings.json"), choices.to_string()).unwrap();
    // White letters in the corner of a screen where there is nothing.
    let signed = |file: &std::path::Path| {
        atlas_ui::gfx::init_com();
        let px = atlas_ui::gfx::decode_image_file(file).unwrap();
        let corner = px.crop(px.w as i32 - 200, px.h as i32 - 50, 200, 50);
        corner.data.chunks(4).filter(|p| p[..3].iter().all(|c| *c > 180)).count() > 40
    };

    // The one that goes on in the editor is saved before anybody finishes it.
    let app = lab.start(&exe(), "--capture region");
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    drag(overlay, (100, 100), (900, 600));
    let editor = lab.wait_window("Editor");
    // Until it is complete it has another name.
    let saved = wait("the file", || {
        std::fs::read_dir(&out).ok()?.flatten().map(|f| f.path()).find(|f| f.extension().is_some_and(|e| e == "png"))
    });
    assert!(signed(&saved), "{saved:?}");
    // The editor changes its language when the program already knows what else the company wants.
    require("Annotate", "es-ES");
    set_language(Language::Es);
    wait("the policies", || words(&lab, editor).lines().any(|w| w == t(T::Watermark)).then_some(()));
    unsafe { PostMessageW(Some(editor), WM_CLOSE, Default::default(), Default::default()).unwrap() };
    lab.wait_no_window("Editor");

    // The one that nobody finished waits for the next version among the recent captures.
    assert!(instance::send("CAPTURE:Region"));
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    drag(overlay, (100, 100), (900, 600));
    key(overlay, b'R' as u16);
    drag(overlay, (200, 200), (400, 300));
    std::thread::sleep(Duration::from_millis(100));
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
    let kept: Vec<_> =
        std::fs::read_dir(lab.folder.join("Local/Session")).unwrap().flatten().map(|f| f.path()).collect();
    let pictures: Vec<_> = kept.iter().filter(|f| f.extension().is_some_and(|e| e == "png")).collect();
    assert_eq!(pictures.len(), 2, "{kept:?}");
    for f in pictures {
        assert!(signed(f), "{f:?}");
    }
}

/// The editor closes without asking, because the picture is on the screen. When it leaves the screen, it is not lost.
#[test]
fn a_picture_that_is_pinned_from_the_editor_is_also_a_recent_capture() {
    let _only = alone();
    let lab = Lab::new("fixada");
    set_language(Language::En);
    let out = lab.folder.join("capturas");
    let choices = serde_json::json!({
        "Language": "en-US", "PostCaptureWorkflow": "OpenStudio", "AutoSaveCaptures": true, "SaveFolder": out,
        "AutoCopyToClipboard": false, "EnableAutoUpdate": false,
    });
    std::fs::write(lab.folder.join("settings.json"), choices.to_string()).unwrap();
    let app = lab.start(&exe(), "--capture region");
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    drag(overlay, (100, 100), (900, 600));
    let editor = lab.wait_window("Editor");
    draw_in_the_editor(editor);
    press(&lab, editor, t(T::Pin));
    let pin = lab.wait_window("Pin");
    unsafe {
        PostMessageW(Some(editor), WM_CLOSE, Default::default(), Default::default()).unwrap();
        PostMessageW(Some(pin), WM_CLOSE, Default::default(), Default::default()).unwrap();
    }
    lab.wait_no_window("Editor");
    lab.wait_no_window("Pin");
    std::thread::sleep(Duration::from_millis(500));
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
    let kept = std::fs::read_to_string(lab.folder.join("Local/Session/index.json")).unwrap_or_default();
    assert_eq!(kept.matches("\"file\":").count(), 2, "{kept}");
    // What is saved without being asked for is the capture, and not each thing that is done with it.
    assert_eq!(std::fs::read_dir(out).unwrap().count(), 1);
}

/// A drawing goes on in the editor. It asks before it closes only when the drawing did not stay anywhere else. The folder
/// may be a drive that is not there, and here there is a file in its place.
#[test]
fn a_drawing_that_is_nowhere_else_is_not_lost_with_the_editor() {
    let _only = alone();
    for (recent, saves, folder, asks) in [
        ("24", false, "capturas", false),
        ("24", true, "ocupado\\capturas", false),
        ("0", true, "capturas", false),
        ("0", true, "ocupado\\capturas", true),
        ("0", false, "capturas", true),
    ] {
        let lab = Lab::new("sozinho");
        std::fs::write(lab.folder.join("ocupado"), "x").unwrap();
        let company = Company::new();
        company.requires(&[("MaxHistoryItems", recent)]);
        set_language(Language::En);
        let choices = serde_json::json!({
            "Language": "en-US", "PostCaptureWorkflow": "Annotate", "AutoCopyToClipboard": false,
            "AutoSaveCaptures": saves, "SaveFolder": lab.folder.join(folder), "EnableAutoUpdate": false,
        });
        std::fs::write(lab.folder.join("settings.json"), choices.to_string()).unwrap();
        let app = lab.start(&exe(), "--capture region");
        let overlay = lab.wait_window("Overlay");
        std::thread::sleep(Duration::from_millis(300));
        drag(overlay, (100, 100), (900, 600));
        key(overlay, b'R' as u16);
        drag(overlay, (200, 200), (400, 300));
        std::thread::sleep(Duration::from_millis(200));
        press(&lab, overlay, &tools::with_key(t(T::OpenEditor), "Ctrl+E"));
        let editor = lab.wait_window("Editor");
        unsafe { PostMessageW(Some(editor), WM_CLOSE, Default::default(), Default::default()).unwrap() };
        let case = format!("{recent} recent captures, saved: {saves}, in {folder}");
        if asks {
            wait(&case, || words(&lab, editor).contains(t(T::DiscardTitle)).then_some(()));
            press(&lab, editor, t(T::DiscardClose));
        }
        lab.wait_no_window("Editor");
        assert!(instance::ask_to_quit());
        assert_eq!(app.ends(SOON), Some(0), "{case}");
    }
}

/// Whoever installs a portable copy goes on in the installed one, and what is on the screen stays behind.
#[test]
fn installing_this_copy_does_not_take_a_drawing_that_cannot_be_kept() {
    let _only = alone();
    let lab = Lab::new("instala");
    let company = Company::new();
    company.requires(&[
        ("DisableSaveToDisk", "1"),
        ("PostCaptureWorkflow", "Annotate"),
        ("EnableAutoUpdate", "0"),
        ("AppLanguage", "en-US"),
    ]);
    set_language(Language::En);
    let app = lab.start(&exe(), "");
    choose(&lab, lab.wait_window("Window"), t(T::NavOrganization));
    assert!(instance::send("CAPTURE:Region"));
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    drag(overlay, (100, 100), (900, 600));
    press(&lab, overlay, &tools::with_key(t(T::OpenEditor), "Ctrl+E"));
    let editor = lab.wait_window("Editor");
    draw_in_the_editor(editor);
    press(&lab, lab.wait_window("Window"), t(T::Install));
    wait("the question", || words(&lab, editor).contains(t(T::DiscardTitle)).then_some(()));
    assert!(app.is_running());
    let installed = lab.folder.join("Local\\Programs\\Atlas ScreenShot\\AtlasScreenShot.exe");
    assert!(!installed.exists());
    press(&lab, editor, t(T::DiscardClose));
    lab.wait_no_window("Editor");
    press(&lab, lab.wait_window("Window"), t(T::Install));
    assert_eq!(app.ends(SOON), Some(0));
    assert!(installed.exists());
    wait("the installed copy to open", || instance::Primary::is_running().then_some(()));
    assert!(instance::ask_to_quit() && instance::wait_gone(SOON));
}

/// It belongs to whoever is using this computer, and a test that copies would take away what they had there.
#[test]
fn a_test_does_not_touch_the_clipboard() {
    use windows::Win32::System::DataExchange::GetClipboardOwner;
    let _only = alone();
    let lab = Lab::new("copia");
    let copies = r#"{"PostCaptureWorkflow":"QuickCopy","EnableAutoUpdate":false}"#;
    std::fs::write(lab.folder.join("settings.json"), copies).unwrap();
    let app = lab.start(&exe(), "--capture region");
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    drag(overlay, (100, 100), (900, 600));
    let card = lab.wait_window("Card");
    wait("the program to say that it copied", || words(&lab, card).contains(t(T::CaptureCopied)).then_some(()));
    let mut owner = 0;
    if let Ok(h) = unsafe { GetClipboardOwner() } {
        unsafe { GetWindowThreadProcessId(h, Some(&mut owner)) };
    }
    assert_ne!(owner, app.id);
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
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
        // The graphics rest two seconds after the last window closes, and a busy video card gives a part back later.
        if i % 3 == 2 {
            let limit = after.first().map_or(0.0, |first| first + 12.0);
            let end = Instant::now() + Duration::from_secs(if after.is_empty() { 4 } else { 15 });
            after.push(loop {
                std::thread::sleep(Duration::from_millis(200));
                let now = app.memory().0;
                if now < limit || Instant::now() > end {
                    break now;
                }
            });
        }
    }
    println!("after every three captures: {after:.1?} MB private, {:.1} MB in use", app.memory().1);
    assert!(after[2] < after[0] + 12.0, "{after:?}");
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// The main window with the effects of Windows. It opens for a moment behind the windows of whoever is there.
#[test]
#[ignore = "opens a window on the desktop"]
fn looks_right_on_the_desktop() {
    use windows::Win32::Foundation::*;
    let _only = alone();
    atlas_ui::gfx::init_com();
    for (theme, name) in [("Light", "real-claro"), ("Dark", "real-escuro")] {
        let lab = Lab::new(name);
        let s = format!(r#"{{"ThemeMode":"{theme}","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}}"#);
        std::fs::write(lab.folder.join("settings.json"), s).unwrap();
        let app = lab.start_on(&exe(), "", false);
        let id = app.id;
        let front = unsafe { GetForegroundWindow() };
        let hub = wait("the main window", || unsafe {
            let mut h = HWND::default();
            while let Ok(next) = FindWindowExW(None, Some(h), windows::core::w!("AtlasScreenShot.Window"), None) {
                let mut owner = 0;
                GetWindowThreadProcessId(next, Some(&mut owner));
                if owner == id && IsWindowVisible(next).as_bool() {
                    return Some(next);
                }
                h = next;
            }
            None
        });
        std::thread::sleep(Duration::from_millis(900));
        keep(name, &picture(hub));
        unsafe {
            assert_ne!(GetForegroundWindow(), hub, "took the place of the window in use");
            println!("in front before: {front:?}, after: {:?}", GetForegroundWindow());
            // The buttons of the title bar are the ones of Windows for whoever asks: arranging windows depends on it.
            let mut r = RECT::default();
            GetWindowRect(hub, &mut r).unwrap();
            let k = GetDpiForWindow(hub) as f32 / 96.0;
            let hit = |right: f32| {
                let (x, y) = (r.right - (right * k) as i32, r.top + (16.0 * k) as i32);
                let mut out = 0usize;
                let lp = LPARAM((y << 16 | (x & 0xFFFF)) as isize);
                SendMessageTimeoutW(hub, WM_NCHITTEST, WPARAM(0), lp, SMTO_ABORTIFHUNG, 2000, Some(&mut out));
                out as u32
            };
            println!("hit test at the buttons: {:?}", [23.0, 69.0, 115.0, 400.0].map(hit));
        }
        assert!(instance::ask_to_quit());
        assert_eq!(app.ends(SOON), Some(0));
    }
}

/// Looks at the real screen, so it only runs when asked for, and says nothing about what is on it.
#[test]
#[ignore = "reads the screen"]
fn copies_the_screen() {
    use atlas_app::screen::Desktop;
    unsafe {
        std::env::remove_var("ATLAS_TEST_SCREEN");
        use windows::Win32::UI::HiDpi::*;
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    for with_pointer in [false, true] {
        let t = Instant::now();
        let d = Desktop::grab(with_pointer, 16_384).unwrap();
        let ms = t.elapsed().as_millis();
        let px = d.image.px();
        let opaque = px.data.as_chunks::<4>().0.iter().all(|p| p[3] == 255);
        let colors: std::collections::HashSet<_> = px.data.as_chunks::<4>().0.iter().step_by(997).collect();
        println!(
            "{} x {} px, {} monitor(s) at {:?}, {} windows, {ms} ms",
            px.w,
            px.h,
            d.monitors.len(),
            d.monitors.iter().map(|m| m.scale).collect::<Vec<_>>(),
            d.windows.len()
        );
        assert!(opaque && colors.len() > 1 && !d.monitors.is_empty());
        assert!(d.area().contains(d.pointer));
    }
}

/// What `settings.json` has in this key.
fn saved(lab: &Lab, key: &str) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(lab.folder.join("settings.json")).ok()?;
    Some(serde_json::from_str::<serde_json::Value>(&text).ok()?[key].clone())
}

/// Whoever asks the program to close, such as the setup, may do it at the very moment when it opens.
#[test]
fn a_request_to_quit_is_heard_from_the_first_moment() {
    let _only = alone();
    let lab = Lab::new("fechar");
    std::fs::write(lab.folder.join("settings.json"), r#"{"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#).unwrap();
    let name = format!("Global\\AtlasScreenShotSandbox-{}_GracefulQuit", instance::sandbox_name());
    for round in 0..8 {
        let app = lab.start(&exe(), "--background");
        let end = Instant::now() + SOON;
        let request = loop {
            match instance::Signal::open(&name) {
                Some(s) => break s,
                None => assert!(Instant::now() < end, "it did not open"),
            }
        };
        request.set();
        drop(request);
        assert_eq!(app.ends(SOON), Some(0), "round {round}");
    }
}

/// A new capture, still over the screen.
fn capture(lab: &Lab) -> HWND {
    assert!(instance::send("CAPTURE:Region"));
    let overlay = lab.wait_window("Overlay");
    std::thread::sleep(Duration::from_millis(300));
    drag(overlay, (100, 100), (900, 600));
    overlay
}

/// Another one, in the editor.
fn edit(lab: &Lab) -> HWND {
    let before = lab.windows();
    press(lab, capture(lab), &tools::with_key(t(T::OpenEditor), "Ctrl+E"));
    let new = |w: &(String, HWND)| w.0 == "AtlasScreenShot.Editor" && !before.contains(w);
    wait("the editor", || lab.windows().into_iter().find(new)).1
}

fn choose_a_folder(lab: &Lab) {
    assert!(instance::send("ACTIVATE"));
    let hub = lab.wait_window("Window");
    choose(lab, hub, t(T::NavPreferences));
    choose(lab, hub, t(T::TabFiles));
    press(lab, hub, t(T::Choose));
}

/// The window of Windows that this opens, when it already hears what is asked.
fn dialog(lab: &Lab, open: impl FnOnce()) -> HWND {
    let before = lab.dialogs();
    open();
    let new = wait("a window of Windows", || lab.dialogs().into_iter().find(|d| !before.contains(d)));
    std::thread::sleep(Duration::from_millis(1000));
    new
}

/// The window of Windows that chooses a folder takes for itself the message that ends a program, and tells nobody.
#[test]
fn a_window_that_chooses_does_not_hold_a_program_that_ends() {
    let _only = alone();
    // Alone, under the one that saves a capture, and over it.
    for order in ["folder", "folder save", "save folder"] {
        let lab = Lab::new("escolha");
        set_language(Language::En);
        let choices = r#"{"Language":"en-US","PostCaptureWorkflow":"Annotate","EnableAutoUpdate":false}"#;
        std::fs::write(lab.folder.join("settings.json"), choices).unwrap();
        let app = lab.start(&exe(), "--background");
        wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
        for what in order.split(' ') {
            dialog(&lab, || match what {
                "folder" => choose_a_folder(&lab),
                _ => press(&lab, capture(&lab), &tools::with_key(t(T::SaveFile), "Ctrl+S")),
            });
        }
        assert!(instance::ask_to_quit());
        assert_eq!(app.ends(SOON), Some(0), "{order}");
    }
}

/// A window that chooses waits for the ones that opened after it, and whoever chose already sees the editor free.
#[test]
fn what_was_chosen_is_saved_while_another_window_still_chooses() {
    let _only = alone();
    for (from, forbidden) in [("capture", false), ("editor", false), ("editor", true)] {
        let lab = Lab::new("escolhido");
        set_language(Language::En);
        let company = Company::new();
        let out = lab.folder.join("capturas");
        let choices = serde_json::json!({
            "Language": "en-US", "PostCaptureWorkflow": "Annotate", "EnableAutoUpdate": false, "SaveFolder": out,
        });
        std::fs::write(lab.folder.join("settings.json"), choices.to_string()).unwrap();
        let app = lab.start(&exe(), "--background");
        wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
        let (window, save) = if from == "capture" {
            (capture(&lab), tools::with_key(t(T::SaveFile), "Ctrl+S"))
        } else {
            let e = edit(&lab);
            draw_in_the_editor(e);
            (e, t(T::SaveFile).into())
        };
        let mine = dialog(&lab, || press(&lab, window, &save));
        let later = dialog(&lab, || choose_a_folder(&lab));
        if forbidden {
            company.requires(&[("DisableSaveToDisk", "1")]);
            wait("the policy", || (!words(&lab, window).contains(t(T::SaveFile))).then_some(()));
        }
        let post = |w, m, wp| unsafe { PostMessageW(Some(w), m, WPARAM(wp), LPARAM(0)).unwrap() };
        post(mine, WM_COMMAND, 1);
        wait("the choice to be over", || (lab.dialogs() == [later]).then_some(()));
        let files = || std::fs::read_dir(&out).map_or(0, |d| d.flatten().count());
        if forbidden {
            post(window, WM_CLOSE, 0);
            wait("the question", || words(&lab, window).contains(t(T::DiscardTitle)).then_some(()));
            assert_eq!(files(), 0);
        } else {
            wait(&format!("the file, from the {from}"), || (files() == 1).then_some(()));
            if from == "editor" {
                post(window, WM_CLOSE, 0);
            }
            wait("it to go", || (!unsafe { IsWindowVisible(window) }.as_bool()).then_some(()));
            assert_eq!(lab.dialogs(), [later], "nobody answered that one");
        }
        assert!(instance::ask_to_quit());
        assert_eq!(app.ends(SOON), Some(0), "{from}");
    }
}

/// The editor says why. Once somebody closed it nobody sees that, even while it waits for another window.
#[test]
fn a_save_that_fails_is_told_where_somebody_sees_it() {
    let _only = alone();
    for another_waits in [false, true] {
        let lab = Lab::new("naoSalvou");
        set_language(Language::En);
        let out = lab.folder.join("capturas");
        std::fs::create_dir_all(&out).unwrap();
        let choices = serde_json::json!({
            "Language": "en-US", "PostCaptureWorkflow": "Annotate", "EnableAutoUpdate": false, "SaveFolder": out,
            "FileNamePattern": "Capture", "AutoCopyToClipboard": false,
        });
        std::fs::write(lab.folder.join("settings.json"), choices.to_string()).unwrap();
        let app = lab.start(&exe(), "--background");
        wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
        let editor = edit(&lab);
        draw_in_the_editor(editor);
        let mine = dialog(&lab, || press(&lab, editor, t(T::SaveFile)));
        if another_waits {
            dialog(&lab, || choose_a_folder(&lab));
        }
        // The program writes there first, and gives it the name that was chosen at the end.
        let gate = Gate::new(&out.join(format!("Capture.{}.tmp", app.id)));
        let post = |w, m, wp| unsafe { PostMessageW(Some(w), m, WPARAM(wp), LPARAM(0)).unwrap() };
        post(mine, WM_COMMAND, 1);
        gate.wait();
        post(editor, WM_CLOSE, 0);
        wait("the editor to go", || (!unsafe { IsWindowVisible(editor) }.as_bool()).then_some(()));
        let place = out.join("Capture.png");
        std::fs::write(&place, "of somebody else").unwrap();
        let _held = hold(&place, 0);
        drop(gate);
        let card = wait(&format!("the card, another waits: {another_waits}"), || lab.window("Card"));
        let why = t(T::SaveFailed).split('{').next().unwrap();
        wait("the reason", || words(&lab, card).contains(why).then_some(()));
        assert!(instance::ask_to_quit());
        assert_eq!(app.ends(SOON), Some(0), "another waits: {another_waits}");
    }
}

/// Such a window is hidden as soon as somebody closes it, and for everybody it is no longer there.
#[test]
fn a_window_that_was_closed_is_gone_even_when_it_still_waits() {
    let _only = alone();
    let lab = Lab::new("fechada");
    set_language(Language::En);
    let choices = r#"{"Language":"en-US","PostCaptureWorkflow":"Annotate","EnableAutoUpdate":false}"#;
    std::fs::write(lab.folder.join("settings.json"), choices).unwrap();
    let app = lab.start(&exe(), "--background");
    wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
    let folder = dialog(&lab, || choose_a_folder(&lab));
    let hub = lab.wait_window("Window");
    let first = edit(&lab);
    draw_in_the_editor(first);
    let its = dialog(&lab, || press(&lab, first, t(T::SaveFile)));
    let second = edit(&lab);
    let last = dialog(&lab, || press(&lab, second, t(T::SaveFile)));

    let close = |w| unsafe { PostMessageW(Some(w), WM_CLOSE, Default::default(), Default::default()).unwrap() };
    let visible = |w| unsafe { IsWindowVisible(w) }.as_bool();
    close(its);
    wait("the first one to be free", || (!lab.dialogs().contains(&its)).then_some(()));
    close(first);
    wait("the question", || words(&lab, first).contains(t(T::DiscardTitle)).then_some(()));
    press(&lab, first, t(T::DiscardClose));
    close(folder);
    wait("the last one", || (lab.dialogs() == [last]).then_some(()));
    close(hub);
    wait("both to be hidden", || (!visible(first) && !visible(hub)).then_some(()));

    assert!(instance::send("ACTIVATE"));
    lab.wait_window("Window");
    std::thread::sleep(Duration::from_millis(500));
    assert!(lab.window("Window").is_some(), "it only showed itself for a moment");
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
    // The two captures. The drawing was thrown away.
    let kept = std::fs::read_to_string(lab.folder.join("Local/Session/index.json")).unwrap_or_default();
    assert_eq!(kept.matches("\"file\":").count(), 2, "{kept}");
}

/// It may have a drawing that was thrown away. Nobody asks about it again, and it does not keep the program open.
#[test]
fn a_window_that_was_closed_holds_nobody_who_leaves() {
    let _only = alone();
    // The person, and the version that comes next where no recent captures are kept.
    for by_the_menu in [true, false] {
        let lab = Lab::new("retida");
        set_language(Language::En);
        let company = Company::new();
        company.requires(&[("MaxHistoryItems", "0")]);
        let choices = r#"{"Language":"en-US","PostCaptureWorkflow":"Annotate","EnableAutoUpdate":false}"#;
        std::fs::write(lab.folder.join("settings.json"), choices).unwrap();
        let app = lab.start(&exe(), "--background");
        wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
        let editor = edit(&lab);
        draw_in_the_editor(editor);
        let its = dialog(&lab, || press(&lab, editor, t(T::SaveFile)));
        let last = dialog(&lab, || choose_a_folder(&lab));
        let close = |w| unsafe { PostMessageW(Some(w), WM_CLOSE, Default::default(), Default::default()).unwrap() };
        close(its);
        wait("the editor to be free", || (lab.dialogs() == [last]).then_some(()));
        close(editor);
        wait("the question", || words(&lab, editor).contains(t(T::DiscardTitle)).then_some(()));
        press(&lab, editor, t(T::DiscardClose));
        wait("it to be hidden", || (!unsafe { IsWindowVisible(editor) }.as_bool()).then_some(()));
        if by_the_menu {
            unsafe { PostMessageW(Some(lab.host()), WM_TRAY, WPARAM(0), LPARAM(WM_CONTEXTMENU as isize)).unwrap() };
            press(&lab, lab.wait_window("Menu"), t(T::TrayExit));
        } else {
            assert!(instance::send("QUIT:REPLACED"));
        }
        assert_eq!(app.ends(SOON), Some(0), "by the menu: {by_the_menu}");
    }
}

/// Just after the sign-in, the copy that starts with Windows can take seconds to be ready.
#[test]
fn the_shortcut_waits_for_a_copy_that_is_opening() {
    let _only = alone();
    let lab = Lab::new("abrindo");
    let mut slow = instance::Primary::acquire(Duration::ZERO).unwrap();
    let shortcut = lab.start(&exe(), "");
    std::thread::sleep(Duration::from_millis(1500));
    let (mail, notes) = instance::Mailbox::new(Default::default());
    slow.listen(mail);
    assert_eq!(shortcut.ends(SOON), Some(0));
    assert!(matches!(notes.recv_timeout(SOON), Ok(instance::Note::Activate)));
    slow.release();
}

/// Somebody closes the program and opens it again at once.
#[test]
fn the_shortcut_takes_the_place_of_a_copy_that_is_closing() {
    let _only = alone();
    let lab = Lab::new("fechando");
    std::fs::write(lab.folder.join("settings.json"), r#"{"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#).unwrap();
    let mut slow = instance::Primary::acquire(Duration::ZERO).unwrap();
    let shortcut = lab.start(&exe(), "");
    std::thread::sleep(Duration::from_millis(400));
    slow.release();
    lab.wait_window("Window");
    assert!(instance::ask_to_quit());
    assert_eq!(shortcut.ends(SOON), Some(0));
}

/// The version that opens after an update waits for the previous one to close, and the previous one may still write.
#[test]
fn what_the_previous_copy_saves_at_the_end_is_not_lost() {
    let _only = alone();
    let lab = Lab::new("passagem");
    let choice = r#"{"Language":"pt-BR","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(lab.folder.join("settings.json"), choice).unwrap();
    let old = lab.start(&exe(), "--background");
    wait("the previous copy to open", || instance::send("LANGUAGE:pt-BR").then_some(()));
    let new = lab.start(&exe(), "--background --after-update");
    std::thread::sleep(Duration::from_millis(400));
    assert!(instance::send("LANGUAGE:es-ES"));
    std::thread::sleep(Duration::from_millis(50));
    assert!(instance::ask_to_quit());
    assert_eq!(old.ends(SOON), Some(0));
    assert_eq!(saved(&lab, "Language"), Some("es-ES".into()));

    // It saves everything that it knows, not only what changed.
    wait("the new copy to open", || instance::send("STARTWITHWINDOWS:0").then_some(()));
    wait("the new copy to save", || (saved(&lab, "StartWithWindows")? == false).then_some(()));
    assert_eq!(saved(&lab, "Language"), Some("es-ES".into()));
    assert!(instance::ask_to_quit());
    assert_eq!(new.ends(SOON), Some(0));
}

/// The setup opens the program and, at the same moment, says what the person chose in its pages.
#[test]
fn a_choice_made_while_a_copy_opens_is_not_lost() {
    let _only = alone();
    let lab = Lab::new("escolha");
    let choice = r#"{"Language":"Auto","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(lab.folder.join("settings.json"), choice).unwrap();
    for (i, language) in ["es-ES", "en-US", "pt-BR", "es-ES", "en-US", "pt-BR"].into_iter().enumerate() {
        let app = lab.start(&exe(), "--background");
        std::thread::sleep(Duration::from_millis(i as u64 * 7));
        assert_eq!(lab.start(&exe(), &format!("--language {language}")).ends(SOON), Some(0));
        let on = i % 2 == 1;
        wait("the copy to open", || instance::send(&format!("STARTWITHWINDOWS:{}", on as u8)).then_some(()));
        wait("the copy to save", || (saved(&lab, "StartWithWindows")? == on).then_some(()));
        assert_eq!(saved(&lab, "Language"), Some(language.into()), "round {i}");
        assert!(instance::ask_to_quit());
        assert_eq!(app.ends(SOON), Some(0));
    }
}

/// The setup calls it with what was chosen there. Whether the program is open or not, only that changes.
#[test]
fn the_command_line_changes_what_the_setup_asks() {
    let _only = alone();
    let lab = Lab::new("idioma");
    let settings = lab.folder.join("settings.json");
    let choice = r#"{"Language":"pt-BR","JpegQuality":71,"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(&settings, choice).unwrap();
    let saved = |key: &str| saved(&lab, key);
    let change = |l: &str| lab.start(&exe(), &format!("--language {l}")).ends(SOON);
    let chosen = |name: &str| {
        let state = std::fs::read(lab.folder.join("state.json")).unwrap_or_default();
        serde_json::from_slice::<atlas_core::state::State>(&state).is_ok_and(|s| s.chosen.has(name))
    };

    assert_eq!(change("es-ES"), Some(0));
    assert_eq!((saved("Language"), saved("JpegQuality")), (Some("es-ES".into()), Some(71.into())));
    assert!(chosen("Language"), "what a company suggests gives way to it");
    assert!(!instance::Primary::is_running(), "it only changes the language");
    assert_eq!(change("xx"), Some(1));
    assert_eq!(saved("Language"), Some("es-ES".into()));

    let app = lab.start(&exe(), "");
    let hub = lab.wait_window("Window");
    std::thread::sleep(Duration::from_millis(400));
    let before = picture(hub);
    assert_eq!(change("en-US"), Some(0));
    wait("the language to be saved", || (saved("Language")? == "en-US").then_some(()));
    wait("the window to change", || (picture(hub).data != before.data).then_some(()));
    std::thread::sleep(Duration::from_millis(400));
    keep("real-idioma", &picture(hub));
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));

    // In the sandbox, the list of what Windows starts is a key of the tests.
    let list = format!("Software\\AtlasScreenShotTests\\{}\\Run", instance::sandbox_name());
    let entry = || reg::get_text(reg::Root::User, &list, "AtlasScreenShot").unwrap_or_default();
    let start = |on: &str| lab.start(&exe(), &format!("--start-with-windows {on}")).ends(SOON);
    assert_eq!(start("off"), Some(0));
    assert_eq!((saved("StartWithWindows"), saved("Language")), (Some(false.into()), Some("en-US".into())));
    assert!(chosen("StartWithWindows"));
    assert_eq!(entry(), "");
    for _ in 0..2 {
        // Nobody opens the program before the next sign-in, and it has to be there.
        assert_eq!(start("on"), Some(0));
        assert!(entry().ends_with("AtlasScreenShot.exe\" --background --at-logon"), "{:?}", entry());
        reg::delete_value(reg::Root::User, &list, "AtlasScreenShot");
    }

    // Nobody has used it yet, and what the setup says is already the default: this person still gets the first run.
    std::fs::remove_file(&settings).unwrap();
    let _ = std::fs::remove_file(lab.folder.join("state.json"));
    assert_eq!(change("Auto"), Some(0));
    assert!(!settings.exists(), "there is nothing to save");
    // Another choice becomes the one of this person, and it is not taken for settings left by the version 1.
    assert_eq!(change("es-ES"), Some(0));
    assert_eq!(saved("Language"), Some("es-ES".into()));
    let state = std::fs::read_to_string(lab.folder.join("state.json")).unwrap();
    assert!(state.contains(atlas_app::model::VERSION), "{state}");
}

/// Group Policy and Intune write while the program is open, and nobody opens it again because of that.
#[test]
fn policies_take_effect_in_the_open_program() {
    let _only = alone();
    let lab = Lab::new("politicas");
    let company = Company::new();
    company.suggests(&[("AppLanguage", "es-ES")]);
    std::fs::write(lab.folder.join("settings.json"), r#"{"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#).unwrap();
    let app = lab.start(&exe(), "");
    let hub = lab.wait_window("Window");
    let shows = |word: &str| wait(word, || words(&lab, hub).lines().any(|w| w == word).then_some(()));
    let choose = |l: &str| lab.start(&exe(), &format!("--language {l}")).ends(SOON);
    let (spanish, english, portuguese) = ("Preferencias", "Preferences", "Preferências");

    shows(spanish);
    assert_eq!(choose("en-US"), Some(0));
    shows(english);
    // It gave way to the person once, and another suggestion does too.
    company.suggests(&[("AppLanguage", "pt-BR"), ("JpegQuality", "71")]);
    std::thread::sleep(Duration::from_millis(1500));
    shows(english);

    company.requires(&[("AppLanguage", "pt-BR")]);
    shows(portuguese);
    assert_eq!(choose("es-ES"), Some(1), "nobody changes what the company requires");
    std::thread::sleep(Duration::from_millis(1000));
    shows(portuguese);
    assert_eq!(saved(&lab, "Language"), Some("en-US".into()), "the choice of the person waits in the file");

    company.requires(&[]);
    shows(english);
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// What an administrator reads in each computer to know if the policies arrived and what they do.
#[test]
fn the_inventory_tells_what_the_policies_do() {
    let _only = alone();
    let _lab = Lab::new("inventario");
    let company = Company::new();
    company.requires(&[("ForcePrintScreenKey", "1"), ("DefaultCaptureMode", "Window"), ("AppLanguag", "es-ES")]);
    company.suggests(&[("AppLanguage", "es-ES"), ("JpegQuality", "")]);
    let keyboard = format!("Software\\AtlasScreenShotTests\\{}\\Keyboard", instance::sandbox_name());
    let status = || -> serde_json::Value {
        let out = std::process::Command::new(exe()).arg("--status").output().unwrap();
        serde_json::from_slice(&out.stdout).unwrap()
    };
    let s = status();
    for (name, value) in [
        ("defaultCaptureMode", serde_json::json!("Window")),
        ("language", "es-ES".into()),
        ("replacePrintScreen", true.into()),
        ("activePolicyCount", 3.into()),
        ("recommendedPolicyCount", 1.into()),
        ("unknownPolicies", serde_json::json!(["AppLanguag"])),
        ("windowsOpensSnippingWithPrintScreen", serde_json::Value::Null),
    ] {
        assert_eq!(s[name], value, "{name} in {s}");
    }
    for (now, opens) in [(1, true), (0, false)] {
        reg::set_u32(reg::Root::User, &keyboard, "PrintScreenKeyForSnippingEnabled", now).unwrap();
        assert_eq!(status()["windowsOpensSnippingWithPrintScreen"], opens);
    }
}

/// With the initial values of the company, somebody new begins with them, and an update changes nothing for the others.
#[test]
fn the_inventory_tells_who_is_new() {
    let _only = alone();
    let lab = Lab::new("novato");
    let company = Company::new();
    company.requires(&[("PolicyEnforcementMode", "1"), ("JpegQuality", "71"), ("AppThemeMode", "Dark")]);
    let status = || -> serde_json::Value {
        let out = std::process::Command::new(exe()).arg("--status").output().unwrap();
        serde_json::from_slice(&out.stdout).unwrap()
    };
    let seen = |s: serde_json::Value| (s["jpegQuality"].as_i64().unwrap(), s["themeMode"].as_str().unwrap().to_owned());
    assert_eq!(seen(status()), (71, "Dark".into()), "nobody has opened it yet");
    // Until 2.0.1 nobody wrote down what was a choice, and the theme of this person is the one that everybody begins with.
    std::fs::write(lab.folder.join("settings.json"), r#"{"JpegQuality":85,"ThemeMode":"System"}"#).unwrap();
    assert_eq!(seen(status()), (85, "System".into()));
    // From here on it is known that the person decided about the theme only.
    let known = r#"{"version":"2.0.2","chosen":{"names":["ThemeMode"],"complete":true}}"#;
    std::fs::write(lab.folder.join("state.json"), known).unwrap();
    assert_eq!(seen(status()), (71, "System".into()));
}

/// Until 2.0.1 the first run wrote it in the file. It is taken out as soon as the program or the setup writes there, while
/// the policy is still there to say what it was.
#[test]
fn what_was_required_in_the_first_run_does_not_stay_with_the_person() {
    let _only = alone();
    let mine = r#""BlurStrength":21,"EnableAutoUpdate":false,"AutoUpdateMode":"Off""#;
    let as_it_came = serde_json::to_value(atlas_core::settings::Settings::default()).unwrap();
    // 2.0.0 wrote no number until somebody opened the main window, and 2.0.1 took that for a version 1.
    for (line, number) in [
        ("--background", "2.0.1"),
        ("--language en-US", "2.0.1"),
        ("--background --at-logon", ""),
        ("--language en-US", ""),
        ("--background", "1"),
    ] {
        let lab = Lab::new("exigido");
        let company = Company::new();
        company.requires(&[("AppThemeMode", "Dark"), ("JpegQuality", "71")]);
        let file = format!(r#"{{"ThemeMode":"Dark","JpegQuality":71,{mine}}}"#);
        std::fs::write(lab.folder.join("settings.json"), file).unwrap();
        std::fs::write(lab.folder.join("state.json"), format!(r#"{{"version":"{number}","sequence":41}}"#)).unwrap();
        let app = lab.start(&exe(), line);
        let what = format!("the program to take it out with {line}, from {number:?}");
        wait(&what, || (saved(&lab, "ThemeMode")? == "System").then_some(()));
        let read = || std::fs::read_to_string(lab.folder.join("state.json")).unwrap();
        wait("the record", || read().contains(r#""complete": true"#).then_some(()));
        // The computer is turned off before anybody opens the window.
        drop(app);
        company.requires(&[]);
        let out = std::process::Command::new(exe()).arg("--status").output().unwrap();
        let now: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        for (seen, name) in [("themeMode", "ThemeMode"), ("jpegQuality", "JpegQuality")] {
            assert_eq!(now[seen], as_it_came[name], "{line}");
            assert!(!read().contains(name), "{line}: {}", read());
        }
        assert_eq!(saved(&lab, "BlurStrength"), Some(21.into()));
        assert!(read().contains(r#""BlurStrength""#) && read().contains("41"), "{line}: {}", read());
    }
}

/// 1.x kept apart what the company required, so everything in its file was chosen, also what the company requires today.
/// The first start here may find the file with another program, which lets nobody read it or nobody write there.
#[test]
fn whoever_comes_from_1x_keeps_every_choice_also_when_the_file_is_held() {
    let _only = alone();
    let choices =
        r#"{"ThemeMode":"Dark","JpegQuality":71,"BlurStrength":21,"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    for others in [0, 1] {
        let lab = Lab::new("de-1x");
        let company = Company::new();
        company.requires(&[("AppThemeMode", "Dark"), ("JpegQuality", "71")]);
        let file = lab.folder.join("settings.json");
        std::fs::write(&file, choices).unwrap();
        let read = || std::fs::read_to_string(lab.folder.join("state.json")).unwrap_or_default();
        let held = hold(&file, others);
        let mut app = lab.start(&exe(), "");
        lab.wait_window("Window");
        if others == 1 {
            wait("the program to write down the choices", || read().contains(r#""BlurStrength""#).then_some(()));
            // The computer is turned off before whoever has the file lets it go.
            drop(app);
            drop(held);
            app = lab.start(&exe(), "--background");
        } else {
            drop(held);
        }
        wait("the record", || read().contains(r#""complete": true"#).then_some(()));
        drop(app);
        company.requires(&[]);
        assert_eq!(saved(&lab, "ThemeMode"), Some("Dark".into()), "{others}: {}", read());
        assert_eq!(saved(&lab, "JpegQuality"), Some(71.into()), "{others}");
        assert!(read().contains(r#""ThemeMode""#) && read().contains(r#""JpegQuality""#), "{others}: {}", read());
    }
}

/// The record says that nothing of it is left in the file. While nobody can write there, that is not true yet.
#[test]
fn what_was_required_is_not_forgotten_before_it_is_taken_out() {
    let _only = alone();
    let lab = Lab::new("registro");
    let company = Company::new();
    company.requires(&[("AppThemeMode", "Dark"), ("JpegQuality", "71")]);
    let (file, record) = (lab.folder.join("settings.json"), lab.folder.join("state.json"));
    let choices =
        r#"{"ThemeMode":"Dark","JpegQuality":71,"BlurStrength":21,"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(&file, choices).unwrap();
    std::fs::write(&record, r#"{"version":"2.0.1","welcomed":true,"sequence":41}"#).unwrap();
    let read = || std::fs::read_to_string(&record).unwrap();
    let held = hold(&file, 1);
    let app = lab.start(&exe(), "--background");
    wait("the program to write down the choices", || read().contains(r#""BlurStrength""#).then_some(()));
    assert!(!read().contains(r#""complete": true"#), "{}", read());
    // The computer is turned off before whoever has the file lets it go.
    drop(app);
    drop(held);
    assert_eq!(saved(&lab, "ThemeMode"), Some("Dark".into()));
    let _app = lab.start(&exe(), "--background");
    wait("the program to take it out", || (saved(&lab, "ThemeMode")? == "System").then_some(()));
    wait("the record", || read().contains(r#""complete": true"#).then_some(()));
    assert_eq!(saved(&lab, "BlurStrength"), Some(21.into()));
    assert!(read().contains(r#""BlurStrength""#) && !read().contains(r#""ThemeMode""#), "{}", read());
}

/// The PowerShell of Windows writes in UTF-16 or in the encoding of the computer, and so do old editors.
#[test]
fn settings_written_by_other_programs_are_understood() {
    let _only = alone();
    let lab = Lab::new("escrita");
    let text = r#"{"JpegQuality":71,"SaveFolder":"C:\\João"}"#;
    let utf16 = "\u{feff}".encode_utf16().chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect();
    let latin: Vec<u8> = text.chars().map(|c| c as u32 as u8).collect();
    for (name, bytes) in [("UTF-16", utf16), ("the encoding of the computer", latin)] {
        std::fs::write(lab.folder.join("settings.json"), bytes).unwrap();
        assert_eq!(lab.start(&exe(), "--language es-ES").ends(SOON), Some(0));
        assert_eq!(saved(&lab, "Language"), Some("es-ES".into()));
        assert_eq!(saved(&lab, "JpegQuality"), Some(71.into()), "{name}");
    }
}

/// A backup can hold the file, for a moment or for a long time, and in a company it can be in a network that comes after
/// the person. What was chosen is still there.
#[test]
fn settings_that_cannot_be_read_now_are_not_lost() {
    let _only = alone();
    let lab = Lab::new("presa");
    let file = lab.folder.join("settings.json");
    std::fs::write(&file, r#"{"JpegQuality":71,"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#).unwrap();
    let choices = || Some((saved(&lab, "JpegQuality")?, saved(&lab, "Language")?));
    let written = || std::fs::metadata(&file).unwrap().modified().unwrap();

    let held = hold(&file, 0);
    let change = lab.start(&exe(), "--language es-ES");
    std::thread::sleep(Duration::from_millis(400));
    drop(held);
    assert_eq!(change.ends(SOON), Some(0), "a moment is not a problem");
    assert_eq!(choices(), Some((71.into(), "es-ES".into())));

    let (held, before) = (hold(&file, 0), written());
    assert_eq!(lab.start(&exe(), "--language en-US").ends(SOON), Some(1));
    let app = lab.start(&exe(), "--background");
    // It listens after it has looked for them. What it does not understand changes nothing.
    wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
    std::thread::sleep(Duration::from_millis(500));
    drop(held);
    wait("the program to read them", || (written() != before).then_some(()));
    assert_eq!(choices(), Some((71.into(), "es-ES".into())));
    assert!(instance::send("LANGUAGE:en-US"));
    wait("the change to be saved", || (choices()? == (71.into(), "en-US".into())).then_some(()));
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// They go on top of what the file has, also when the program closes before it looks for it again. What it counts is in
/// another file, and does not begin again either.
#[test]
fn choices_made_before_the_settings_are_known_are_not_lost() {
    let _only = alone();
    let lab = Lab::new("antes");
    let (file, state) = (lab.folder.join("settings.json"), lab.folder.join("state.json"));
    let choice = r#"{"JpegQuality":71,"Language":"es-ES","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(&file, choice).unwrap();
    std::fs::write(&state, r#"{"version":"2.0.0","sequence":41}"#).unwrap();
    let choices = || Some((saved(&lab, "JpegQuality")?, saved(&lab, "Language")?));
    for (language, in_time) in [("en-US", true), ("pt-BR", false)] {
        let held = [hold(&file, 0), hold(&state, 0)];
        let app = lab.start(&exe(), "--background");
        wait("the program to hear", || instance::send(&format!("LANGUAGE:{language}")).then_some(()));
        std::thread::sleep(Duration::from_millis(500));
        drop(held);
        if in_time {
            wait("the choice to be saved", || (choices()? == (71.into(), language.into())).then_some(()));
        }
        assert!(instance::ask_to_quit());
        assert_eq!(app.ends(SOON), Some(0));
        assert_eq!(choices(), Some((71.into(), language.into())));
        let state = std::fs::read_to_string(&state).unwrap();
        assert!(state.contains("41") && state.contains("2.0.0"), "{state}");
    }
}

/// Without it, this would look like somebody who comes from the version 1. The settings do not wait for it.
#[test]
fn what_it_remembers_may_be_out_of_reach_too() {
    let _only = alone();
    let lab = Lab::new("lembranca");
    let state = lab.folder.join("state.json");
    let choice = r#"{"Language":"pt-BR","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(lab.folder.join("settings.json"), choice).unwrap();
    std::fs::write(&state, r#"{"version":"2.0.1","welcomed":true,"sequence":41}"#).unwrap();
    let held = hold(&state, 0);
    let app = lab.start(&exe(), "");
    let hub = lab.wait_window("Window");
    std::thread::sleep(Duration::from_millis(500));
    let seen = words(&lab, hub);
    assert!(!seen.contains("Este é o Atlas 2"), "{seen}");
    assert!(instance::send("LANGUAGE:es-ES"));
    wait("the choice to be saved", || (saved(&lab, "Language")? == "es-ES").then_some(()));
    drop(held);
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
    let state = std::fs::read_to_string(&state).unwrap();
    assert!(state.contains("41"), "{state}");
}

/// What the person chose is in that file, and nobody knows it from the settings when it is equal to how the program came.
#[test]
fn a_choice_that_is_known_later_is_seen_at_once() {
    let _only = alone();
    let lab = Lab::new("depois");
    let state = lab.folder.join("state.json");
    let choice = r#"{"ThemeMode":"System","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(lab.folder.join("settings.json"), choice).unwrap();
    let known = r#"{"version":"2.0.2","welcomed":true,"chosen":{"names":["Language"],"complete":true}}"#;
    std::fs::write(&state, known).unwrap();
    // One that is not the language of this computer.
    set_language(Language::Auto);
    let mine = t(T::NavUpdates);
    let other = [Language::Es, Language::Pt].into_iter().find(|l| {
        set_language(*l);
        t(T::NavUpdates) != mine
    });
    let company = Company::new();
    company.suggests(&[("AppLanguage", other.unwrap().as_str())]);
    let held = hold(&state, 0);
    let app = lab.start(&exe(), "");
    let hub = lab.wait_window("Window");
    wait("the language of the company", || (!words(&lab, hub).contains(mine)).then_some(()));
    drop(held);
    wait("the language of the person", || words(&lab, hub).contains(mine).then_some(()));
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// Whoever leaves the key to Windows keeps it, and what it did before is remembered for whoever gives it to Atlas.
#[test]
fn print_screen_waits_for_the_settings() {
    const OWNER: &str = "PrintScreenKeyForSnippingEnabled";
    let _only = alone();
    let lab = Lab::new("tecla");
    let file = lab.folder.join("settings.json");
    let keyboard = format!("Software\\AtlasScreenShotTests\\{}\\Keyboard", instance::sandbox_name());
    let owner = || reg::get(reg::Root::User, &keyboard, OWNER).and_then(|v| v.as_int());
    let written = || std::fs::metadata(&file).unwrap().modified().unwrap();
    for (replace, then) in [("false", 1), ("true", 0)] {
        reg::set_u32(reg::Root::User, &keyboard, OWNER, 1).unwrap();
        let choice = format!(r#"{{"ReplacePrintScreen":{replace},"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}}"#);
        std::fs::write(&file, choice).unwrap();
        let (held, before) = (hold(&file, 0), written());
        let app = lab.start(&exe(), "--background");
        wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(owner(), Some(1), "nobody knows yet what the person wants");
        drop(held);
        wait("the program to read them", || (written() != before).then_some(()));
        assert_eq!(owner(), Some(then), "replace: {replace}");
        let previous = saved(&lab, "PreviousWindowsSnippingSetting").unwrap();
        assert_eq!(previous.as_i64(), (then == 0).then_some(1));
        assert!(instance::ask_to_quit());
        assert_eq!(app.ends(SOON), Some(0));
        assert_eq!(owner(), Some(then), "whoever asks is a setup, and Atlas comes back");
    }
}

/// Print Screen opened the tool of Windows, and Atlas has it now. This is in the settings.
const OWNED: &str = r#"{"PreviousWindowsSnippingSetting":1,"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;

/// What Windows does with Print Screen, in the place of the tests: 1 = opens its own tool.
struct PrintScreen(String);

impl PrintScreen {
    const NAME: &str = "PrintScreenKeyForSnippingEnabled";

    /// Opens the program with these settings. Another program may have the file, and let the others do this much with it.
    fn taken_by(lab: &Lab, settings: &str, now: u32, others: Option<u32>) -> (Self, Running, Option<std::fs::File>) {
        let key = format!("Software\\AtlasScreenShotTests\\{}\\Keyboard", instance::sandbox_name());
        reg::set_u32(reg::Root::User, &key, Self::NAME, now).unwrap();
        let file = lab.folder.join("settings.json");
        std::fs::write(&file, settings).unwrap();
        let held = others.map(|n| hold(&file, n));
        let app = lab.start(&exe(), "--background");
        wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
        std::thread::sleep(Duration::from_millis(500));
        let k = PrintScreen(key);
        assert_eq!(k.now(), Some(0), "Atlas has it");
        (k, app, held)
    }

    fn now(&self) -> Option<i64> {
        reg::get(reg::Root::User, &self.0, Self::NAME).and_then(|v| v.as_int())
    }
}

/// What the key did before Atlas is in the settings, and somebody may leave while they are out of reach.
#[test]
fn print_screen_goes_back_to_windows_when_the_person_leaves() {
    let _only = alone();
    let lab = Lab::new("sair");
    let menu = || {
        unsafe { PostMessageW(Some(lab.host()), WM_TRAY, WPARAM(0), LPARAM(WM_CONTEXTMENU as isize)).unwrap() };
        lab.wait_window("Menu")
    };
    for others in [None, Some(0)] {
        let (key, app, held) = PrintScreen::taken_by(&lab, OWNED, 0, others);
        let menu = menu();
        // The click may only return when the program has stopped waiting for the file.
        let free = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(700));
            drop(held);
        });
        press(&lab, menu, t(T::TrayExit));
        assert_eq!(app.ends(SOON), Some(0));
        free.join().unwrap();
        assert_eq!(key.now(), Some(1), "held: {others:?}");
        assert_eq!(saved(&lab, "PreviousWindowsSnippingSetting"), Some(serde_json::Value::Null));
    }

    // Nobody can wait for ever: the key is as in a new Windows, and the file knows the rest for the next time.
    let (key, app, held) = PrintScreen::taken_by(&lab, OWNED, 0, Some(0));
    press(&lab, menu(), t(T::TrayExit));
    assert_eq!(app.ends(SOON), Some(0));
    assert_eq!(key.now(), None);
    drop(held);
    assert_eq!(saved(&lab, "PreviousWindowsSnippingSetting"), Some(1.into()));
}

/// Windows has an option that takes the key away from Atlas. Where a company requires the key, it does not stay on.
#[test]
fn print_screen_stays_with_atlas_where_a_policy_requires_it() {
    let _only = alone();
    let lab = Lab::new("exigida");
    let company = Company::new();
    let new = r#"{"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    let (key, app, _) = PrintScreen::taken_by(&lab, new, 1, None);
    let turn_on = || reg::set_u32(reg::Root::User, &key.0, PrintScreen::NAME, 1).unwrap();
    let back = |why: &str| wait(why, || (key.now() == Some(0)).then_some(()));
    turn_on();
    std::thread::sleep(Duration::from_millis(2500));
    assert_eq!(key.now(), Some(1), "it is the computer of the person");

    // Nothing changes in the settings: this person had already given the key to Atlas.
    company.requires(&[("ReplacePrintScreen", "1")]);
    back("the policy to arrive");
    for _ in 0..2 {
        turn_on();
        back("Atlas to take the key again");
    }
    assert_eq!(saved(&lab, "PreviousWindowsSnippingSetting"), Some(1.into()), "for when the program is removed");
    company.requires(&[("ReplacePrintScreen", "0")]);
    wait("the key to go back to Windows", || (key.now() == Some(1)).then_some(()));
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// Windows ends whoever takes long, and the person is watching.
#[test]
fn the_end_of_the_session_waits_only_once_for_the_files() {
    let _only = alone();
    let lab = Lab::new("sessao");
    let files = ["settings.json", "state.json"].map(|name| lab.folder.join(name));
    files.iter().for_each(|f| std::fs::write(f, "{}").unwrap());
    // Nobody can read them, or nobody can write them. A try to write takes longer, above all in a busy computer.
    for (others, limit) in [(0, 3500), (1, 8000)] {
        let held = files.each_ref().map(|f| hold(f, others));
        let app = lab.start(&exe(), "--background");
        wait("the program to be ready", || instance::send("STARTWITHWINDOWS:0").then_some(()));
        std::thread::sleep(Duration::from_millis(500));
        let start = Instant::now();
        unsafe { PostMessageW(Some(lab.host()), WM_ENDSESSION, WPARAM(1), LPARAM(0)).unwrap() };
        assert_eq!(app.ends(SOON), Some(0));
        assert!(start.elapsed() < Duration::from_millis(limit), "{others}: {:?}", start.elapsed());
        drop(held);
    }
}

#[test]
fn print_screen_goes_back_to_windows_when_the_program_is_removed() {
    let _only = alone();
    let lab = Lab::new("remover");
    let new = r#"{"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    for (settings, before, others, after) in [
        (OWNED, 0, None, Some(1)),
        // Nobody can write the file: only the copy that is open knows what the key did.
        (new, 1, Some(1), Some(1)),
        // Nobody can read it, and nobody can wait: the key is as in a new Windows.
        (OWNED, 0, Some(0), None),
    ] {
        let (key, app, held) = PrintScreen::taken_by(&lab, settings, before, others);
        assert_eq!(lab.start(&exe(), "--quit --forget").ends(SOON), Some(0));
        assert_eq!(app.ends(SOON), Some(0));
        assert_eq!(key.now(), after, "held: {others:?}");
        drop(held);
    }
}

/// Windows opens the copy of the whole computer for everybody. Whoever does not want that may have the settings in a
/// network that comes a little later.
#[test]
fn at_the_sign_in_it_leaves_as_soon_as_it_knows_that_nobody_wants_it() {
    let _only = alone();
    let lab = Lab::new("entrada");
    let file = lab.folder.join("settings.json");
    let choice = r#"{"StartWithWindows":false,"JpegQuality":71,"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(&file, choice).unwrap();
    let list = format!("Software\\AtlasScreenShotTests\\{}\\Run", instance::sandbox_name());
    let start = || lab.start(&exe(), "--background --at-logon");
    assert_eq!(start().ends(SOON), Some(0));
    assert!(!lab.folder.join("state.json").exists(), "it did not even open");

    let held = hold(&file, 0);
    let app = start();
    wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(reg::get_text(reg::Root::User, &list, "AtlasScreenShot"), None, "nobody asked for it");
    drop(held);
    assert_eq!(app.ends(SOON), Some(0), "it leaves by itself");
    assert_eq!(saved(&lab, "JpegQuality"), Some(71.into()));

    // The file may also come while the program is opening, between one reading and the next.
    let held = hold(&file, 0);
    let app = start();
    std::thread::sleep(Duration::from_millis(1500));
    drop(held);
    assert_eq!(app.ends(Duration::from_secs(6)), Some(0), "nobody asked for it");

    // Somebody who has already opened it is using it, with the window or without it.
    let held = hold(&file, 0);
    let app = start();
    wait("the program to open", || instance::send("ACTIVATE").then_some(()));
    let hub = lab.wait_window("Window");
    std::thread::sleep(Duration::from_millis(300));
    unsafe { PostMessageW(Some(hub), WM_CLOSE, Default::default(), Default::default()).unwrap() };
    lab.wait_no_window("Window");
    drop(held);
    assert_eq!(app.ends(Duration::from_secs(4)), None);
    assert_eq!(saved(&lab, "StartWithWindows"), Some(false.into()));
    assert!(instance::ask_to_quit());
    assert_eq!(app.ends(SOON), Some(0));
}

/// Others may read the file and not let anybody change it. The change waits, also when the program is closing.
#[test]
fn what_cannot_be_written_now_is_written_later() {
    let _only = alone();
    let lab = Lab::new("gravar");
    let file = lab.folder.join("settings.json");
    std::fs::write(&file, r#"{"Language":"pt-BR","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#).unwrap();
    let app = lab.start(&exe(), "--background");
    wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
    std::thread::sleep(Duration::from_millis(500));
    let held = hold(&file, 1);
    assert!(instance::send("LANGUAGE:en-US"));
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(saved(&lab, "Language"), Some("pt-BR".into()));
    drop(held);
    wait("the change to be saved", || (saved(&lab, "Language")? == "en-US").then_some(()));

    let held = hold(&file, 1);
    // The program only takes the second one after it has understood the first.
    assert!(instance::send("LANGUAGE:es-ES") && instance::send("ANYBODY"));
    assert!(instance::ask_to_quit());
    std::thread::sleep(Duration::from_millis(600));
    drop(held);
    assert_eq!(app.ends(SOON), Some(0));
    assert_eq!(saved(&lab, "Language"), Some("es-ES".into()));
}

/// The program is busy writing, and hears at the same time what else to change and that it has to close.
#[test]
fn what_was_chosen_right_before_the_end_is_saved() {
    let _only = alone();
    let lab = Lab::new("no-fim");
    let choices = r#"{"Language":"pt-BR","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(lab.folder.join("settings.json"), choices).unwrap();
    let app = lab.start(&exe(), "--background");
    wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
    // The program only takes the second one after it has understood the first.
    let say = |what: &str| assert!(instance::send(what) && instance::send("ANYBODY"), "{what}");
    let gate = Gate::new(&lab.folder.join(format!("settings.{}.tmp", app.id)));
    say("LANGUAGE:en-US");
    gate.wait();
    say("LANGUAGE:es-ES");
    say("QUIT");
    drop(gate);
    assert_eq!(app.ends(SOON), Some(0));
    assert_eq!(saved(&lab, "Language"), Some("es-ES".into()));
}

/// Each editor remembers how the person was drawing when it closes, also when it closes because the person leaves.
#[test]
fn leaving_remembers_the_tool_of_an_open_editor() {
    let _only = alone();
    let lab = Lab::new("ferramenta");
    set_language(Language::En);
    let choices = r#"{"Language":"en-US","EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#;
    std::fs::write(lab.folder.join("settings.json"), choices).unwrap();
    let app = lab.start(&exe(), "--background");
    wait("the program to be ready", || instance::send("ANYBODY").then_some(()));
    let editor = edit(&lab);
    std::thread::sleep(Duration::from_millis(300));
    key(editor, b'E' as u16);
    unsafe { PostMessageW(Some(lab.host()), WM_TRAY, WPARAM(0), LPARAM(WM_CONTEXTMENU as isize)).unwrap() };
    press(&lab, lab.wait_window("Menu"), t(T::TrayExit));
    assert_eq!(app.ends(SOON), Some(0));
    let state = std::fs::read_to_string(lab.folder.join("state.json")).unwrap();
    assert!(state.contains("Ellipse"), "{state}");
}

/// Waiting for a file that will never open would leave the program without memory. It stays aside, for whoever can.
#[test]
fn settings_that_nobody_can_read_are_put_aside() {
    let _only = alone();
    let lab = Lab::new("aparte");
    // Windows answers the same as for a file of somebody else: access denied.
    std::fs::create_dir(lab.folder.join("settings.json")).unwrap();
    assert_eq!(lab.start(&exe(), "--language es-ES").ends(SOON), Some(0));
    assert_eq!(saved(&lab, "Language"), Some("es-ES".into()));
    assert!(lab.folder.join("settings.unreadable.json").is_dir());
}

/// Another program can have something with the same name. This one does not stay there for ever, using the processor.
#[test]
fn a_name_that_belongs_to_something_else_does_not_hold_the_program() {
    let _only = alone();
    let lab = Lab::new("nome");
    let name = format!("Local\\AtlasScreenShotSandbox-{}_Primary_{}", instance::sandbox_name(), instance::user_sid());
    let _taken = instance::Signal::create(&name).unwrap();
    assert_eq!(lab.start(&exe(), "").ends(SOON), Some(1));
    let log = std::fs::read_to_string(lab.folder.join("Local/Logs/atlas.log")).unwrap_or_default();
    assert!(log.contains("could not open"), "{log}");
}

/// Also in a console, it speaks the language that the person chose.
#[test]
fn the_help_is_in_the_language_of_the_person() {
    let _only = alone();
    let lab = Lab::new("ajuda");
    for (language, words) in
        [("pt-BR", "fecha a cópia aberta"), ("es-ES", "cierra la copia abierta"), ("en-US", "closes the open copy")]
    {
        std::fs::write(lab.folder.join("settings.json"), format!(r#"{{"Language":"{language}"}}"#)).unwrap();
        let out = std::process::Command::new(exe()).arg("--help").output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains(words), "{language}: {text}");
        // Only the explanations change.
        assert!(text.contains("--start-with-windows [on|off]"), "{language}: {text}");
    }
}

/// The setup opens the program beside the clock. The window comes with the last page of the setup, or days later.
#[test]
fn the_first_window_says_how_to_begin() {
    let _only = alone();
    let lab = Lab::new("primeira");
    let said = |text: &str, s: T| text.contains(t(s).split('{').next().unwrap());
    let ready = || wait("the program to be ready", || instance::Primary::is_running().then_some(()));

    let first = lab.start(&exe(), "--background");
    ready();
    assert_eq!(lab.start(&exe(), "--quit").ends(SOON), Some(0));
    assert_eq!(first.ends(SOON), Some(0));

    let second = lab.start(&exe(), "--background");
    ready();
    assert_eq!(lab.start(&exe(), "").ends(SOON), Some(0));
    let text = wait("the tip", || {
        let text = words(&lab, lab.window("Window")?);
        said(&text, T::FirstRun).then_some(text)
    });
    assert!(!said(&text, T::FromOne), "nobody had a version 1 here: {text}");
    assert_eq!(lab.start(&exe(), "--quit").ends(SOON), Some(0));
    assert_eq!(second.ends(SOON), Some(0));

    let third = lab.start(&exe(), "");
    let hub = lab.wait_window("Window");
    std::thread::sleep(Duration::from_millis(500));
    let text = words(&lab, hub);
    assert!(text.lines().count() > 10 && !said(&text, T::FirstRun), "once is enough: {text}");
    assert_eq!(lab.start(&exe(), "--quit").ends(SOON), Some(0));
    assert_eq!(third.ends(SOON), Some(0));
}

#[test]
fn background_shows_nothing() {
    let _only = alone();
    let lab = Lab::new("fundo");
    std::fs::write(
        lab.folder.join("settings.json"),
        r#"{"StartWithWindows":false,"EnableAutoUpdate":false,"AutoUpdateMode":"Off"}"#,
    )
    .unwrap();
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
