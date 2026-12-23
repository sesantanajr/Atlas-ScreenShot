//! What is on the screen: monitors, windows, the mouse pointer and the pixels.

use atlas_ui::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, Error, PCWSTR, Result};

/// Positions are relative to the captured desktop, in physical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub area: Rect,
    pub scale: f32,
    pub primary: bool,
}

/// Window that can be captured with one click.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub title: String,
    pub area: Rect,
}

/// Still picture of the desktop, with what is needed to select a part of it.
#[derive(Clone, Debug)]
pub struct Desktop {
    pub image: Image,
    /// Position of the picture on the virtual screen.
    pub origin: (i32, i32),
    pub monitors: Vec<Monitor>,
    /// Visible windows, front to back.
    pub windows: Vec<Target>,
    pub pointer: Point,
}

struct RawMonitor {
    area: RECT,
    scale: f32,
    primary: bool,
}

fn raw_monitors() -> Vec<RawMonitor> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(out.0 as *mut Vec<RawMonitor>);
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(m, &mut info).as_bool() {
                let (mut x, mut y) = (96, 96);
                let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
                out.push(RawMonitor {
                    area: info.rcMonitor,
                    scale: x as f32 / 96.0,
                    primary: info.dwFlags & MONITORINFOF_PRIMARY != 0,
                });
            }
            true.into()
        }
    }
    let mut out: Vec<RawMonitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut out as *mut _ as isize));
    }
    out
}

fn class_of(h: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

fn title_of(h: HWND) -> String {
    let mut buf = [0u16; 260];
    let n = unsafe { GetWindowTextW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n]).trim().to_owned()
}

/// Bounds of a window as seen on the screen, without the invisible resize borders.
pub fn visible_bounds(h: HWND) -> RECT {
    let mut r = RECT::default();
    unsafe {
        let ok = DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32);
        if ok.is_err() {
            let _ = GetWindowRect(h, &mut r);
        }
    }
    r
}

fn raw_windows() -> Vec<(String, RECT)> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(out.0 as *mut Vec<(String, RECT)>);
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
                return true.into();
            }
            let mut cloaked = 0u32;
            let ok = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
            if ok.is_ok() && cloaked != 0 {
                return true.into();
            }
            let class = class_of(h);
            let menu = class == "#32768";
            let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
            let title = title_of(h);
            // The desktop itself is covered by the "monitor" mode.
            let shell = matches!(class.as_str(), "Progman" | "WorkerW");
            if !menu && (ex.contains(WS_EX_TOOLWINDOW) || title.is_empty() || shell) {
                return true.into();
            }
            let r = visible_bounds(h);
            if r.right - r.left >= 24 && r.bottom - r.top >= 24 {
                out.push((title, r));
            }
            true.into()
        }
    }
    let mut out: Vec<(String, RECT)> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut out as *mut _ as isize));
    }
    out
}

fn union(all: &[RawMonitor]) -> RECT {
    let mut it = all.iter().map(|m| m.area);
    let Some(mut u) = it.next() else {
        unsafe {
            let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
            let (w, h) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
            return RECT { left: x, top: y, right: x + w.max(1), bottom: y + h.max(1) };
        }
    };
    for r in it {
        u.left = u.left.min(r.left);
        u.top = u.top.min(r.top);
        u.right = u.right.max(r.right);
        u.bottom = u.bottom.max(r.bottom);
    }
    u
}

fn holds(r: &RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}

impl Desktop {
    /// Takes a picture of everything on the screen. `max` is the largest side the graphics device can show: when the
    /// monitors together are bigger than that, only the one with the pointer is captured.
    pub fn grab(with_pointer: bool, max: i32) -> Result<Desktop> {
        if crate::instance::sandbox()
            && let Some(p) = std::env::var_os("ATLAS_TEST_SCREEN")
        {
            return Desktop::from_file(p.as_ref());
        }
        let mut list = raw_monitors();
        let cursor = window::cursor_pos();
        let mut all = union(&list);
        if all.right - all.left > max || all.bottom - all.top > max {
            list.retain(|m| holds(&m.area, cursor));
            all = union(&list);
        }
        let windows = raw_windows();
        let px = copy_screen(all, &list, with_pointer)?;
        let rel = |r: RECT| {
            rect(
                (r.left - all.left) as f32,
                (r.top - all.top) as f32,
                (r.right - r.left) as f32,
                (r.bottom - r.top) as f32,
            )
        };
        let full = rect(0.0, 0.0, px.w as f32, px.h as f32);
        Ok(Desktop {
            image: Image::new(px),
            origin: (all.left, all.top),
            monitors: list.iter().map(|m| Monitor { area: rel(m.area), scale: m.scale, primary: m.primary }).collect(),
            windows: windows
                .into_iter()
                .map(|(title, r)| Target { title, area: rel(r).intersect(full) })
                .filter(|t| t.area.w >= 8.0 && t.area.h >= 8.0)
                .collect(),
            pointer: pt((cursor.x - all.left) as f32, (cursor.y - all.top) as f32),
        })
    }

