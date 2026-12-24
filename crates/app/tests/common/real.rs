//! Runs the real program on a desktop of its own, which nobody sees, with its data in a temporary folder.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use atlas_core::reg;
use windows::Win32::Foundation::*;
use windows::Win32::System::StationsAndDesktops::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR};

/// The program of this build, or another one, to compare them. Never the one that somebody uses.
pub fn exe() -> PathBuf {
    let exe = std::env::var_os("ATLAS_TEST_EXE").map_or(env!("CARGO_BIN_EXE_AtlasScreenShot").into(), PathBuf::from);
    let folder = exe.parent().and_then(|d| d.file_name()).unwrap_or_default();
    assert!(!folder.eq_ignore_ascii_case("Atlas ScreenShot"), "{} is installed", exe.display());
    exe
}

/// Desktop, folder and names of one test. Everything goes away with it.
pub struct Lab {
    desktop: HDESK,
    name: String,
    pub folder: PathBuf,
}

/// The environment is shared by the tests of a file, and so are the names of the program: one at a time.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn alone() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

impl Lab {
    pub fn new(tag: &str) -> Lab {
        let name = format!("AtlasTest-{tag}-{}", std::process::id());
        let folder = std::env::temp_dir().join(&name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let desktop = unsafe {
            CreateDesktopW(&HSTRING::from(&name), PCWSTR::null(), None, Default::default(), GENERIC_ALL.0, None)
                .unwrap()
        };
        // Read by the programs this one starts, and by the modules of the program used here.
        unsafe {
            use windows::Win32::UI::HiDpi::*;
            // Pixels, not the coordinates that Windows invents for old programs.
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            std::env::set_var("ATLAS_SANDBOX", "1");
            std::env::set_var("ATLAS_SCREENSHOT_DATA", &folder);
            std::env::set_var("ATLAS_TEST_SCREEN", folder.join("screen.bmp"));
        }
        std::fs::write(folder.join("screen.bmp"), bitmap(side("ATLAS_TEST_W", 1920), side("ATLAS_TEST_H", 1080)))
            .unwrap();
        // Whoever looks for a text has to speak like the program, which starts in the language of Windows.
        atlas_app::strings::set_language(atlas_core::settings::Language::Auto);
        Lab { desktop, name, folder }
    }

    pub fn start(&self, exe: &Path, args: &str) -> Running {
        self.start_on(exe, args, true)
    }

    /// Hidden or on the desktop of the person, where the windows open behind the others.
    pub fn start_on(&self, exe: &Path, args: &str, hidden: bool) -> Running {
        let mut line: Vec<u16> = format!("\"{}\" {args}", exe.display()).encode_utf16().chain(Some(0)).collect();
        let mut desk: Vec<u16> = format!("WinSta0\\{}", self.name).encode_utf16().chain(Some(0)).collect();
        let si = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
        let si = if hidden { STARTUPINFOW { lpDesktop: PWSTR(desk.as_mut_ptr()), ..si } } else { si };
        let mut pi = PROCESS_INFORMATION::default();
        unsafe {
            CreateProcessW(
                None,
                Some(PWSTR(line.as_mut_ptr())),
                None,
                None,
                false,
                Default::default(),
                None,
                None,
                &si,
                &mut pi,
            )
            .unwrap();
            let _ = CloseHandle(pi.hThread);
        }
        Running { id: pi.dwProcessId, handle: pi.hProcess }
    }

    /// Visible windows of the program on this desktop: class and handle.
    pub fn windows(&self) -> Vec<(String, HWND)> {
        self.every_window().into_iter().filter(|w| unsafe { IsWindowVisible(w.1) }.as_bool()).collect()
    }

    /// The one that nobody sees, where the news of Windows arrive.
    pub fn host(&self) -> HWND {
        self.every_window().into_iter().find(|w| w.0 == "AtlasScreenShot.Host").unwrap().1
    }

    /// Windows of Windows that choose a file or a folder.
    pub fn dialogs(&self) -> Vec<HWND> {
        let open = |w: &(String, HWND)| w.0 == "#32770" && unsafe { IsWindowVisible(w.1) }.as_bool();
        self.all_windows().into_iter().filter(open).map(|w| w.1).collect()
    }

    fn every_window(&self) -> Vec<(String, HWND)> {
        self.all_windows().into_iter().filter(|w| w.0.starts_with("AtlasScreenShot.")).collect()
    }

    fn all_windows(&self) -> Vec<(String, HWND)> {
        unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
            let mut b = [0u16; 128];
            let n = unsafe { GetClassNameW(h, &mut b) } as usize;
            unsafe { &mut *(out.0 as *mut Vec<(String, HWND)>) }.push((String::from_utf16_lossy(&b[..n]), h));
            true.into()
        }
        let mut v: Vec<(String, HWND)> = Vec::new();
        unsafe {
            let _ = EnumDesktopWindows(Some(self.desktop), Some(each), LPARAM(&mut v as *mut _ as isize));
        }
        v
    }

