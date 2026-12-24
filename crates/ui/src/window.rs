//! Real windows.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::Ime::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, PCWSTR, Result, w};

use crate::geom::*;
use crate::gfx::{Driver, Gfx, Pixels, bitmap_props, composition_swap_chain, window_swap_chain};
use crate::node::*;
use crate::painter::Canvas;
use crate::ui::{Accessible, Clipboard, Output, Ui};
use crate::uia;
use crate::view::{Effect, Event, Host, Info, View};

/// Hears when a field starts and stops waiting for a new shortcut.
type Recorder = Rc<dyn Fn(bool)>;

thread_local! {
    static GFX: RefCell<Option<Rc<Gfx>>> = const { RefCell::new(None) };
    static ICONS: Cell<(HICON, HICON)> = const { Cell::new((HICON(std::ptr::null_mut()), HICON(std::ptr::null_mut()))) };
    static RECORDING: Cell<bool> = const { Cell::new(false) };
    static SHY: Cell<bool> = const { Cell::new(false) };
    static ON_RECORDING: RefCell<Option<Recorder>> = const { RefCell::new(None) };
}

/// Windows open behind the others, without taking the keyboard, and leave the clipboard alone. For tests, on a computer
/// that somebody is using.
pub fn set_shy(on: bool) {
    SHY.set(on);
}

/// Tells when a window starts and stops recording a shortcut, so the global ones can step aside.
pub fn on_recording(f: impl Fn(bool) + 'static) {
    ON_RECORDING.set(Some(Rc::new(f)));
}

fn set_recording(on: bool) {
    if RECORDING.replace(on) != on
        && let Some(f) = ON_RECORDING.with_borrow(|f| f.clone())
    {
        f(on);
    }
}

/// Graphics device of the interface thread, created on demand and again after a device loss.
pub fn gfx() -> Result<Rc<Gfx>> {
    GFX.with_borrow_mut(|g| {
        if let Some(g) = g
            && !g.is_lost()
        {
            return Ok(g.clone());
        }
        // A way out when the driver of the video card is broken, and a way to compare.
        let software = std::env::var_os("ATLAS_GRAPHICS").is_some_and(|v| v.eq_ignore_ascii_case("software"));
        let new = Gfx::new(if software { Driver::Software } else { Driver::Auto })?;
        *g = Some(new.clone());
        Ok(new)
    })
}

/// Releases the graphics device when nobody is using it, so an idle application stays small.
pub fn release_gfx() {
    GFX.with_borrow_mut(|g| {
        if let Some(x) = g
            && Rc::strong_count(x) == 1
        {
            x.trim();
            *g = None;
        }
    });
    give_memory_back();
}

/// Windows keeps the memory of the pictures that were freed, for the next ones. Between two captures there may be hours.
fn give_memory_back() {
    use windows::Win32::System::Memory::*;
    // HEAP_OPTIMIZE_RESOURCES_INFORMATION: version and flags.
    let how = [1u32, 0];
    unsafe {
        let _ = HeapSetInformation(None, HeapOptimizeResources, Some(how.as_ptr() as _), size_of_val(&how));
        if let Ok(h) = GetProcessHeap() {
            HeapCompact(h, HEAP_FLAGS(0));
        }
    }
}

/// Icons (big, small) given to new windows.
pub fn set_window_icons(big: HICON, small: HICON) {
    ICONS.set((big, small));
}

/// Icon made of a picture. Whoever receives it has to destroy it.
pub fn icon_from(px: &Pixels) -> Option<HICON> {
    let straight = crate::gfx::unpremultiply(px);
    unsafe {
        let color = CreateBitmap(px.w as i32, px.h as i32, 1, 32, Some(straight.as_ptr() as _));
        // Ignored by icons with transparency, but it has to exist.
        let mask = CreateBitmap(px.w as i32, px.h as i32, 1, 1, None);
        let icon =
            CreateIconIndirect(&ICONINFO { fIcon: true.into(), hbmMask: mask, hbmColor: color, ..Default::default() });
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon.ok()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Frame {
    /// Title bar drawn by the view, resizable, with snap layouts and Mica when available.
    Standard,
    /// Like `Standard`, with a fixed size.
    Dialog,
    /// Transparent, always on top, without taskbar button.
    Popup { activate: bool },
    /// Opaque window that covers exactly this area of the desktop, in physical pixels.
    Screen(RECT),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    /// Center of the work area of the monitor where the pointer is.
    Center,
    /// Center of another window.
    Over(HWND),
    /// Top-left corner, in physical pixels.
    Px(i32, i32),
}

pub struct Options {
    pub title: String,
    pub class: PCWSTR,
    pub frame: Frame,
    pub size: Size,
    pub min_size: Size,
    pub at: At,
    pub owner: HWND,
    pub maximized: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            title: String::new(),
            class: w!("AtlasScreenShot.Window"),
            frame: Frame::Standard,
            size: size(800.0, 600.0),
            min_size: size(320.0, 200.0),
            at: At::Center,
            owner: HWND::default(),
            maximized: false,
        }
    }
}

enum Item<M> {
    Event(Event),
    Msg(M),
    Pointer(PointerKind, Point, Mods),
    Key(Chord, bool),
    Char(String),
    /// Asked by an assistive technology.
    Ask(Id, uia::Act),
}

impl<M> Item<M> {
    fn is_from_the_person(&self) -> bool {
        match self {
            Item::Pointer(kind, ..) => *kind != PointerKind::Leave,
            Item::Key(..) | Item::Char(_) | Item::Ask(..) => true,
            Item::Msg(_) | Item::Event(_) => false,
        }
    }
}

struct Surface {
    canvas: Canvas,
    swap: IDXGISwapChain1,
    target: Option<ID2D1Bitmap1>,
    size: (u32, u32),
    _composition: Option<(IDCompositionDevice, IDCompositionTarget, IDCompositionVisual)>,
}

struct State<V: View> {
    view: V,
    ui: Ui<V::Msg>,
    surface: Option<Surface>,
    dirty: bool,
    dark: Option<bool>,
}

struct Inner<V: View> {
    hwnd: Cell<HWND>,
    frame: Frame,
    min_size: Size,
    scale: Cell<f32>,
    fixed_scale: Cell<bool>,
    mica: Cell<bool>,
    active: Cell<bool>,
    queue: RefCell<VecDeque<Item<V::Msg>>>,
    busy: Cell<bool>,
    state: RefCell<State<V>>,
    tracking: Cell<bool>,
    nc_down: Cell<bool>,
    /// Windows gave the window its number, and with it who answers its messages.
    born: Cell<bool>,
    /// Drawings that failed in a row.
    failures: Cell<u32>,
    shown: Cell<bool>,
    closing: Cell<bool>,
    surrogate: Cell<u16>,
    start: Instant,
    /// Runs after the window is gone.
    on_closed: RefCell<Option<Box<dyn FnOnce()>>>,
    /// Position when it closed, in pixels, and if it was maximized.
    last_place: Cell<Option<(RECT, bool)>>,
    /// Focus and elements that the assistive technologies know about.
    told: Cell<(Option<Id>, u64)>,
    /// Messages that they already read out loud and are still there.
    read_out: RefCell<Vec<(Id, String)>>,
}

trait Proc {
    fn message(self: Rc<Self>, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT>;
}

/// Handle to an open window. Dropping it does not close the window.
pub struct Window<V: View>(Rc<Inner<V>>);

impl<V: View> Clone for Window<V> {
    fn clone(&self) -> Self {
        Window(self.0.clone())
    }
}

fn modifiers() -> Mods {
    let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
    Mods { ctrl: down(VK_CONTROL), shift: down(VK_SHIFT), alt: down(VK_MENU), win: down(VK_LWIN) || down(VK_RWIN) }
}

/// The kind of a window, which is what tells the ones of Windows itself.
pub fn class_of(h: HWND) -> String {
    let mut name = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut name) }.max(0) as usize;
    String::from_utf16_lossy(&name[..n])
}

/// Windows keeps it, and nobody sees it.
pub fn is_hidden(h: HWND) -> bool {
    let mut cloaked = 0u32;
    let ok = unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4) };
    ok.is_ok() && cloaked != 0
}

/// Goes up from `below`, window by window.
fn is_over(h: HWND, below: HWND) -> bool {
    let up = |w: &HWND| unsafe { GetWindow(*w, GW_HWNDPREV) }.ok();
    std::iter::successors(up(&below), up).take(10_000).any(|w| w == h)
}

fn lo(l: isize) -> i32 {
    (l & 0xFFFF) as i16 as i32
}

fn hi(l: isize) -> i32 {
    ((l >> 16) & 0xFFFF) as i16 as i32
}

/// Windows 11 22H2 or later: `DWMWA_SYSTEMBACKDROP_TYPE` exists.
fn supports_backdrop() -> bool {
    use windows::Win32::System::Registry::*;
    let mut buf = [0u16; 16];
    let mut len = (buf.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as _),
            Some(&mut len),
        )
    };
    r.is_ok() && String::from_utf16_lossy(&buf).trim_end_matches('\0').parse::<u32>().is_ok_and(|b| b >= 22621)
}

pub fn high_contrast() -> bool {
    let mut hc = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    unsafe {
        SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, Some(&mut hc as *mut _ as _), Default::default()).is_ok()
            && (hc.dwFlags.0 & HCF_HIGHCONTRASTON.0) != 0
    }
}

pub fn animations_enabled() -> bool {
    let mut on = windows::core::BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), Default::default());
    }
    on.as_bool()
}

/// Colors of the active Windows contrast theme.
pub fn contrast_theme() -> crate::Theme {
    let c = |i| {
        let v = unsafe { GetSysColor(i) };
        Color::rgb((v & 0xFF) << 16 | (v & 0xFF00) | (v >> 16) & 0xFF)
    };
    crate::Theme::contrast(
        c(COLOR_WINDOW),
        c(COLOR_WINDOWTEXT),
        c(COLOR_3DFACE),
        c(COLOR_HIGHLIGHT),
        c(COLOR_HIGHLIGHTTEXT),
        c(COLOR_HOTLIGHT),
    )
}