    /// A picture in the place of the screen, for tests: Windows does not let a program copy a desktop nobody sees.
    fn from_file(path: &std::path::Path) -> Result<Desktop> {
        let px = gfx::decode_image_file(path)?;
        let area = rect(0.0, 0.0, px.w as f32, px.h as f32);
        Ok(Desktop {
            image: Image::new(px),
            origin: (0, 0),
            monitors: vec![Monitor { area, scale: 1.0, primary: true }],
            windows: vec![Target { title: "Test".into(), area: rect(40.0, 30.0, area.w / 2.0, area.h / 2.0) }],
            pointer: pt(10.0, 10.0),
        })
    }

    pub fn area(&self) -> Rect {
        let s = self.image.size();
        rect(0.0, 0.0, s.w, s.h)
    }

    /// Monitor under a point, or the closest one.
    pub fn monitor_at(&self, p: Point) -> usize {
        let far = |r: &Rect| {
            let dx = (r.x - p.x).max(p.x - r.right() + 1.0).max(0.0);
            let dy = (r.y - p.y).max(p.y - r.bottom() + 1.0).max(0.0);
            dx * dx + dy * dy
        };
        (0..self.monitors.len())
            .min_by(|a, b| far(&self.monitors[*a].area).total_cmp(&far(&self.monitors[*b].area)))
            .unwrap_or(0)
    }

    /// Monitor that shows the largest part of an area.
    pub fn monitor_of(&self, r: Rect) -> usize {
        let part = |m: &Monitor| {
            let i = m.area.intersect(r);
            i.w * i.h
        };
        (0..self.monitors.len())
            .max_by(|a, b| part(&self.monitors[*a]).total_cmp(&part(&self.monitors[*b])))
            .unwrap_or(0)
    }

    pub fn monitor(&self, i: usize) -> Monitor {
        self.monitors.get(i).cloned().unwrap_or(Monitor { area: self.area(), scale: 1.0, primary: true })
    }

    pub fn window_at(&self, p: Point) -> Option<&Target> {
        self.windows.iter().find(|w| w.area.contains(p))
    }

    pub fn color_at(&self, p: Point) -> Color {
        let px = self.image.px();
        let x = (p.x.max(0.0) as u32).min(px.w.saturating_sub(1));
        let y = (p.y.max(0.0) as u32).min(px.h.saturating_sub(1));
        let [r, g, b, _] = px.get(x, y).unwrap_or_default();
        Color::rgb((r as u32) << 16 | (g as u32) << 8 | b as u32)
    }
}

/// Copies the monitors to memory. A single bitmap is used, written directly by GDI.
fn copy_screen(all: RECT, list: &[RawMonitor], with_pointer: bool) -> Result<Pixels> {
    unsafe {
        let (w, h) = (all.right - all.left, all.bottom - all.top);
        let screen = GetDC(None);
        if screen.is_invalid() {
            return Err(Error::from_thread());
        }
        let mem = CreateCompatibleDC(Some(screen));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let result = CreateDIBSection(Some(screen), &info, DIB_RGB_COLORS, &mut bits, None, 0).and_then(|bmp| {
            let old = SelectObject(mem, bmp.into());
            // One copy per monitor: the gaps of an irregular arrangement stay black.
            let mut done = Ok(());
            for m in list {
                let r = m.area;
                let (x, y) = (r.left - all.left, r.top - all.top);
                let rop = ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0);
                let copied = BitBlt(mem, x, y, r.right - r.left, r.bottom - r.top, Some(screen), r.left, r.top, rop);
                if copied.is_err() {
                    done = copied;
                }
            }
            let out = done.map(|()| {
                if with_pointer {
                    draw_pointer(mem, all, list);
                }
                let _ = GdiFlush();
                let mut px = Pixels::new(w as u32, h as u32);
                std::ptr::copy_nonoverlapping(bits as *const u8, px.data.as_mut_ptr(), px.data.len());
                for p in px.data.as_chunks_mut::<4>().0 {
                    p[3] = 255;
                }
                px
            });
            SelectObject(mem, old);
            let _ = DeleteObject(bmp.into());
            out
        });
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        result
    }
}