    pub fn window(&self, class: &str) -> Option<HWND> {
        self.windows().into_iter().find(|w| w.0 == format!("AtlasScreenShot.{class}")).map(|w| w.1)
    }

    pub fn wait_window(&self, class: &str) -> HWND {
        wait(&format!("window {class}"), || self.window(class))
    }

    /// Runs something that has to see the hidden desktop.
    pub fn there<R: Send>(&self, f: impl FnOnce() -> R + Send) -> R {
        let d = self.desktop.0 as isize;
        std::thread::scope(|s| {
            let t = s.spawn(move || unsafe {
                use windows::Win32::System::Com::*;
                SetThreadDesktop(HDESK(d as _)).unwrap();
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                f()
            });
            t.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
        })
    }

    pub fn wait_no_window(&self, class: &str) {
        wait(&format!("window {class} to close"), || self.window(class).is_none().then_some(()))
    }
}

fn side(name: &str, usual: u32) -> u32 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual)
}

/// Colorful picture that stands for the screen.
fn bitmap(w: u32, h: u32) -> Vec<u8> {
    let mut b = b"BM".to_vec();
    for v in [54 + w * h * 4, 0, 54, 40, w, h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        b.extend(v.to_le_bytes());
    }
    for y in 0..h {
        for x in 0..w {
            b.extend([(x / 8) as u8, (y / 5) as u8, ((x ^ y) & 0xFF) as u8, 255]);
        }
    }
    b
}

impl Drop for Lab {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseDesktop(self.desktop);
        }
        // A program that has just ended still holds its file for a moment.
        for _ in 0..40 {
            if std::thread::panicking() || std::fs::remove_dir_all(&self.folder).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        reg::delete_tree(reg::Root::User, &format!("Software\\AtlasScreenShotTests\\{}", self.name));
    }
}

pub struct Running {
    pub id: u32,
    handle: HANDLE,
}

impl Running {
    /// Exit code, if it ends within the limit.
    pub fn ends(&self, limit: Duration) -> Option<u32> {
        unsafe {
            if WaitForSingleObject(self.handle, limit.as_millis() as u32) != WAIT_OBJECT_0 {
                return None;
            }
            let mut code = 0;
            GetExitCodeProcess(self.handle, &mut code).ok()?;
            Some(code)
        }
    }

    pub fn is_running(&self) -> bool {
        self.ends(Duration::ZERO).is_none()
    }

    /// (private memory, memory in use), in MB.
    pub fn memory(&self) -> (f64, f64) {
        use windows::Win32::System::ProcessStatus::*;
        let mut m =
            PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
        unsafe {
            let _ = K32GetProcessMemoryInfo(self.handle, &mut m as *mut _ as _, m.cb);
        }
        (m.PrivateUsage as f64 / 1048576.0, m.WorkingSetSize as f64 / 1048576.0)
    }