pub fn scale_at(p: POINT) -> f32 {
    unsafe {
        let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let (mut x, mut y) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        x as f32 / 96.0
    }
}

pub fn work_area_at(p: POINT) -> RECT {
    unsafe {
        let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(m, &mut mi);
        mi.rcWork
    }
}

pub fn cursor_pos() -> POINT {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}

impl<V: View> Window<V> {
    pub fn open(opt: Options, view: V) -> Result<Window<V>> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None)?.into();
            let (big, small) = ICONS.get();
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wndproc),
                hInstance: hinst,
                hIcon: big,
                hIconSm: small,
                lpszClassName: opt.class,
                ..Default::default()
            };
            // Fails when the class already exists, which is fine.
            RegisterClassExW(&wc);

            let cursor = cursor_pos();
            let (style, ex) = match opt.frame {
                Frame::Standard => (WS_OVERLAPPEDWINDOW, WS_EX_NOREDIRECTIONBITMAP | WS_EX_ACCEPTFILES),
                Frame::Dialog => (
                    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                    WS_EX_NOREDIRECTIONBITMAP | WS_EX_DLGMODALFRAME,
                ),
                Frame::Popup { activate } => (
                    WS_POPUP,
                    WS_EX_NOREDIRECTIONBITMAP
                        | WS_EX_TOPMOST
                        | WS_EX_TOOLWINDOW
                        | if activate { WINDOW_EX_STYLE(0) } else { WS_EX_NOACTIVATE },
                ),
                Frame::Screen(_) => (WS_POPUP, WS_EX_TOPMOST | WS_EX_TOOLWINDOW),
            };
            let anchor = match opt.at {
                // A window belongs to the monitor that has most of it, not to the one with its corner.
                At::Px(x, y) => {
                    let k = scale_at(POINT { x, y }) / 2.0;
                    POINT { x: x + (opt.size.w * k) as i32, y: y + (opt.size.h * k) as i32 }
                }
                At::Over(h) => {
                    let mut r = RECT::default();
                    let _ = GetWindowRect(h, &mut r);
                    POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }
                }
                At::Center => cursor,
            };
            let scale = scale_at(anchor);
            let (x, y, mut w, mut h) = match opt.frame {
                Frame::Screen(r) => (r.left, r.top, r.right - r.left, r.bottom - r.top),
                _ => {
                    let (w, h) = ((opt.size.w * scale).round() as i32, (opt.size.h * scale).round() as i32);
                    let wa = work_area_at(anchor);
                    match opt.at {
                        At::Px(x, y) => (x, y, w, h),
                        _ => {
                            let (w, h) = (w.min(wa.right - wa.left), h.min(wa.bottom - wa.top));
                            let c = if matches!(opt.at, At::Over(_)) {
                                anchor
                            } else {
                                POINT { x: (wa.left + wa.right) / 2, y: (wa.top + wa.bottom) / 2 }
                            };
                            let x = (c.x - w / 2).clamp(wa.left, (wa.right - w).max(wa.left));
                            let y = (c.y - h / 2).clamp(wa.top, (wa.bottom - h).max(wa.top));
                            (x, y, w, h)
                        }
                    }
                }
            };

            let g = gfx()?;
            let mut ui = Ui::new(&g, view.theme());
            ui.set_reduced_motion(!animations_enabled());
            let inner = Rc::new(Inner {
                hwnd: Cell::new(HWND::default()),
                frame: opt.frame,
                min_size: opt.min_size,
                scale: Cell::new(scale),
                fixed_scale: Cell::new(false),
                mica: Cell::new(false),
                active: Cell::new(true),
                queue: RefCell::new(VecDeque::new()),
                busy: Cell::new(false),
                state: RefCell::new(State { view, ui, surface: None, dirty: true, dark: None }),
                tracking: Cell::new(false),
                nc_down: Cell::new(false),
                born: Cell::new(false),
                failures: Cell::new(0),
                shown: Cell::new(false),
                closing: Cell::new(false),
                surrogate: Cell::new(0),
                start: Instant::now(),
                on_closed: RefCell::new(None),
                last_place: Cell::new(None),
                told: Cell::new((None, 0)),
                read_out: RefCell::new(Vec::new()),
            });
            let proc: Rc<dyn Proc> = inner.clone();
            let user = Box::into_raw(Box::new(proc));
            let hwnd = CreateWindowExW(
                ex,
                opt.class,
                &HSTRING::from(&opt.title),
                style,
                x,
                y,
                w,
                h,
                (!opt.owner.is_invalid()).then_some(opt.owner),
                None,
                Some(hinst),
                Some(user as _),
            );
            let hwnd = match hwnd {
                Ok(h) => h,
                Err(e) => {
                    // A window that was born and died has already freed it.
                    if !inner.born.get() {
                        drop(Box::from_raw(user));
                    }
                    return Err(e);
                }
            };
            // Windows has the last word about the monitor.
            let real = GetDpiForWindow(hwnd) as f32 / 96.0;
            if !matches!(opt.frame, Frame::Screen(_)) && real > 0.0 && real != scale {
                inner.scale.set(real);
                (w, h) = ((opt.size.w * real).round() as i32, (opt.size.h * real).round() as i32);
                let _ = SetWindowPos(hwnd, None, 0, 0, w, h, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
            if matches!(opt.frame, Frame::Standard | Frame::Dialog) {
                // Applies the WM_NCCALCSIZE below, which removes the system title bar.
                let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE;
                let mut r = RECT::default();
                let _ = GetWindowRect(hwnd, &mut r);
                let mut c = RECT::default();
                let _ = GetClientRect(hwnd, &mut c);
                let _ = SetWindowPos(hwnd, None, 0, 0, w, h, flags);
                if supports_backdrop() && !high_contrast() {
                    let kind = DWMSBT_MAINWINDOW;
                    let ok = DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &kind as *const _ as _, 4).is_ok();
                    inner.mica.set(ok);
                }
            }
            let win = Window(inner);
            win.0.render();
            if win.0.state.borrow().surface.is_none() {
                // The video card may have been lost since the last window: this time it is another one.
                win.0.render();
            }
            if win.0.state.borrow().surface.is_none() {
                let _ = DestroyWindow(hwnd);
                return Err(windows::core::Error::from_hresult(DXGI_ERROR_DEVICE_REMOVED));
            }
            if matches!(opt.frame, Frame::Popup { .. } | Frame::Screen(_)) {
                // Without the fading of Windows, they are off the screen in the next frame, before a capture.
                let off = windows::core::BOOL(1);
                let _ = DwmSetWindowAttribute(hwnd, DWMWA_TRANSITIONS_FORCEDISABLED, &off as *const _ as _, 4);
            }
            if SHY.get() {
                let _ = SetWindowPos(hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            let cmd = match opt.frame {
                _ if SHY.get() => SW_SHOWNA,
                Frame::Popup { activate: false } => SW_SHOWNOACTIVATE,
                _ if opt.maximized => SW_SHOWMAXIMIZED,
                _ => SW_SHOW,
            };
            let _ = ShowWindow(hwnd, cmd);
            win.0.shown.set(true);
            match opt.frame {
                Frame::Popup { activate: false } => {}
                Frame::Screen(_) => climb(hwnd, Why::Opened),
                _ => force_foreground(hwnd),
            }
            win.0.push(Item::Event(Event::Shown));
            Ok(win)
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.0.hwnd.get()
    }

    pub fn is_open(&self) -> bool {
        !self.0.hwnd.get().is_invalid()
    }

    /// Open, and nobody closed it. One that was closed may still have to wait for a dialog, where nobody sees it.
    pub fn stays_open(&self) -> bool {
        self.is_open() && !self.0.closing.get()
    }

    /// Delivers a message to the view, now or as soon as it finishes what it is doing.
    pub fn send(&self, m: V::Msg) {
        self.0.push(Item::Msg(m));
    }

    /// Draws again: something that the view reads from outside changed.
    pub fn refresh(&self) {
        if let Ok(mut st) = self.0.state.try_borrow_mut() {
            st.dirty = true;
        }
        self.0.redraw();
    }

    /// Reads from the view. Returns nothing when the view is in the middle of an update.
    pub fn peek<R>(&self, f: impl FnOnce(&V) -> R) -> Option<R> {
        self.0.state.try_borrow().ok().map(|s| f(&s.view))
    }

    /// Runs `f` after the window is gone.
    pub fn on_closed(&self, f: impl FnOnce() + 'static) {
        *self.0.on_closed.borrow_mut() = Some(Box::new(f));
    }

    /// Position the window had when it closed, in pixels, and if it was maximized.
    pub fn last_place(&self) -> Option<(RECT, bool)> {
        self.0.last_place.get()
    }

    pub fn close(&self) {
        self.0.closing.set(true);
        self.0.finish();
    }

    /// Restores and activates the window.
    pub fn bring_to_front(&self) {
        let h = self.hwnd();
        unsafe {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            } else {
                let _ = ShowWindow(h, SW_SHOW);
            }
        }
        // A menu of Windows may be over a capture. The window that saves the picture stays, with its own keyboard.
        match self.0.frame {
            Frame::Screen(_) if unsafe { GetLastActivePopup(h) } == h => climb(h, Why::Opened),
            Frame::Screen(_) => {}
            _ => force_foreground(h),
        }
    }
}

thread_local! {
    /// Windows with a dialog of Windows over them, the last one on top, and whether that dialog is over. It only gives the
    /// control back after the ones that opened later.
    static UNDER_DIALOGS: RefCell<Vec<(HWND, bool)>> = const { RefCell::new(Vec::new()) };
    static ENDING: Cell<bool> = const { Cell::new(false) };
}

/// Ends the messages of the program. The dialog that chooses a folder takes this for itself, so each one that ends says it
/// again to whoever was waiting for it.
pub fn quit() {
    ENDING.set(true);
    unsafe { PostQuitMessage(0) }
}

pub fn is_ending() -> bool {
    ENDING.get()
}

