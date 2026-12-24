//! Icon beside the clock.

use atlas_core::reg::{self, Root};
use atlas_ui::{Canvas, Color, Image, gfx, rect, window};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PCWSTR;

use crate::instance::sandbox;
use crate::proc;

pub const WM_TRAY: u32 = WM_APP + 2;
const ID: u32 = 1;
/// Enter or space on the icon.
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Single,
    Double,
    Menu,
}

/// Meaning of a message of the icon.
pub fn click(lp: LPARAM) -> Option<Click> {
    match (lp.0 & 0xFFFF) as u32 {
        NIN_SELECT | NIN_KEYSELECT => Some(Click::Single),
        WM_LBUTTONDBLCLK => Some(Click::Double),
        WM_CONTEXTMENU => Some(Click::Menu),
        _ => None,
    }
}

/// Icon of the program at the size Windows wants, small or large.
pub fn app_icon(large: bool) -> HICON {
    unsafe {
        let module = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
        let side = GetSystemMetrics(if large { SM_CXICON } else { SM_CXSMICON }).max(16);
        if let Ok(i) = LoadImageW(module, PCWSTR(1 as _), IMAGE_ICON, side, side, LR_DEFAULTCOLOR) {
            return HICON(i.0);
        }
        // Tests have no resources: the same drawing, made now.
        let (side, s) = (side as u32, side as f32);
        let px = window::gfx().and_then(|g| {
            Canvas::new(&g)?
                .render(side, side, 1.0, Color::TRANSPARENT, |p| crate::brand::paint(p, rect(0.0, 0.0, s, s)))
        });
        px.ok().as_ref().and_then(window::icon_from).unwrap_or_default()
    }
}

/// Logo of the company, without changing its proportions.
fn logo_icon(logo: &Image) -> Option<HICON> {
    let side = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16) as f32;
    let px = logo.px();
    let k = side / px.w.max(px.h) as f32;
    let (w, h) = ((px.w as f32 * k).round().max(1.0), (px.h as f32 * k).round().max(1.0));
    let small = gfx::resize(px, w as u32, h as u32).ok()?;
    let mut out = atlas_ui::Pixels { w: side as u32, h: side as u32, data: vec![0; (side * side) as usize * 4] };
    let (x0, y0) = (((side - w) / 2.0) as usize, ((side - h) / 2.0) as usize);
    for y in 0..small.h as usize {
        let to = ((y + y0) * out.w as usize + x0) * 4;
        let from = y * small.stride();
        let n = small.w as usize * 4;
        out.data[to..to + n].copy_from_slice(&small.data[from..from + n]);
    }
    window::icon_from(&out)
}

pub struct Tray {
    window: HWND,
    icon: HICON,
    tip: String,
    /// Picture used now, to notice when it changes.
    logo: Option<u64>,
}

impl Tray {
    pub fn new(window: HWND) -> Tray {
        Tray { window, icon: HICON::default(), tip: String::new(), logo: None }
    }

    fn data(&self) -> NOTIFYICONDATAW {
        let mut d = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: ID,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_TRAY,
            hIcon: self.icon,
            ..Default::default()
        };
        let tip: Vec<u16> = self.tip.encode_utf16().take(d.szTip.len() - 1).collect();
        d.szTip[..tip.len()].copy_from_slice(&tip);
        d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        d
    }

    /// Icon and text shown with the pointer over it.
    pub fn set(&mut self, logo: Option<&Image>, tip: String) {
        let id = logo.map(Image::id);
        if !self.icon.is_invalid() && id == self.logo && tip == self.tip {
            return;
        }
        if self.icon.is_invalid() || id != self.logo {
            let old = self.icon;
            self.icon = logo.and_then(logo_icon).unwrap_or_else(|| app_icon(false));
            self.logo = id;
            if !old.is_invalid() {
                unsafe {
                    let _ = DestroyIcon(old);
                }
            }
        }
        self.tip = tip;
        self.ensure();
    }

    /// Puts the icon there, or puts it back: Explorer forgets it when it restarts, and during the start of Windows it
    /// may not be listening yet.
    pub fn ensure(&self) -> bool {
        if sandbox() || self.icon.is_invalid() {
            return true;
        }
        unsafe {
            let d = self.data();
            if Shell_NotifyIconW(NIM_MODIFY, &d).as_bool() {
                return true;
            }
            if !Shell_NotifyIconW(NIM_ADD, &d).as_bool() {
                return false;
            }
            Shell_NotifyIconW(NIM_SETVERSION, &d).as_bool()
        }
    }

    /// Where the icon is, in pixels of the screen.
    pub fn place(&self) -> Option<RECT> {
        if sandbox() {
            return None;
        }
        let id = NOTIFYICONIDENTIFIER {
            cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: self.window,
            uID: ID,
            ..Default::default()
        };
        unsafe { Shell_NotifyIconGetRect(&id).ok() }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            if !sandbox() {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
            }
            if !self.icon.is_invalid() {
                let _ = DestroyIcon(self.icon);
            }
        }
    }
}

/// Where Windows 11 keeps which icons are always visible.
pub const ICONS: &str = "Control Panel\\NotifyIconSettings";

/// Windows 11 hides new icons. Brings ours to the taskbar once; if the person hides it afterwards, it stays hidden,
/// unless a policy decides it (`always`). Returns true when the icon was found.
pub fn promote(always: bool) -> bool {
    if sandbox() {
        return false;
    }
    let me = proc::this_exe().to_string_lossy().to_lowercase();
    let mut found = false;
    for k in reg::subkeys(Root::User, ICONS) {
        let key = format!("{ICONS}\\{k}");
        let Some(path) = reg::get_text(Root::User, &key, "ExecutablePath") else { continue };
        if !is_mine(&path.to_lowercase(), &me) {
            continue;
        }
        found = true;
        let now = reg::get(Root::User, &key, "IsPromoted").and_then(|v| v.as_int());
        if now != Some(1) && (always || now.is_none()) {
            let _ = reg::set_u32(Root::User, &key, "IsPromoted", 1);
        }
    }
    found
}

/// Windows writes known folders as an identifier: `{6D809377-…}\Atlas ScreenShot\AtlasScreenShot.exe`.
fn is_mine(path: &str, me: &str) -> bool {
    match path.strip_prefix('{').and_then(|p| p.split_once('}')) {
        Some((_, rest)) => !rest.is_empty() && me.ends_with(rest),
        None => path == me,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_our_own_icon() {
        let me = "c:\\program files\\atlas screenshot\\atlasscreenshot.exe";
        assert!(is_mine(me, me));
        assert!(is_mine("{6d809377-6af0-444b-8957-a3773f02200e}\\atlas screenshot\\atlasscreenshot.exe", me));
        assert!(!is_mine("d:\\ferramentas\\atlasscreenshot.exe", me));
        assert!(!is_mine("{6d809377-6af0-444b-8957-a3773f02200e}\\other\\atlasscreenshot.exe", me));
        assert!(!is_mine("{6d809377-6af0-444b-8957-a3773f02200e}", me));
    }

    #[test]
    fn icons_are_created_from_drawings() {
        gfx::init_com();
        for large in [false, true] {
            let i = app_icon(large);
            assert!(!i.is_invalid());
            unsafe { DestroyIcon(i).unwrap() };
        }
        let wide = Image::new(atlas_ui::Pixels { w: 64, h: 20, data: vec![255; 64 * 20 * 4] });
        let i = logo_icon(&wide).unwrap();
        unsafe { DestroyIcon(i).unwrap() };
    }
}