/// Draws the mouse pointer with the size it has on its monitor.
unsafe fn draw_pointer(dc: HDC, all: RECT, list: &[RawMonitor]) {
    unsafe {
        let mut ci = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
        if GetCursorInfo(&mut ci).is_err() || ci.flags != CURSOR_SHOWING {
            return;
        }
        let mut info = ICONINFO::default();
        if GetIconInfo(HICON(ci.hCursor.0), &mut info).is_err() {
            return;
        }
        let mut bmp = BITMAP::default();
        let (shape, half) = if info.hbmColor.is_invalid() { (info.hbmMask, 2) } else { (info.hbmColor, 1) };
        GetObjectW(shape.into(), size_of::<BITMAP>() as i32, Some(&mut bmp as *mut _ as _));
        let (w, h) = (bmp.bmWidth.max(1), (bmp.bmHeight / half).max(1));
        for b in [info.hbmColor, info.hbmMask] {
            if !b.is_invalid() {
                let _ = DeleteObject(b.into());
            }
        }
        // Windows enlarges its own pointers on scaled monitors, but always reports the base size.
        let standard = [
            IDC_ARROW,
            IDC_IBEAM,
            IDC_HAND,
            IDC_CROSS,
            IDC_WAIT,
            IDC_APPSTARTING,
            IDC_SIZEALL,
            IDC_SIZENS,
            IDC_SIZEWE,
            IDC_SIZENESW,
            IDC_SIZENWSE,
            IDC_NO,
            IDC_HELP,
        ];
        let system = standard.iter().any(|id| LoadCursorW(None, *id).is_ok_and(|c| c == ci.hCursor));
        let scale = list.iter().find(|m| holds(&m.area, ci.ptScreenPos)).map_or(1.0, |m| m.scale);
        let base = atlas_core::reg::get(atlas_core::reg::Root::User, "Control Panel\\Cursors", "CursorBaseSize");
        let base = match base {
            Some(atlas_core::reg::Value::Int(v)) if (16..=256).contains(&v) => v as f32,
            _ => 32.0,
        };
        let want = if system { (base * scale).round() as i32 } else { w };
        let k = want as f32 / w as f32;
        let (dw, dh) = (want, (h as f32 * k).round() as i32);
        let x = ci.ptScreenPos.x - all.left - (info.xHotspot as f32 * k).round() as i32;
        let y = ci.ptScreenPos.y - all.top - (info.yHotspot as f32 * k).round() as i32;
        // Reloads the picture of the pointer at the right size, so it is not blurred.
        let sharp = if want != w {
            CopyImage(HANDLE(ci.hCursor.0), IMAGE_CURSOR, dw, dh, LR_COPYFROMRESOURCE).ok().map(|h| HICON(h.0))
        } else {
            None
        };
        let _ = DrawIconEx(dc, x, y, sharp.unwrap_or(HICON(ci.hCursor.0)), dw, dh, 0, None, DI_NORMAL);
        if let Some(i) = sharp {
            let _ = DestroyCursor(HCURSOR(i.0));
        }
    }
}

/// Position and scale of the monitor with the pointer, in pixels of the virtual screen.
pub fn pointer_monitor() -> (RECT, f32) {
    let p = window::cursor_pos();
    let list = raw_monitors();
    list.iter().find(|m| holds(&m.area, p)).or(list.first()).map_or((RECT::default(), 1.0), |m| (m.area, m.scale))
}

/// Place in the lower right corner of the monitor with the pointer for a window of this size (in DIP).
pub fn corner_of_screen(s: Size) -> RECT {
    let p = window::cursor_pos();
    let (area, k) = (window::work_area_at(p), window::scale_at(p));
    let (w, h) = ((s.w * k).round() as i32, (s.h * k).round() as i32);
    RECT { left: area.right - w, top: area.bottom - h, right: area.right, bottom: area.bottom }
}

pub fn move_to_corner(h: HWND, s: Size) {
    let r = corner_of_screen(s);
    unsafe {
        let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// True when the window in front belongs to another program and covers a whole monitor: a game, a film or slides.
pub fn full_screen_app() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if h.is_invalid() || pid == GetCurrentProcessId() || matches!(class_of(h).as_str(), "Progman" | "WorkerW") {
            return false;
        }
        let r = visible_bounds(h);
        let style = WINDOW_STYLE(GetWindowLongPtrW(h, GWL_STYLE) as u32);
        !style.contains(WS_CAPTION) && raw_monitors().iter().any(|m| m.area == r)
    }
}

/// Null-terminated copy for the Windows functions.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn pcwstr(v: &[u16]) -> PCWSTR {
    PCWSTR(v.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two() -> Desktop {
        Desktop {
            image: Image::new(Pixels::new(300, 100)),
            origin: (-100, 0),
            monitors: vec![
                Monitor { area: rect(0.0, 0.0, 100.0, 100.0), scale: 1.0, primary: false },
                Monitor { area: rect(100.0, 20.0, 200.0, 80.0), scale: 1.5, primary: true },
            ],
            windows: vec![
                Target { title: "front".into(), area: rect(50.0, 30.0, 100.0, 40.0) },
                Target { title: "back".into(), area: rect(40.0, 20.0, 200.0, 70.0) },
            ],
            pointer: pt(0.0, 0.0),
        }
    }

    #[test]
    fn finds_monitors_and_windows() {
        let d = two();
        assert_eq!(d.monitor_at(pt(99.0, 50.0)), 0);
        assert_eq!(d.monitor_at(pt(100.0, 50.0)), 1);
        assert_eq!(d.monitor_at(pt(250.0, 2.0)), 1, "a gap belongs to the closest monitor");
        assert_eq!(d.monitor_of(rect(90.0, 30.0, 60.0, 20.0)), 1);
        assert_eq!(d.window_at(pt(60.0, 40.0)).unwrap().title, "front");
        assert_eq!(d.window_at(pt(200.0, 80.0)).unwrap().title, "back");
        assert!(d.window_at(pt(5.0, 5.0)).is_none());
    }
}