    pub fn end(&self) {
        unsafe {
            let _ = TerminateProcess(self.handle, 9);
        }
        self.ends(Duration::from_secs(5));
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if self.is_running() {
            self.end();
        }
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}

pub fn wait<R>(what: &str, f: impl FnMut() -> Option<R>) -> R {
    wait_up_to(Duration::from_secs(12), what, f)
}

pub fn wait_up_to<R>(limit: Duration, what: &str, mut f: impl FnMut() -> Option<R>) -> R {
    let end = Instant::now() + limit;
    loop {
        if let Some(r) = f() {
            return r;
        }
        assert!(Instant::now() < end, "waited too long for: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What a window shows, even when it is behind others.
pub fn picture(h: HWND) -> atlas_ui::Pixels {
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
    unsafe {
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).unwrap();
        let (w, t) = (r.right - r.left, r.bottom - r.top);
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let head = BITMAPINFOHEADER {
            biSize: 40,
            biWidth: w,
            biHeight: -t,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let info = BITMAPINFO { bmiHeader: head, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(Some(screen), &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
        let old = SelectObject(dc, bmp.into());
        const PW_RENDERFULLCONTENT: u32 = 2;
        assert!(PrintWindow(h, dc, PRINT_WINDOW_FLAGS(PW_RENDERFULLCONTENT)).as_bool());
        let _ = GdiFlush();
        let mut px = atlas_ui::Pixels::new(w as u32, t as u32);
        std::ptr::copy_nonoverlapping(bits as *const u8, px.data.as_mut_ptr(), px.data.len());
        px.data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
        SelectObject(dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        px
    }
}

/// Policies of the tests, in the place of the ones of the computer and of the person. The program follows the keys that
/// exist when it opens.
pub struct Company(String);

impl Company {
    pub fn new() -> Company {
        let key = format!("Software\\AtlasScreenShotTests\\{}\\Policies", atlas_app::instance::sandbox_name());
        let c = Company(key);
        c.requires(&[]);
        c
    }

    /// These and no other, as Group Policy and Intune write them.
    pub fn requires(&self, policies: &[(&str, &str)]) {
        self.write("Machine", policies);
    }

    pub fn suggests(&self, policies: &[(&str, &str)]) {
        self.write("Machine\\Recommended", policies);
    }

    fn write(&self, part: &str, policies: &[(&str, &str)]) {
        let key = format!("{}\\{part}", self.0);
        for (old, _) in reg::values(reg::Root::User, &key).iter() {
            reg::delete_value(reg::Root::User, &key, old);
        }
        // The key has to be there for whoever follows it.
        reg::set_text(reg::Root::User, &key, "UpdateChannel", "").unwrap();
        for (name, v) in policies {
            match v.parse() {
                Ok(n) => reg::set_u32(reg::Root::User, &key, name, n).unwrap(),
                Err(_) => reg::set_text(reg::Root::User, &key, name, v).unwrap(),
            }
        }
    }
}

/// Another program has the file and lets the others do this much with it: 0, nothing; 1, only read.
pub fn hold(path: &Path, others: u32) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().read(true).share_mode(others).open(path).unwrap()
}

/// The next program that opens this file stays there until this goes away.
pub struct Gate {
    _file: std::fs::File,
    opened: Box<windows::Win32::System::IO::OVERLAPPED>,
}

impl Gate {
    pub fn new(path: &Path) -> Gate {
        use std::os::windows::fs::OpenOptionsExt;
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::System::IO::{DeviceIoControl, OVERLAPPED};
        const REQUEST_BATCH_OPLOCK: u32 = 0x9_0008;
        const OVERLAPPED_FLAG: u32 = 0x4000_0000;
        let mut how = std::fs::OpenOptions::new();
        let file = how.read(true).write(true).create(true).custom_flags(OVERLAPPED_FLAG).open(path).unwrap();
        let event = unsafe { CreateEventW(None, true, false, None).unwrap() };
        let mut opened = Box::new(OVERLAPPED { hEvent: event, ..Default::default() });
        let h = HANDLE(file.as_raw_handle());
        let asked = unsafe { DeviceIoControl(h, REQUEST_BATCH_OPLOCK, None, 0, None, 0, None, Some(&mut *opened)) };
        assert_eq!(asked.unwrap_err().code(), ERROR_IO_PENDING.to_hresult());
        Gate { _file: file, opened }
    }

    /// Until somebody opens it.
    pub fn wait(&self) {
        assert_eq!(unsafe { WaitForSingleObject(self.opened.hEvent, 12_000) }, WAIT_OBJECT_0, "nobody opened it");
    }
}

impl Drop for Gate {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.opened.hEvent) };
    }
}

/// Saves a picture for a person to look at, when `ATLAS_SHOTS` says where.
pub fn keep(name: &str, px: &atlas_ui::Pixels) {
    if let Some(d) = std::env::var_os("ATLAS_SHOTS") {
        atlas_ui::gfx::init_com();
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(PathBuf::from(d).join(format!("{name}.png")), atlas_ui::gfx::encode_png(px).unwrap()).unwrap();
    }
}

/// Everything of Atlas that a screen reader would find in a window. For Windows, the dialogs that are over it are inside.
pub fn words(lab: &Lab, window: HWND) -> String {
    use windows::Win32::System::Com::*;
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::*;
    use windows::core::BSTR;
    let h = window.0 as isize;
    lab.there(|| unsafe {
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).unwrap();
        let cache = uia.CreateCacheRequest().unwrap();
        cache.AddProperty(UIA_NamePropertyId).unwrap();
        let ours = VARIANT::from(BSTR::from("Atlas"));
        let ours = uia.CreatePropertyCondition(UIA_FrameworkIdPropertyId, &ours).unwrap();
        // While a window draws itself for the first time, it may not answer in the two seconds that Windows waits for it.
        let root = wait("the window to answer", || uia.ElementFromHandle(HWND(h as _)).ok());
        let all = wait("what it has", || root.FindAllBuildCache(TreeScope_Descendants, &ours, &cache).ok());
        // A message that goes away in the middle of the reading is not there any more.
        let name = |i| Some(String::from_utf16_lossy(&all.GetElement(i).ok()?.CachedName().ok()?));
        (0..all.Length().unwrap()).filter_map(name).collect::<Vec<_>>().join("\n")
    })
}

/// What a screen reader says by itself after `act`, if it says something.
pub fn heard(lab: &Lab, window: HWND, act: impl FnOnce() + Send) -> Option<String> {
    use std::sync::mpsc;
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::*;
    #[windows::core::implement(IUIAutomationEventHandler)]
    struct Ear(mpsc::Sender<String>);
    impl IUIAutomationEventHandler_Impl for Ear_Impl {
        fn HandleAutomationEvent(
            &self,
            who: windows::core::Ref<IUIAutomationElement>,
            _: UIA_EVENT_ID,
        ) -> windows::core::Result<()> {
            let _ = self.0.send(String::from_utf16_lossy(&unsafe { who.ok()?.CachedName() }?));
            Ok(())
        }
    }
    let h = window.0 as isize;
    lab.there(|| unsafe {
        let (tell, listen) = mpsc::channel();
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).unwrap();
        let cache = uia.CreateCacheRequest().unwrap();
        cache.AddProperty(UIA_NamePropertyId).unwrap();
        let root = wait("the window to answer", || uia.ElementFromHandle(HWND(h as _)).ok());
        let ear: IUIAutomationEventHandler = Ear(tell).into();
        uia.AddAutomationEventHandler(UIA_LiveRegionChangedEventId, &root, TreeScope_Subtree, &cache, &ear).unwrap();
        act();
        let first = listen.recv_timeout(Duration::from_secs(5)).ok();
        let _ = uia.RemoveAllEventHandlers();
        first
    })
}

/// Presses a button by its name, as a screen reader does.
pub fn press(lab: &Lab, window: HWND, name: &str) {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::*;
    let h = window.0 as isize;
    lab.there(|| unsafe {
        let uia: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).unwrap();
        // A hidden window cannot come to the front, and each action would wait two seconds for it.
        uia.SetAutoSetFocus(false).unwrap();
        let root = wait("the window to answer", || uia.ElementFromHandle(HWND(h as _)).ok());
        let named = uia.CreatePropertyCondition(UIA_NamePropertyId, &name.into()).unwrap();
        // The last one is on top. Windows gives names to the buttons of the frame too, in its own language.
        let button = wait(name, || {
            let all = root.FindAll(TreeScope_Descendants, &named).ok()?;
            all.GetElement(all.Length().ok()? - 1).ok()
        });
        let invoke: IUIAutomationInvokePattern = button.GetCurrentPatternAs(UIA_InvokePatternId).unwrap();
        invoke.Invoke().unwrap();
    });
}