/// Runs what opens a dialog of Windows over this window. Until it is over the window hears nothing from the person and does
/// not go away: Windows ends the program when a dialog that is still opening loses the window that it belongs to.
pub fn under_a_dialog<R>(owner: HWND, run: impl FnOnce() -> R) -> R {
    struct Over;
    impl Drop for Over {
        fn drop(&mut self) {
            UNDER_DIALOGS.with_borrow_mut(Vec::pop);
            if is_ending() {
                quit();
            }
        }
    }
    UNDER_DIALOGS.with_borrow_mut(|all| all.push((owner, false)));
    let _over = Over;
    run()
}

fn is_under_a_dialog(h: HWND) -> bool {
    UNDER_DIALOGS.with_borrow(|all| all.contains(&(h, false)))
}

/// Whoever opened a dialog over this window has not got its answer yet.
fn waits_for_a_dialog(h: HWND) -> bool {
    UNDER_DIALOGS.with_borrow(|all| all.iter().any(|d| d.0 == h))
}

/// Windows gives a window back to the person as soon as its dialog ends.
fn dialog_ended(h: HWND) {
    UNDER_DIALOGS.with_borrow_mut(|all| {
        if let Some(d) = all.iter_mut().rev().find(|d| **d == (h, false)) {
            d.1 = true;
        }
    });
}

/// Windows only lets the foreground process change the foreground window. An application started by a shortcut key or by
/// the tray has the right to do it, but it can be lost when the work took long; sending an Alt key gives it back.
pub fn force_foreground(h: HWND) {
    if SHY.get() {
        return;
    }
    unsafe {
        if SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h {
            return;
        }
        press(VK_MENU, 0);
        let _ = SetForegroundWindow(h);
        let _ = SetFocus(Some(h));
    }
}

/// What is in front of everything, with the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Front {
    Mine,
    /// Somebody sees it and uses it: the window that saves the picture, a program that stays on top, or one on a monitor
    /// that the capture does not cover.
    Above,
    /// A window is taking it now, and Windows waits for its program to answer.
    Nobody,
    /// A menu of Windows that nobody can take the keyboard from.
    Menu,
    /// The same menu after it closed: Windows sometimes leaves the keyboard with it, above all when somebody is typing.
    Ghost,
    Other,
}

/// Why a capture asks for the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    /// It has just opened, or the person pressed the shortcut again. A menu that was open is already in the picture.
    Opened = 1,
    /// Something came to the front.
    Lost = 2,
}

/// What a capture does to have the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Done,
    /// Asks for it, and looks again in a moment.
    Ask,
    /// Waits for somebody else to finish.
    Rest,
    /// Looks again in a moment, because what came to the front may still be on its way to the top.
    Look,
    /// Closes the menu. It stays in the picture, which was taken before.
    Close,
    /// Clicks on the capture, which is the only way to take the keyboard from a menu that is no longer there.
    Click,
}

/// What a capture that asks for the keyboard knows from one look to the next.
struct Climb {
    why: Why,
    /// What Windows answered the last time that the capture asked.
    given: bool,
    /// When it began to ask.
    start: Instant,
    /// When it closed a menu.
    closed: Option<Instant>,
    /// What was in front, since when, or since the last time that somebody saw that menu open.
    front: HWND,
    since: Instant,
    seen: bool,
}

impl Climb {
    fn new(why: Why, given: bool, now: Instant) -> Climb {
        Climb { why, given, start: now, closed: None, front: HWND::default(), since: now, seen: false }
    }

    /// Something else happened since the last look.
    fn hear(&mut self, why: Why, now: Instant) {
        match why {
            Why::Opened => *self = Climb::new(why, false, now),
            Why::Lost => self.given = false,
        }
    }

    /// Decides what to do about the window in front.
    fn look(&mut self, window: HWND, front: Front, keys_down: bool, now: Instant) -> Step {
        // A menu that was still opening takes the keyboard back.
        const OPENING: Duration = Duration::from_millis(500);
        // The slowest one takes a quarter of a second to go away.
        const CLOSING: Duration = Duration::from_millis(400);
        // A window that stays on top goes up there a moment after it opens. And a menu begins hidden, like one that closed.
        const RISING: Duration = Duration::from_millis(300);
        const SHOWING: Duration = Duration::from_millis(1000);
        const LIMIT: Duration = Duration::from_secs(3);
        if front == Front::Menu || window != self.front {
            (self.front, self.since, self.seen) = (window, now, front == Front::Menu);
        }
        let (lost, open, here) = (self.why == Why::Lost, now - self.start, now - self.since);
        let step = match front {
            // The person opened it now, to use it.
            Front::Menu | Front::Above if lost => Step::Rest,
            // Or is opening it. A menu that somebody saw may be about to become another one.
            Front::Ghost | Front::Nobody if lost && here < if self.seen { CLOSING } else { SHOWING } => Step::Look,
            Front::Other if lost && here < RISING => Step::Look,
            // It can still lose the keyboard to whoever is taking it.
            Front::Nobody if lost && open > LIMIT => Step::Rest,
            _ if open > LIMIT => Step::Done,
            Front::Mine if open > OPENING => Step::Done,
            _ if self.closed.is_some_and(|t| now - t <= CLOSING) => Step::Ask,
            Front::Ghost => Step::Click,
            // With the keys of the shortcut still down, Esc is something else: Ctrl+Shift+Esc opens the Task Manager.
            Front::Menu if !keys_down => Step::Close,
            _ => Step::Ask,
        };
        match step {
            Step::Rest => self.start = now,
            Step::Close | Step::Click => self.closed = Some(now),
            _ => {}
        }
        step
    }
}

/// Start, the search, the notifications, the quick settings, the task view, and the menu of Win+X in Windows 10. They stay
/// over every window, topmost ones too, and Windows gives their keyboard to nobody.
fn is_system_menu(class: &str) -> bool {
    matches!(
        class,
        "Windows.UI.Core.CoreWindow" | "ControlCenterWindow" | "XamlExplorerHostIslandWindow" | "LauncherTipWnd"
    )
}

/// Who has the keyboard. `given` is what Windows answered the last time that the capture asked for it.
fn who(front: HWND, capture: HWND, given: bool) -> Front {
    match front {
        w if w == capture || (w.is_invalid() && given) => Front::Mine,
        w if w.is_invalid() => Front::Nobody,
        w if is_system_menu(&class_of(w)) && is_hidden(w) => Front::Ghost,
        w if is_system_menu(&class_of(w)) => Front::Menu,
        w if is_over(w, capture) || is_apart(w, capture) => Front::Above,
        _ => Front::Other,
    }
}

/// On a monitor that the capture does not cover, which happens when all of them together are more than a picture can hold.
fn is_apart(h: HWND, capture: HWND) -> bool {
    let mut monitor = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let mut covered = RECT::default();
    unsafe {
        GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONULL), &mut monitor).as_bool()
            && GetWindowRect(capture, &mut covered).is_ok()
            && !IntersectRect(&mut RECT::default(), &monitor.rcMonitor, &covered).as_bool()
    }
}

/// Windows gives the keyboard to whoever had the last input. Moving the mouse to where it is counts, and nobody sees it.
fn ask(h: HWND) -> bool {
    unsafe {
        if SetForegroundWindow(h).as_bool() {
            return true;
        }
        SendInput(&[INPUT { r#type: INPUT_MOUSE, ..Default::default() }], size_of::<INPUT>() as i32);
        SetForegroundWindow(h).as_bool()
    }
}

/// The capture that is asking for the keyboard. One thread is enough, however many times something comes to the front.
static ASKING: AtomicUsize = AtomicUsize::new(0);
/// Another reason to ask, for the thread that is already asking.
static AGAIN: AtomicU8 = AtomicU8::new(0);

fn another_reason() -> Option<Why> {
    match AGAIN.swap(0, Ordering::Relaxed) {
        1 => Some(Why::Opened),
        2 => Some(Why::Lost),
        _ => None,
    }
}

/// Takes the keyboard to a capture, closing the menu of Windows that has it. It does not wait for the window: the first
/// drawing can take a second, and what somebody types meanwhile gives another program the right to stay in front.
fn climb(h: HWND, why: Why) {
    let window = h.0 as usize;
    if SHY.get() {
        return;
    }
    if ASKING.swap(window, Ordering::Relaxed) == window {
        return AGAIN.store(why as u8, Ordering::Relaxed);
    }
    AGAIN.store(0, Ordering::Relaxed);
    let given = why == Why::Opened && ask(h);
    let asking = std::thread::Builder::new().name("atlas-front".into()).stack_size(256 << 10).spawn(move || {
        insist(HWND(window as _), why, given);
        let _ = ASKING.compare_exchange(window, 0, Ordering::Relaxed, Ordering::Relaxed);
    });
    if asking.is_err() {
        ASKING.store(0, Ordering::Relaxed);
    }
}

fn insist(h: HWND, why: Why, given: bool) {
    const REST: Duration = Duration::from_millis(100);
    if why == Why::Lost {
        // Whatever is coming to the front needs a moment to be there.
        std::thread::sleep(REST);
    }
    let mut climb = Climb::new(why, given, Instant::now());
    while unsafe { IsWindow(Some(h)) }.as_bool() {
        if let Some(why) = another_reason() {
            climb.hear(why, Instant::now());
        }
        let window = unsafe { GetForegroundWindow() };
        let who = who(window, h, climb.given);
        let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
        let keys_down = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN].into_iter().any(down);
        let step = climb.look(window, who, keys_down, Instant::now());
        match step {
            Step::Done => return,
            Step::Close => press(VK_ESCAPE, OURS),
            Step::Click => click(h),
            Step::Rest | Step::Look | Step::Ask => {}
        }
        if who != Front::Mine && !matches!(step, Step::Rest | Step::Look) {
            // With a window of its own open, such as the one that saves, the keyboard is for that one.
            climb.given = ask(unsafe { GetLastActivePopup(h) });
        }
        std::thread::sleep(if step == Step::Rest { REST } else { Duration::from_millis(15) });
    }
}

/// Marks what a capture does to have the keyboard. When it arrives at a window of this program, nobody pressed it.
const OURS: usize = 0x0A71_AE5C;

/// Clicks on the window where the pointer already is, with a button that does nothing.
fn click(h: HWND) {
    let mut at = POINT::default();
    if unsafe { GetCursorPos(&mut at) }.is_err() || unsafe { WindowFromPoint(at) } != h {
        return;
    }
    let button = |flags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT { dwFlags: flags, mouseData: XBUTTON2 as u32, dwExtraInfo: OURS, ..Default::default() },
        },
    };
    unsafe {
        SendInput(&[button(MOUSEEVENTF_XDOWN), button(MOUSEEVENTF_XUP)], size_of::<INPUT>() as i32);
    }
}

fn press(vk: VIRTUAL_KEY, extra: usize) {
    let key = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: flags, dwExtraInfo: extra, ..Default::default() } },
    };
    unsafe {
        SendInput(&[key(Default::default()), key(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
    }
}

extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_NCCREATE {
            let cs = &*(lp.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(h, GWLP_USERDATA, cs.lpCreateParams as isize);
            let p = &*(cs.lpCreateParams as *const Rc<dyn Proc>);
            // The handle is needed by the messages that follow, before CreateWindowEx returns.
            p.clone().message(WM_NCCREATE, WPARAM(h.0 as usize), lp);
            return DefWindowProcW(h, msg, wp, lp);
        }
        let p = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut Rc<dyn Proc>;
        if p.is_null() {
            return DefWindowProcW(h, msg, wp, lp);
        }
        let host = (*p).clone();
        let r = host.message(msg, wp, lp);
        if msg == WM_NCDESTROY {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            drop(Box::from_raw(p));
            return DefWindowProcW(h, msg, wp, lp);
        }
        r.unwrap_or_else(|| DefWindowProcW(h, msg, wp, lp))
    }
}

const WAKE: usize = 0xA71A;
/// Timer of a window that has to go, and waits for the dialog of Windows that is over it.
const LEAVING: usize = 0xA71B;
/// There is something in the queue that came from outside.
const WM_DRAIN: u32 = WM_USER + 0x51;

impl<V: View> Inner<V> {
    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64() + 1.0
    }

    fn info(&self) -> Info {
        let h = self.hwnd.get();
        Info {
            size: self.size(),
            scale: self.scale.get(),
            mica: self.mica.get(),
            maximized: unsafe { IsZoomed(h).as_bool() },
            active: self.active.get(),
        }
    }

    fn client(&self) -> (u32, u32) {
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd.get(), &mut r);
        }
        ((r.right - r.left).max(1) as u32, (r.bottom - r.top).max(1) as u32)
    }

    fn size(&self) -> Size {
        let (w, h) = self.client();
        let k = self.scale.get();
        Size { w: w as f32 / k, h: h as f32 / k }
    }

    fn redraw(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd.get()), None, false);
        }
    }

    fn dip(&self, x: i32, y: i32) -> Point {
        let k = self.scale.get();
        pt(x as f32 / k, y as f32 / k)
    }

    /// Queues an item and handles everything pending, unless something is being handled right now.
    fn push(self: &Rc<Self>, item: Item<V::Msg>) {
        self.queue.borrow_mut().push_back(item);
        self.drain();
    }

    fn drain(self: &Rc<Self>) {
        if self.busy.get() {
            return;
        }
        loop {
            let Some(item) = self.queue.borrow_mut().pop_front() else { break };
            if item.is_from_the_person() && is_under_a_dialog(self.hwnd.get()) {
                continue;
            }
            self.busy.set(true);
            let fx = self.handle(item);
            self.busy.set(false);
            for f in fx {
                self.effect(f);
            }
            if self.hwnd.get().is_invalid() {
                set_recording(false);
                return;
            }
        }
        if let Ok(st) = self.state.try_borrow() {
            let on = st.ui.is_recording_hotkey() && self.active.get();
            drop(st);
            set_recording(on);
        }
        self.finish();
    }

    fn finish(self: &Rc<Self>) {
        let h = self.hwnd.get();
        if self.closing.get() && !self.busy.get() && !h.is_invalid() {
            unsafe {
                if waits_for_a_dialog(h) {
                    // One that is still opening is not there to hear it.
                    let dialog = GetLastActivePopup(h);
                    if dialog != h {
                        let _ = PostMessageW(Some(dialog), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                    if !is_under_a_dialog(h) {
                        let _ = ShowWindow(h, SW_HIDE);
                    }
                    SetTimer(Some(h), LEAVING, 100, None);
                    return;
                }
                let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
                if GetWindowPlacement(h, &mut p).is_ok() {
                    // Not the restored position of the placement, which ignores the taskbar: the real one.
                    let mut r = p.rcNormalPosition;
                    if p.showCmd == SW_SHOWNORMAL.0 as u32 {
                        let _ = GetWindowRect(h, &mut r);
                    }
                    self.last_place.set(Some((r, p.showCmd == SW_SHOWMAXIMIZED.0 as u32)));
                }
                let _ = DestroyWindow(h);
            }
        }
    }

    fn handle(&self, item: Item<V::Msg>) -> Vec<Effect> {
        let mut st = self.state.borrow_mut();
        let st = &mut *st;
        let mut host = Host::new(self.hwnd.get(), self.size(), self.scale.get());
        let mut apply = |st: &mut State<V>, out: Output<V::Msg>| {
            if !out.msgs.is_empty() {
                st.dirty = true;
            }
            for m in out.msgs {
                st.view.update(m, &mut host);
            }
            out.handled
        };
        match item {
            Item::Msg(m) => {
                st.dirty = true;
                st.view.update(m, &mut host);
            }
            Item::Pointer(kind, pos, mods) => {
                let out = st.ui.pointer(kind, pos, mods);
                apply(st, out);
            }
            Item::Key(chord, repeat) => {
                let out = st.ui.key(chord, &mut SystemClipboard(self.hwnd.get()));
                if !apply(st, out) && st.view.event(Event::Key { chord, repeat }, &mut host) {
                    st.dirty = true;
                }
            }
            Item::Char(s) => {
                let out = st.ui.char(&s);
                if !apply(st, out) && st.view.event(Event::Text(s), &mut host) {
                    st.dirty = true;
                }
            }
            Item::Ask(id, act) => {
                let out = match act {
                    uia::Act::Invoke => st.ui.invoke(id),
                    uia::Act::Number(v) => st.ui.set_number(id, v),
                    uia::Act::Text(s) => st.ui.set_text(id, &s),
                    uia::Act::Focus => {
                        st.ui.set_focus(Some(id), true);
                        st.ui.reveal(id);
                        Default::default()
                    }
                    uia::Act::Reveal => {
                        st.ui.reveal(id);
                        Default::default()
                    }
                };
                apply(st, out);
                st.dirty = true;
            }
            Item::Event(ev) => {
                let close = ev == Event::Close;
                if ev == Event::CaptureLost {
                    st.ui.let_go();
                    self.tracking.set(false);
                }
                if matches!(ev, Event::SystemLook) {
                    st.ui.set_reduced_motion(!animations_enabled());
                }
                let used = st.view.event(ev, &mut host);
                st.dirty = true;
                if close && !used {
                    host.close();
                }
            }
        }
        self.redraw();
        host.fx
    }

    fn effect(self: &Rc<Self>, f: Effect) {
        let h = self.hwnd.get();
        match f {
            Effect::Close => self.closing.set(true),
            Effect::Timer(t, ms) => unsafe {
                SetTimer(Some(h), t as usize, ms, None);
            },
            Effect::KillTimer(t) => unsafe {
                let _ = KillTimer(Some(h), t as usize);
            },
            Effect::Focus(id) => {
                self.render();
                self.state.borrow_mut().ui.set_focus(id, false);
                self.redraw();
            }
            Effect::SelectAll(id) => self.state.borrow_mut().ui.select_all(id),
            Effect::ScrollTop(id) => self.state.borrow_mut().ui.scroll_to_top(id),
            Effect::Reveal(id) => {
                self.render();
                self.state.borrow_mut().ui.reveal(id);
                self.redraw();
            }
            Effect::Scale(s) => {
                self.fixed_scale.set(true);
                if self.scale.replace(s) != s {
                    self.state.borrow_mut().dirty = true;
                    self.redraw();
                }
            }
            Effect::Run(f) => f(h),
        }
    }

    // ---- Drawing -------------------------------------------------------------------------------------------------

    fn render(self: &Rc<Self>) {
        self.draw();
        if uia::somebody_listens() {
            self.tell();
        }
    }

    /// News for the assistive technologies, after the drawing that shows them.
    fn tell(self: &Rc<Self>) {
        use std::hash::{Hash, Hasher};
        let Ok(st) = self.state.try_borrow() else { return };
        let mut h = std::collections::hash_map::DefaultHasher::new();
        st.ui.reachable().for_each(|a| (a.id, &a.label).hash(&mut h));
        let now = (st.ui.focus(), h.finish());
        let messages: Vec<_> =
            st.ui.reachable().filter(|a| a.role == Role::Message).map(|a| (a.id, a.label.clone())).collect();
        drop(st);
        let before = self.told.replace(now);
        let known = self.read_out.replace(messages.clone());
        let me: Rc<dyn uia::Source> = self.clone();
        if now.1 != before.1 {
            uia::elements_changed(&me);
        }
        for m in messages.iter().filter(|m| !known.contains(m)) {
            uia::message_came(&me, m.0);
        }
        if let (Some(id), true) = (now.0, now.0 != before.0) {
            uia::focus_moved(&me, id);
        }
    }

    /// Draws again after a failure, with another device: at once the first time, and then without keeping the processor busy
    /// until the video card is back.
    fn try_again(&self, st: &mut State<V>) {
        if let Some(s) = st.surface.take() {
            s.canvas.gfx.mark_lost();
        }
        st.ui.gfx.mark_lost();
        let n = self.failures.get();
        self.failures.set(n + 1);
        if n == 0 {
            return self.redraw();
        }
        unsafe {
            SetTimer(Some(self.hwnd.get()), WAKE, 200 * n.min(10), None);
        }
    }

    fn draw(&self) {
        let h = self.hwnd.get();
        if h.is_invalid() || unsafe { IsIconic(h).as_bool() } {
            return;
        }
        let Ok(mut st) = self.state.try_borrow_mut() else {
            self.redraw();
            return;
        };
        let st = &mut *st;
        if st.surface.as_ref().is_some_and(|s| s.canvas.gfx.is_lost()) {
            st.surface = None;
        }
        let (w, hh) = self.client();
        if st.surface.is_none() {
            match gfx().and_then(|g| {
                st.ui.gfx = g.clone();
                self.create_surface(&g, w, hh)
            }) {
                Ok(s) => st.surface = Some(s),
                Err(_) => return self.try_again(st),
            }
            st.dirty = true;
        }
        if st.dirty {
            st.dirty = false;
            st.ui.theme = st.view.theme();
            self.apply_theme(st);
            let root = st.view.view(&self.info());
            st.ui.set_root(root);
        }
        let s = st.surface.as_mut().unwrap();
        let ok = s.prepare(w, hh).and_then(|t| {
            let (ui, sz, now, scale) = (&mut st.ui, self.size(), self.now(), self.scale.get());
            let clear = if matches!(self.frame, Frame::Screen(_)) { Color::BLACK } else { Color::TRANSPARENT };
            s.canvas.draw(&t, scale, clear, |p| ui.paint(p, sz, now))?;
            unsafe { s.swap.Present(1, DXGI_PRESENT(0)).ok() }
        });
        if ok.is_err() {
            return self.try_again(st);
        }
        self.failures.set(0);
        if st.ui.animating() {
            self.redraw();
        } else if let Some(s) = st.ui.wake() {
            unsafe {
                SetTimer(Some(h), WAKE, (s * 1000.0).ceil().max(10.0) as u32, None);
            }
        }
    }

    fn create_surface(&self, g: &Rc<Gfx>, w: u32, h: u32) -> Result<Surface> {
        let hwnd = self.hwnd.get();
        let canvas = Canvas::new(g)?;
        if matches!(self.frame, Frame::Screen(_)) {
            let swap = window_swap_chain(g, hwnd, w, h)?;
            return Ok(Surface { canvas, swap, target: None, size: (w, h), _composition: None });
        }
        let swap = composition_swap_chain(g, w, h, false)?;
        unsafe {
            let dxgi: IDXGIDevice = g.d3d.cast()?;
            let dev: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
            let target = dev.CreateTargetForHwnd(hwnd, true)?;
            let visual = dev.CreateVisual()?;
            visual.SetContent(&swap)?;
            target.SetRoot(&visual)?;
            dev.Commit()?;
            Ok(Surface { canvas, swap, target: None, size: (w, h), _composition: Some((dev, target, visual)) })
        }
    }

    fn apply_theme(&self, st: &mut State<V>) {
        let dark = st.ui.theme.dark;
        if st.dark != Some(dark) {
            st.dark = Some(dark);
            let v = windows::core::BOOL(dark as i32);
            unsafe {
                let _ = DwmSetWindowAttribute(self.hwnd.get(), DWMWA_USE_IMMERSIVE_DARK_MODE, &v as *const _ as _, 4);
            }
        }
    }

    // ---- Messages ------------------------------------------------------------------------------------------------

    fn hit_test(&self, lp: LPARAM) -> Option<LRESULT> {
        let h = self.hwnd.get();
        let r = |v: u32| Some(LRESULT(v as isize));
        if matches!(self.frame, Frame::Popup { .. } | Frame::Screen(_)) {
            return None;
        }
        unsafe {
            let hit = DefWindowProcW(h, WM_NCHITTEST, WPARAM(0), lp);
            if hit.0 as u32 != HTCLIENT {
                return Some(hit);
            }
            let mut p = POINT { x: lo(lp.0), y: hi(lp.0) };
            let _ = ScreenToClient(h, &mut p);
            let q = self.dip(p.x, p.y);
            if self.frame == Frame::Standard && !IsZoomed(h).as_bool() && q.y < 5.0 {
                let w = self.size().w;
                return r(if q.x < 10.0 {
                    HTTOPLEFT
                } else if q.x > w - 10.0 {
                    HTTOPRIGHT
                } else {
                    HTTOP
                });
            }
            let Ok(st) = self.state.try_borrow() else { return r(HTCLIENT) };
            if st.ui.rect_of(id("window-maximize")).is_some_and(|b| b.contains(q)) {
                return r(HTMAXBUTTON);
            }
            r(if st.ui.is_caption(q) { HTCAPTION } else { HTCLIENT })
        }
    }

    fn pointer_message(self: &Rc<Self>, kind: PointerKind, lp: LPARAM, screen: bool) {
        let mut p = POINT { x: lo(lp.0), y: hi(lp.0) };
        if screen {
            unsafe {
                let _ = ScreenToClient(self.hwnd.get(), &mut p);
            }
        }
        self.push(Item::Pointer(kind, self.dip(p.x, p.y), modifiers()));
    }

    fn set_cursor(&self) {
        let Ok(st) = self.state.try_borrow() else { return };
        let c = match st.ui.cursor() {
            Cursor::Arrow => IDC_ARROW,
            Cursor::Hand => IDC_HAND,
            Cursor::Text => IDC_IBEAM,
            Cursor::Cross => IDC_CROSS,
            Cursor::Move => IDC_SIZEALL,
            Cursor::SizeWE => IDC_SIZEWE,
            Cursor::SizeNS => IDC_SIZENS,
            Cursor::SizeNWSE => IDC_SIZENWSE,
            Cursor::SizeNESW => IDC_SIZENESW,
            Cursor::No => IDC_NO,
            Cursor::Hidden => {
                unsafe { SetCursor(None) };
                return;
            }
        };
        unsafe {
            SetCursor(LoadCursorW(None, c).ok());
        }
    }

    fn track_leave(&self, flags: TRACKMOUSEEVENT_FLAGS) {
        if !self.tracking.replace(true) {
            let mut t = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE | flags,
                hwndTrack: self.hwnd.get(),
                dwHoverTime: 0,
            };
            unsafe {
                let _ = TrackMouseEvent(&mut t);
            }
        }
    }
}