/// Goes to a page or to a tab by its name, as a screen reader does.
pub fn choose(lab: &Lab, window: HWND, name: &str) {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::*;
    let h = window.0 as isize;
    lab.there(|| unsafe {
        let uia: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).unwrap();
        uia.SetAutoSetFocus(false).unwrap();
        let root = wait("the window to answer", || uia.ElementFromHandle(HWND(h as _)).ok());
        let named = uia.CreatePropertyCondition(UIA_NamePropertyId, &name.into()).unwrap();
        // A page may take a moment to be drawn.
        let item: IUIAutomationSelectionItemPattern = wait(name, || {
            root.FindFirst(TreeScope_Descendants, &named).ok()?.GetCurrentPatternAs(UIA_SelectionItemPatternId).ok()
        });
        item.Select().unwrap();
    });
}

pub fn drag(h: HWND, from: (i32, i32), to: (i32, i32)) {
    mouse(h, WM_MOUSEMOVE, from.0, from.1, 0);
    mouse(h, WM_LBUTTONDOWN, from.0, from.1, 1);
    for i in 1..=4 {
        mouse(h, WM_MOUSEMOVE, from.0 + (to.0 - from.0) * i / 4, from.1 + (to.1 - from.1) * i / 4, 1);
    }
    mouse(h, WM_LBUTTONUP, to.0, to.1, 0);
}

/// A rectangle in the middle of the picture.
pub fn draw_in_the_editor(h: HWND) {
    let mut r = RECT::default();
    unsafe { GetClientRect(h, &mut r).unwrap() };
    let (x, y) = (r.right / 3, r.bottom / 2);
    std::thread::sleep(Duration::from_millis(300));
    key(h, b'R' as u16);
    drag(h, (x, y), (x + 100, y + 60));
}

pub fn key(h: HWND, vk: u16) {
    unsafe {
        PostMessageW(Some(h), WM_KEYDOWN, WPARAM(vk as usize), LPARAM(1)).unwrap();
        PostMessageW(Some(h), WM_KEYUP, WPARAM(vk as usize), LPARAM(1 | 3 << 30)).unwrap();
    }
}

pub fn mouse(h: HWND, msg: u32, x: i32, y: i32, buttons: usize) {
    unsafe {
        PostMessageW(Some(h), msg, WPARAM(buttons), LPARAM((y << 16 | (x & 0xFFFF)) as isize)).unwrap();
    }
}