impl Surface {
    /// Back buffer as a drawing target, resized to the window.
    fn prepare(&mut self, w: u32, h: u32) -> Result<ID2D1Bitmap1> {
        unsafe {
            if self.size != (w, h) {
                self.target = None;
                self.canvas.dc.SetTarget(None);
                self.swap.ResizeBuffers(0, w, h, Default::default(), DXGI_SWAP_CHAIN_FLAG(0))?;
                self.size = (w, h);
            }
            if self.target.is_none() {
                let back: IDXGISurface = self.swap.GetBuffer(0)?;
                let alpha =
                    if self._composition.is_some() { D2D1_ALPHA_MODE_PREMULTIPLIED } else { D2D1_ALPHA_MODE_IGNORE };
                let props = bitmap_props(D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, alpha);
                self.target = Some(self.canvas.dc.CreateBitmapFromDxgiSurface(&back, Some(&props))?);
            }
            Ok(self.target.clone().unwrap())
        }
    }
}

impl<V: View> Proc for Inner<V> {
    fn message(self: Rc<Self>, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let h = self.hwnd.get();
        let done = Some(LRESULT(0));
        unsafe {
            match msg {
                WM_NCCREATE => {
                    self.born.set(true);
                    self.hwnd.set(HWND(wp.0 as _));
                    None
                }
                WM_NCCALCSIZE if wp.0 != 0 && matches!(self.frame, Frame::Standard | Frame::Dialog) => {
                    let p = &mut *(lp.0 as *mut NCCALCSIZE_PARAMS);
                    let top = p.rgrc[0].top;
                    DefWindowProcW(h, msg, wp, lp);
                    p.rgrc[0].top = top;
                    if IsZoomed(h).as_bool() {
                        let dpi = GetDpiForWindow(h);
                        p.rgrc[0].top += GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi)
                            + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                    }
                    done
                }
                WM_NCHITTEST => self.hit_test(lp),
                WM_GETMINMAXINFO => {
                    let k = self.scale.get();
                    let m = &mut *(lp.0 as *mut MINMAXINFO);
                    if self.frame == Frame::Standard {
                        m.ptMinTrackSize = POINT { x: (self.min_size.w * k) as i32, y: (self.min_size.h * k) as i32 };
                    }
                    None
                }
                // Alt alone would activate a menu that does not exist and swallow the next key.
                WM_SYSCOMMAND if (wp.0 & 0xFFF0) as u32 == SC_KEYMENU && lp.0 == 0 => done,
                WM_ERASEBKGND => Some(LRESULT(1)),
                WM_PAINT => {
                    let _ = ValidateRect(Some(h), None);
                    self.render();
                    done
                }
                WM_SIZE => {
                    if wp.0 as u32 != SIZE_MINIMIZED {
                        if let Ok(mut st) = self.state.try_borrow_mut() {
                            st.dirty = true;
                        }
                        if self.shown.get() {
                            self.render();
                            self.push(Item::Event(Event::Resized));
                        }
                    }
                    done
                }
                WM_DPICHANGED => {
                    if !self.fixed_scale.get() && !matches!(self.frame, Frame::Screen(_)) {
                        self.scale.set((wp.0 & 0xFFFF) as f32 / 96.0);
                        let r = &*(lp.0 as *const RECT);
                        let flags = SWP_NOZORDER | SWP_NOACTIVATE;
                        let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, flags);
                        if let Ok(mut st) = self.state.try_borrow_mut() {
                            st.dirty = true;
                        }
                        self.redraw();
                    }
                    done
                }
                WM_SETCURSOR if (lp.0 & 0xFFFF) as u32 == HTCLIENT || (lp.0 & 0xFFFF) as u32 == HTMAXBUTTON => {
                    self.set_cursor();
                    Some(LRESULT(1))
                }
                WM_MOUSEMOVE => {
                    self.track_leave(Default::default());
                    self.pointer_message(PointerKind::Move, lp, false);
                    self.set_cursor();
                    done
                }
                WM_NCMOUSEMOVE if wp.0 as u32 == HTMAXBUTTON => {
                    self.track_leave(TME_NONCLIENT);
                    self.pointer_message(PointerKind::Move, lp, true);
                    done
                }
                WM_MOUSELEAVE | WM_NCMOUSELEAVE => {
                    self.tracking.set(false);
                    self.nc_down.set(false);
                    self.push(Item::Pointer(PointerKind::Leave, pt(-1.0, -1.0), Mods::NONE));
                    None
                }
                WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if wp.0 as u32 == HTMAXBUTTON => {
                    self.nc_down.set(true);
                    self.pointer_message(PointerKind::Down(Button::Left), lp, true);
                    done
                }
                WM_NCLBUTTONUP if wp.0 as u32 == HTMAXBUTTON => {
                    if self.nc_down.replace(false) {
                        self.pointer_message(PointerKind::Up(Button::Left), lp, true);
                    }
                    done
                }
                WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_LBUTTONDBLCLK => {
                    SetCapture(h);
                    let kind = match msg {
                        WM_LBUTTONDOWN => PointerKind::Down(Button::Left),
                        WM_RBUTTONDOWN => PointerKind::Down(Button::Right),
                        WM_MBUTTONDOWN => PointerKind::Down(Button::Middle),
                        _ => PointerKind::Double,
                    };
                    self.pointer_message(kind, lp, false);
                    done
                }
                WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP => {
                    let kind = PointerKind::Up(match msg {
                        WM_LBUTTONUP => Button::Left,
                        WM_RBUTTONUP => Button::Right,
                        _ => Button::Middle,
                    });
                    self.pointer_message(kind, lp, false);
                    if !self.hwnd.get().is_invalid() && wp.0 & 0x13 == 0 {
                        let _ = ReleaseCapture();
                        // A drag that ended outside: Windows says that the pointer left only to who does not have it.
                        let (w, hh) = self.client();
                        let (x, y) = (lo(lp.0), hi(lp.0));
                        if x < 0 || y < 0 || x >= w as i32 || y >= hh as i32 {
                            self.push(Item::Pointer(PointerKind::Leave, pt(-1.0, -1.0), Mods::NONE));
                        }
                    }
                    done
                }
                WM_CAPTURECHANGED => {
                    if HWND(lp.0 as _) != h && GetKeyState(VK_LBUTTON.0 as i32) < 0 {
                        self.push(Item::Event(Event::CaptureLost));
                    }
                    done
                }
                WM_MOUSEWHEEL => {
                    self.pointer_message(PointerKind::Wheel(hi(wp.0 as isize) as f32 / 120.0), lp, true);
                    done
                }
                WM_KEYDOWN | WM_KEYUP | WM_XBUTTONDOWN | WM_XBUTTONUP if GetMessageExtraInfo().0 as usize == OURS => {
                    done
                }
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    let vk = wp.0 as u16;
                    let modifier_only = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN].iter().any(|k| k.0 == vk);
                    // Alt+F4 and Alt+Space keep their system meaning.
                    if msg == WM_SYSKEYDOWN && (vk == VK_F4.0 || vk == VK_SPACE.0) {
                        return None;
                    }
                    if modifier_only || vk == VK_PROCESSKEY.0 {
                        return None;
                    }
                    self.push(Item::Key(Chord { vk, mods: modifiers() }, lp.0 & (1 << 30) != 0));
                    if msg == WM_SYSKEYDOWN { None } else { done }
                }
                WM_KEYUP | WM_SYSKEYUP => {
                    // Windows only tells applications that Print Screen went up.
                    if wp.0 as u16 == VK_SNAPSHOT.0 && RECORDING.get() {
                        self.push(Item::Key(Chord { vk: VK_SNAPSHOT.0, mods: modifiers() }, false));
                    }
                    self.push(Item::Event(Event::KeyUp(wp.0 as u16)));
                    None
                }
                WM_CHAR => {
                    let u = wp.0 as u16;
                    let units: Vec<u16> = match u {
                        0xD800..=0xDBFF => {
                            self.surrogate.set(u);
                            return done;
                        }
                        0xDC00..=0xDFFF => vec![self.surrogate.replace(0), u],
                        _ => vec![u],
                    };
                    let s = String::from_utf16_lossy(&units);
                    if s.chars().all(|c| !c.is_control()) {
                        self.push(Item::Char(s));
                    }
                    done
                }
                WM_IME_STARTCOMPOSITION => {
                    if let Ok(st) = self.state.try_borrow()
                        && let Some(c) = st.ui.caret_rect().or_else(|| st.view.caret())
                    {
                        let k = self.scale.get();
                        let imc = ImmGetContext(h);
                        let form = COMPOSITIONFORM {
                            dwStyle: CFS_POINT,
                            ptCurrentPos: POINT { x: (c.x * k) as i32, y: (c.y * k) as i32 },
                            ..Default::default()
                        };
                        let _ = ImmSetCompositionWindow(imc, &form);
                        let _ = ImmReleaseContext(h, imc);
                    }
                    None
                }
                WM_ENABLE if wp.0 != 0 => {
                    dialog_ended(h);
                    None
                }
                WM_ACTIVATE => {
                    let on = (wp.0 & 0xFFFF) as u32 != WA_INACTIVE;
                    self.active.set(on);
                    if self.shown.get() {
                        self.push(Item::Event(Event::Active(on)));
                    }
                    // The capture is still over everything, and what somebody types would go to a window that nobody sees.
                    if !on && matches!(self.frame, Frame::Screen(_)) && !self.closing.get() {
                        climb(h, Why::Lost);
                    }
                    None
                }
                WM_MOUSEACTIVATE if self.frame == (Frame::Popup { activate: false }) => {
                    Some(LRESULT(MA_NOACTIVATE as isize))
                }
                WM_TIMER => {
                    if wp.0 == WAKE {
                        let _ = KillTimer(Some(h), WAKE);
                        self.redraw();
                    } else if wp.0 == LEAVING {
                        let _ = KillTimer(Some(h), LEAVING);
                        self.finish();
                    } else {
                        self.push(Item::Event(Event::Timer(wp.0 as u32)));
                    }
                    done
                }
                WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => {
                    self.push(Item::Event(Event::SystemLook));
                    None
                }
                WM_DISPLAYCHANGE => {
                    self.redraw();
                    None
                }
                WM_DROPFILES => {
                    let drop = HDROP(wp.0 as _);
                    let n = DragQueryFileW(drop, u32::MAX, None);
                    let mut files = Vec::new();
                    for i in 0..n {
                        let mut buf = vec![0u16; DragQueryFileW(drop, i, None) as usize + 1];
                        let len = DragQueryFileW(drop, i, Some(&mut buf)) as usize;
                        files.push(PathBuf::from(String::from_utf16_lossy(&buf[..len])));
                    }
                    DragFinish(drop);
                    self.push(Item::Event(Event::Files(files)));
                    done
                }
                WM_CLOSE => {
                    self.push(Item::Event(Event::Close));
                    done
                }
                WM_DRAIN => {
                    self.drain();
                    done
                }
                WM_GETOBJECT => uia::answer(self.clone(), wp, lp),
                WM_NCDESTROY => {
                    uia::goodbye(h);
                    set_recording(false);
                    self.hwnd.set(HWND::default());
                    self.queue.borrow_mut().clear();
                    if let Ok(mut st) = self.state.try_borrow_mut() {
                        st.surface = None;
                    }
                    if let Some(f) = self.on_closed.borrow_mut().take() {
                        f();
                    }
                    done
                }
                _ => None,
            }
        }
    }
}

impl<V: View> uia::Source for Inner<V> {
    fn hwnd(&self) -> HWND {
        self.hwnd.get()
    }

    fn scale(&self) -> f32 {
        self.scale.get()
    }

    fn elements(&self) -> Vec<Id> {
        self.state.try_borrow().map_or(Vec::new(), |s| s.ui.reachable().map(|a| a.id).collect())
    }

    fn element(&self, id: Id) -> Option<Accessible> {
        self.state.try_borrow().ok()?.ui.accessible().iter().rev().find(|a| a.id == id).cloned()
    }

    fn focused(&self) -> Option<Id> {
        self.state.try_borrow().ok()?.ui.focus()
    }

    fn is_expanded(&self, id: Id) -> bool {
        self.state.try_borrow().is_ok_and(|s| s.ui.is_expanded(id))
    }

    fn act(&self, id: Id, a: uia::Act) {
        self.queue.borrow_mut().push_back(Item::Ask(id, a));
        // The answer goes first: what is asked may open a dialog and take long.
        unsafe {
            let _ = PostMessageW(Some(self.hwnd.get()), WM_DRAIN, WPARAM(0), LPARAM(0));
        }
    }
}

impl<V: View> Window<V> {
    /// Runs the default action of an element, as requested by an assistive technology.
    pub fn invoke(&self, id: Id) {
        self.0.push(Item::Ask(id, uia::Act::Invoke));
    }
}

/// Windows clipboard, text only.
pub struct SystemClipboard(pub HWND);

impl Clipboard for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        use windows::Win32::System::DataExchange::*;
        use windows::Win32::System::Memory::*;
        use windows::Win32::System::Ole::CF_UNICODETEXT;
        if SHY.get() {
            return None;
        }
        unsafe {
            OpenClipboard(Some(self.0)).ok()?;
            let r = (|| {
                let h = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
                let g = HGLOBAL(h.0);
                let p = GlobalLock(g) as *const u16;
                if p.is_null() {
                    return None;
                }
                let max = GlobalSize(g) / 2;
                let units = std::slice::from_raw_parts(p, max);
                let len = units.iter().position(|c| *c == 0).unwrap_or(max);
                let s = String::from_utf16_lossy(&units[..len]);
                let _ = GlobalUnlock(g);
                Some(s)
            })();
            let _ = CloseClipboard();
            r
        }
    }

    fn set(&mut self, text: &str) {
        use windows::Win32::System::DataExchange::*;
        use windows::Win32::System::Memory::*;
        use windows::Win32::System::Ole::CF_UNICODETEXT;
        let units: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        if SHY.get() {
            return;
        }
        unsafe {
            if OpenClipboard(Some(self.0)).is_err() {
                return;
            }
            let _ = EmptyClipboard();
            if let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2) {
                let p = GlobalLock(g) as *mut u16;
                if !p.is_null() {
                    std::ptr::copy_nonoverlapping(units.as_ptr(), p, units.len());
                    let _ = GlobalUnlock(g);
                    if SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(g.0))).is_err() {
                        let _ = GlobalFree(Some(g));
                    }
                }
            }
            let _ = CloseClipboard();
        }
    }
}

/// Moves the window with the pointer until the button is released, like a title bar does.
pub fn drag_window(h: HWND) {
    unsafe {
        let _ = ReleaseCapture();
        SendMessageW(h, WM_NCLBUTTONDOWN, Some(WPARAM(HTCAPTION as usize)), Some(LPARAM(0)));
    }
}

/// Changes the size (in DIP) around the center of the window.
pub fn resize_around_center(h: HWND, s: Size) {
    unsafe {
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        let k = GetDpiForWindow(h).max(96) as f32 / 96.0;
        let (w, t) = ((s.w * k).round() as i32, (s.h * k).round() as i32);
        let (x, y) = ((r.left + r.right - w) / 2, (r.top + r.bottom - t) / 2);
        let _ = SetWindowPos(h, None, x, y, w, t, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

pub fn set_topmost(h: HWND, on: bool) {
    unsafe {
        let after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
        let _ = SetWindowPos(h, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

pub fn minimize(h: HWND) {
    unsafe {
        let _ = ShowWindow(h, SW_MINIMIZE);
    }
}

pub fn toggle_maximize(h: HWND) {
    unsafe {
        let _ = ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// One look, by the time since it began to ask and since it closed a menu.
    fn step(why: Why, open: Duration, front: Front, keys_down: bool, closed: Option<Duration>, seen: bool) -> Step {
        let start = Instant::now();
        let now = start + open;
        let mut c = Climb { seen, closed: closed.map(|t| now - t), ..Climb::new(why, false, start) };
        c.look(NOBODY, front, keys_down, now)
    }

    #[test]
    fn a_menu_of_windows_closes_and_a_program_is_left_alone() {
        assert_eq!(step(Why::Opened, ms(20), Front::Menu, false, None, false), Step::Close);
        assert_eq!(step(Why::Opened, ms(20), Front::Other, false, None, false), Step::Ask);
        for menu in ["Windows.UI.Core.CoreWindow", "ControlCenterWindow"] {
            assert!(is_system_menu(menu), "{menu}");
        }
        for program in ["CabinetWClass", "Notepad", "#32770", "ApplicationFrameWindow", "Progman", ""] {
            assert!(!is_system_menu(program), "{program}");
        }
    }

    /// Ctrl+Shift+Esc opens the Task Manager, and Alt+Esc goes to another window.
    #[test]
    fn esc_waits_for_the_keys_of_the_shortcut_to_go_up() {
        assert_eq!(step(Why::Opened, ms(20), Front::Menu, true, None, false), Step::Ask);
    }

    #[test]
    fn a_menu_that_is_going_away_has_time_to_do_it() {
        assert_eq!(step(Why::Opened, ms(270), Front::Menu, false, Some(ms(250)), false), Step::Ask);
        assert_eq!(step(Why::Opened, ms(520), Front::Menu, false, Some(ms(500)), false), Step::Close);
    }

    /// Windows says that it has the keyboard, and what somebody types is lost. It does not hear Esc any more.
    #[test]
    fn a_menu_that_is_gone_does_not_keep_the_keyboard() {
        assert_eq!(step(Why::Opened, ms(270), Front::Ghost, false, Some(ms(250)), false), Step::Ask);
        assert_eq!(step(Why::Opened, ms(520), Front::Ghost, false, Some(ms(500)), false), Step::Click);
        assert_eq!(step(Why::Opened, ms(20), Front::Ghost, true, None, false), Step::Click, "it was there before");
        assert_eq!(step(Why::Lost, ms(420), Front::Ghost, false, None, true), Step::Click);
        assert_eq!(step(Why::Opened, ms(4000), Front::Ghost, false, Some(ms(500)), false), Step::Done);
    }

    #[test]
    fn a_menu_that_was_still_opening_does_not_keep_the_keyboard() {
        assert_eq!(step(Why::Opened, ms(20), Front::Mine, false, None, false), Step::Ask);
        assert_eq!(step(Why::Opened, ms(600), Front::Mine, false, None, false), Step::Done);
    }

    /// Nobody sees it, and Esc would go to it.
    #[test]
    fn a_program_that_opens_during_a_capture_does_not_keep_the_keyboard() {
        assert_eq!(step(Why::Lost, ms(400), Front::Other, false, None, false), Step::Ask);
        assert_eq!(step(Why::Lost, ms(4000), Front::Other, false, None, false), Step::Done);
    }

    /// The menus of Windows and the window that saves the picture. The capture has the keyboard again after them.
    #[test]
    fn what_the_person_opens_over_a_capture_stays() {
        for opened in [Front::Menu, Front::Above] {
            for time in [ms(20), ms(4000)] {
                assert_eq!(step(Why::Lost, time, opened, false, None, false), Step::Rest, "{opened:?}");
            }
        }
        assert_eq!(step(Why::Opened, ms(20), Front::Above, false, None, false), Step::Ask);
    }

    /// It can be the one that saves the picture.
    #[test]
    fn a_window_that_is_still_opening_is_left_alone() {
        assert_eq!(step(Why::Lost, ms(20), Front::Nobody, false, None, false), Step::Look);
        assert_eq!(step(Why::Opened, ms(20), Front::Nobody, false, None, false), Step::Ask);
    }

    /// A menu begins hidden, like one that has just closed. And a window goes to the top a moment after it opens.
    #[test]
    fn what_the_person_opens_over_a_capture_has_time_to_open() {
        assert_eq!(step(Why::Lost, ms(600), Front::Ghost, false, None, false), Step::Look);
        assert_eq!(step(Why::Lost, ms(1200), Front::Ghost, false, None, false), Step::Click, "nothing opened");
        assert_eq!(step(Why::Lost, ms(120), Front::Other, false, None, false), Step::Look);
    }

    const CAPTURE: HWND = HWND(0x7FFF_0001_u32 as _);
    const START: HWND = HWND(0x7FFF_0002_u32 as _);
    const NOTIFICATIONS: HWND = HWND(0x7FFF_0003_u32 as _);
    const NOBODY: HWND = HWND(std::ptr::null_mut());

    /// What a capture does at each moment, in milliseconds, with what it finds in front.
    fn follow(why: Why, looks: &[(u64, HWND, Front, Step)]) {
        let start = Instant::now();
        let mut c = Climb::new(why, false, start);
        for &(at, window, front, step) in looks {
            assert_eq!(c.look(window, front, false, start + ms(at)), step, "{front:?} at {at}");
        }
    }

    /// From Start to the notifications, without going back to the capture.
    #[test]
    fn a_second_menu_has_as_much_time_to_open_as_the_first() {
        follow(
            Why::Lost,
            &[
                (100, START, Front::Ghost, Step::Look),
                (300, START, Front::Menu, Step::Rest),
                (2000, NOTIFICATIONS, Front::Ghost, Step::Look),
                (2900, NOTIFICATIONS, Front::Ghost, Step::Look),
                (2950, NOTIFICATIONS, Front::Menu, Step::Rest),
            ],
        );
    }

    /// Start becomes the search, which is the same window, and for a moment nobody sees it.
    #[test]
    fn a_menu_that_becomes_another_one_is_not_closed() {
        follow(
            Why::Lost,
            &[
                (100, START, Front::Menu, Step::Rest),
                (200, START, Front::Ghost, Step::Look),
                (450, START, Front::Ghost, Step::Look),
                (600, START, Front::Ghost, Step::Click),
            ],
        );
    }

    #[test]
    fn a_menu_can_be_opened_again_as_soon_as_it_closes() {
        follow(
            Why::Lost,
            &[
                (100, START, Front::Menu, Step::Rest),
                (200, CAPTURE, Front::Mine, Step::Ask),
                (590, START, Front::Ghost, Step::Look),
                (1500, START, Front::Ghost, Step::Look),
                (1650, START, Front::Ghost, Step::Click),
            ],
        );
    }

    /// While it does not answer, Windows says that nobody has the keyboard.
    #[test]
    fn a_program_that_hangs_as_it_opens_does_not_keep_the_keyboard() {
        follow(
            Why::Lost,
            &[
                (100, NOBODY, Front::Nobody, Step::Look),
                (900, NOBODY, Front::Nobody, Step::Look),
                (1200, NOBODY, Front::Nobody, Step::Ask),
                (3100, NOBODY, Front::Nobody, Step::Rest),
                (3200, NOBODY, Front::Nobody, Step::Ask),
            ],
        );
    }

    #[test]
    fn a_window_that_took_long_to_open_still_has_time_to_go_to_the_top() {
        follow(
            Why::Lost,
            &[
                (100, NOBODY, Front::Nobody, Step::Look),
                (900, START, Front::Other, Step::Look),
                (1100, START, Front::Above, Step::Rest),
            ],
        );
    }

    #[test]
    fn print_screen_again_closes_the_menu_that_is_over_the_capture() {
        let start = Instant::now();
        let mut c = Climb::new(Why::Lost, false, start);
        assert_eq!(c.look(START, Front::Menu, false, start + ms(100)), Step::Rest);
        c.hear(Why::Opened, start + ms(5000));
        assert_eq!(c.look(START, Front::Menu, false, start + ms(5010)), Step::Close);
    }

    /// A program came to the front and does not answer: the keyboard is no longer of the capture.
    #[test]
    fn a_capture_that_lost_the_keyboard_forgets_that_windows_gave_it() {
        let start = Instant::now();
        let mut c = Climb::new(Why::Opened, true, start);
        assert_eq!(who(NOBODY, CAPTURE, c.given), Front::Mine);
        c.hear(Why::Lost, start + ms(200));
        assert_eq!(who(NOBODY, CAPTURE, c.given), Front::Nobody);
    }

    /// With more monitors than a picture can hold, the capture covers only one. The others are still in use.
    #[test]
    fn a_program_on_a_monitor_outside_the_picture_is_left_alone() {
        let window = |x: i32| unsafe {
            let h =
                CreateWindowExW(WS_EX_NOACTIVATE, w!("STATIC"), None, WS_POPUP, x, 0, 100, 100, None, None, None, None);
            h.unwrap()
        };
        // One of the captures is on the monitor of the program, and the other one is not.
        let (program, here, elsewhere) = (window(50), window(0), window(30_000));
        assert_eq!(who(program, here, false), Front::Other);
        assert_eq!(who(program, elsewhere, false), Front::Above);
        for h in [program, here, elsewhere] {
            unsafe { DestroyWindow(h) }.unwrap();
        }
    }

    /// While the window that got the keyboard is busy with its first drawing, Windows says that nobody has it.
    #[test]
    fn a_capture_that_is_still_drawing_already_has_the_keyboard() {
        let (nobody, capture) = (HWND::default(), HWND(0x7FFF_0001_u32 as _));
        assert_eq!(who(nobody, capture, true), Front::Mine);
        assert_eq!(who(nobody, capture, false), Front::Nobody);
        assert_eq!(who(capture, capture, false), Front::Mine);
    }

    #[test]
    fn it_does_not_insist_for_ever() {
        assert_eq!(step(Why::Opened, ms(4000), Front::Menu, false, Some(ms(1000)), false), Step::Done);
        assert_eq!(step(Why::Opened, ms(4000), Front::Other, false, None, false), Step::Done);
    }

    struct Keys(Rc<Cell<u32>>);

    impl View for Keys {
        type Msg = ();

        fn theme(&self) -> Rc<crate::Theme> {
            Rc::new(crate::Theme::new(true, Color::WHITE))
        }

        fn view(&mut self, _: &Info) -> Node<()> {
            col().fill().role(Role::Button).label("all of it").on_click(())
        }

        fn update(&mut self, _: (), _: &mut Host) {
            self.0.set(self.0.get() + 1);
        }

        fn event(&mut self, ev: Event, _: &mut Host) -> bool {
            if matches!(ev, Event::Key { .. } | Event::KeyUp(_)) {
                self.0.set(self.0.get() + 1);
            }
            false
        }
    }

    /// A small window that counts its keys and leaves the ones of the person alone.
    fn small(seen: &Rc<Cell<u32>>) -> Window<Keys> {
        set_shy(true);
        let opt = Options { frame: Frame::Popup { activate: false }, size: size(40.0, 40.0), ..Default::default() };
        Window::open(opt, Keys(seen.clone())).unwrap()
    }

    /// The person presses Esc in it.
    fn esc(w: &Window<Keys>) {
        unsafe {
            SetMessageExtraInfo(LPARAM(0));
            SendMessageW(w.hwnd(), WM_KEYDOWN, Some(WPARAM(VK_ESCAPE.0 as usize)), Some(LPARAM(0)));
        }
    }

    /// Handles what is waiting until this is true, for one second at most.
    fn until(ok: impl Fn() -> bool) -> bool {
        let end = Instant::now() + ms(1000);
        while !ok() && Instant::now() < end {
            let mut m = MSG::default();
            while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe { DispatchMessageW(&m) };
            }
            std::thread::sleep(ms(5));
        }
        ok()
    }

    /// The one that saves a picture may take seconds to open, and Windows ends the program when the window that it belongs
    /// to goes away meanwhile.
    #[test]
    fn a_window_waits_for_the_dialog_that_is_over_it() {
        let seen = Rc::default();
        let w = small(&seen);
        let h = w.hwnd();
        under_a_dialog(h, || {
            esc(&w);
            assert_eq!(seen.get(), 0, "what somebody types is not for it");
            assert!(w.stays_open());
            w.close();
            assert!(w.is_open(), "the dialog is not there yet");
            assert!(!w.stays_open(), "it is only waiting");
            let dialog = unsafe {
                let (class, style) = (w!("STATIC"), WS_POPUP | WS_VISIBLE);
                CreateWindowExW(Default::default(), class, None, style, -30_000, 0, 9, 9, Some(h), None, None, None)
            };
            let dialog = dialog.unwrap();
            let _ = unsafe { SetActiveWindow(dialog) };
            assert!(until(|| !unsafe { IsWindow(Some(dialog)) }.as_bool()), "it is asked to close");
            assert!(w.is_open(), "whoever opened the dialog is still in the middle of it");
        });
        assert!(until(|| !w.is_open()));

        let w = small(&seen);
        under_a_dialog(w.hwnd(), || ());
        esc(&w);
        assert_eq!(seen.get(), 1, "after it, the window hears again");
        w.close();
        assert!(!w.is_open());
    }

    /// Two windows may be saving at the same time. The dialog that ends first waits for the other one before it gives the
    /// control back, and the person already sees the window that was under it.
    #[test]
    fn a_window_hears_again_as_soon_as_its_dialog_ends() {
        let seen = Rc::default();
        let w = small(&seen);
        let h = w.hwnd();
        // Windows does this when a dialog opens over a window, and when it ends.
        let enable = |on: bool| unsafe {
            let _ = EnableWindow(h, on);
        };
        under_a_dialog(h, || {
            enable(false);
            enable(true);
            esc(&w);
            assert_eq!(seen.get(), 1);
            under_a_dialog(h, || {
                esc(&w);
                assert_eq!(seen.get(), 1, "there is another one on its way");
                enable(false);
                enable(true);
            });
            w.close();
            assert!(w.is_open(), "whoever opened the dialog is still in the middle of it");
            assert!(!unsafe { IsWindowVisible(h) }.as_bool());
        });
        assert!(until(|| !w.is_open()));
    }

    /// A screen reader does not go through the mouse or the keyboard, which Windows keeps away from such a window.
    #[test]
    fn a_screen_reader_does_not_use_what_is_under_a_dialog() {
        use uia::Source;
        let seen = Rc::default();
        let w = small(&seen);
        let button = *w.0.elements().last().unwrap();
        w.0.act(button, uia::Act::Invoke);
        assert!(until(|| seen.get() == 1));
        under_a_dialog(w.hwnd(), || {
            w.0.act(button, uia::Act::Invoke);
            until(|| seen.get() == 2);
        });
        assert_eq!(seen.get(), 1);
        w.close();
    }

    /// The one that chooses a folder takes for itself the message that ends the program.
    #[test]
    fn whoever_is_under_a_dialog_also_hears_that_the_program_ends() {
        let told = || unsafe { PeekMessageW(&mut MSG::default(), None, WM_QUIT, WM_QUIT, PM_REMOVE) }.as_bool();
        let w = small(&Rc::default());
        under_a_dialog(w.hwnd(), || ());
        assert!(!told(), "nobody asked for it");
        under_a_dialog(w.hwnd(), || {
            quit();
            assert!(told() && !told(), "the dialog takes it");
        });
        assert!(told());
        w.close();
    }

    /// The menu may have closed by itself a moment before the key arrived.
    #[test]
    fn the_esc_for_a_menu_does_not_close_the_capture() {
        let seen = Rc::default();
        let w = small(&seen);
        for (extra, keys) in [(OURS, 0), (0, 2)] {
            for m in [WM_KEYDOWN, WM_KEYUP] {
                unsafe {
                    SetMessageExtraInfo(LPARAM(extra as isize));
                    SendMessageW(w.hwnd(), m, Some(WPARAM(VK_ESCAPE.0 as usize)), Some(LPARAM(0)));
                }
            }
            assert_eq!(seen.get(), keys);
        }
        w.close();
    }

    /// Windows makes "forward" of this button, for the browser. Here it only brings the keyboard.
    #[test]
    fn the_click_that_brings_the_keyboard_does_nothing_else() {
        thread_local! { static ORDERS: Cell<u32> = const { Cell::new(0) } }
        unsafe extern "system" fn watch(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
            if m == WM_APPCOMMAND {
                ORDERS.set(ORDERS.get() + 1);
                return LRESULT(1);
            }
            unsafe { CallWindowProcW(Some(wndproc), h, m, wp, lp) }
        }
        let w = small(&Rc::default());
        unsafe { SetWindowLongPtrW(w.hwnd(), GWLP_WNDPROC, watch as *const () as isize) };
        for (extra, orders) in [(OURS, 0), (0, 1)] {
            for m in [WM_XBUTTONDOWN, WM_XBUTTONUP] {
                unsafe {
                    SetMessageExtraInfo(LPARAM(extra as isize));
                    SendMessageW(w.hwnd(), m, Some(WPARAM((XBUTTON2 as usize) << 16)), Some(LPARAM(0)));
                }
            }
            assert_eq!(ORDERS.get(), orders);
        }
        w.close();
    }

    #[test]
    fn a_window_over_the_capture_is_told_from_one_behind_it() {
        set_shy(true);
        let open = || {
            let opt = Options { frame: Frame::Popup { activate: false }, size: size(40.0, 40.0), ..Default::default() };
            Window::open(opt, Keys(Default::default())).unwrap()
        };
        let (over, capture, behind) = (open(), open(), open());
        for (w, above) in [(&capture, &over), (&behind, &capture)] {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            unsafe { SetWindowPos(w.hwnd(), Some(above.hwnd()), 0, 0, 0, 0, flags) }.unwrap();
        }
        assert_eq!(who(over.hwnd(), capture.hwnd(), false), Front::Above);
        assert_eq!(who(behind.hwnd(), capture.hwnd(), false), Front::Other);
        [over, capture, behind].iter().for_each(Window::close);
    }

    #[test]
    fn a_menu_that_windows_hid_is_told_from_one_that_is_open() {
        set_shy(true);
        let frame = Frame::Popup { activate: false };
        let opt =
            Options { class: w!("Windows.UI.Core.CoreWindow"), frame, size: size(40.0, 40.0), ..Default::default() };
        let menu = Window::open(opt, Keys(Default::default())).unwrap();
        assert_eq!(who(menu.hwnd(), HWND::default(), false), Front::Menu);
        let hide = windows::core::BOOL(1);
        unsafe { DwmSetWindowAttribute(menu.hwnd(), DWMWA_CLOAK, &hide as *const _ as _, 4) }.unwrap();
        assert_eq!(who(menu.hwnd(), HWND::default(), false), Front::Ghost);
        menu.close();
    }
}
