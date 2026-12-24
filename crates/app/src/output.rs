//! Where a capture can go: clipboard, files, other programs.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use atlas_core::names::{self, Who};
use atlas_core::settings::{ImageFormat, Settings};
use atlas_core::{files, paths, time};
use atlas_ui::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::*;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Ref, Result, implement, w};

use crate::instance::sandbox;
use crate::model::Shared;
use crate::screen::{pcwstr, wide};
use crate::strings::{T, t};

// ---- Clipboard ----------------------------------------------------------------------------------------------------

/// The clipboard is shared by every program: remote desktops, Teams and security agents often hold it for a moment.
fn with_clipboard<R>(owner: HWND, f: impl FnOnce() -> R) -> Option<R> {
    for attempt in 0..12 {
        if unsafe { OpenClipboard(Some(owner)) }.is_ok() {
            let r = f();
            unsafe {
                let _ = CloseClipboard();
            }
            return Some(r);
        }
        std::thread::sleep(std::time::Duration::from_millis(15 + 5 * attempt));
    }
    None
}

/// In the sandbox nothing reaches it, and the program goes on as if it had: it belongs to whoever uses this computer.
fn write_clipboard(owner: HWND, f: impl FnOnce() -> bool) -> bool {
    sandbox() || with_clipboard(owner, f).unwrap_or(false)
}

unsafe fn put(format: u32, bytes: &[u8]) -> bool {
    unsafe {
        let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) else { return false };
        let p = GlobalLock(g) as *mut u8;
        if p.is_null() {
            let _ = GlobalFree(Some(g));
            return false;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = GlobalUnlock(g);
        // From here on the memory belongs to Windows.
        let ok = SetClipboardData(format, Some(HANDLE(g.0))).is_ok();
        if !ok {
            let _ = GlobalFree(Some(g));
        }
        ok
    }
}

pub fn copy_text(owner: HWND, s: &str) -> bool {
    let units: Vec<u8> = s
        .replace("\r\n", "\n")
        .replace('\n', "\r\n")
        .encode_utf16()
        .chain(Some(0))
        .flat_map(u16::to_le_bytes)
        .collect();
    write_clipboard(owner, || unsafe { EmptyClipboard().is_ok() && put(CF_UNICODETEXT.0 as u32, &units) })
}

fn png_format() -> u32 {
    unsafe { RegisterClipboardFormatW(w!("PNG")) }
}

fn bytes_of<X>(v: &X) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v as *const X as *const u8, size_of::<X>()) }
}

/// Copies a picture in the formats that programs understand: PNG (browsers, chats, new Office), a bitmap with
/// transparency and an opaque one for the programs that ignore it and would show black corners.
pub fn copy_picture(owner: HWND, px: &Pixels, png: &[u8]) -> bool {
    let (bgr, _) = gfx::flatten_bgr24(px);
    let head = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: px.w as i32,
        biHeight: px.h as i32,
        biPlanes: 1,
        biBitCount: 24,
        biCompression: BI_RGB.0,
        biSizeImage: bgr.len() as u32,
        ..Default::default()
    };
    let mut dib = Vec::with_capacity(size_of::<BITMAPINFOHEADER>() + bgr.len());
    dib.extend_from_slice(bytes_of(&head));
    let stride = (px.w as usize * 3 + 3) & !3;
    // Bitmaps on the clipboard are stored from the bottom up: many programs do not read the other order.
    for row in bgr.chunks_exact(stride).rev() {
        dib.extend_from_slice(row);
    }
    drop(bgr);
    let v5 = (!px.is_opaque()).then(|| {
        let head = BITMAPV5HEADER {
            bV5Size: size_of::<BITMAPV5HEADER>() as u32,
            bV5Width: px.w as i32,
            bV5Height: px.h as i32,
            bV5Planes: 1,
            bV5BitCount: 32,
            bV5Compression: BI_BITFIELDS,
            bV5SizeImage: px.data.len() as u32,
            bV5RedMask: 0x00FF_0000,
            bV5GreenMask: 0x0000_FF00,
            bV5BlueMask: 0x0000_00FF,
            bV5AlphaMask: 0xFF00_0000,
            bV5CSType: 0x7352_4742, // sRGB
            bV5Intent: LCS_GM_IMAGES as u32,
            ..Default::default()
        };
        let mut out = Vec::with_capacity(size_of::<BITMAPV5HEADER>() + px.data.len());
        out.extend_from_slice(bytes_of(&head));
        for row in gfx::unpremultiply(px).chunks_exact(px.stride()).rev() {
            out.extend_from_slice(row);
        }
        out
    });
    write_clipboard(owner, || unsafe {
        if EmptyClipboard().is_err() {
            return false;
        }
        let ok = png.is_empty() || put(png_format(), png);
        if let Some(v5) = &v5 {
            put(CF_DIBV5.0 as u32, v5);
        }
        put(CF_DIB.0 as u32, &dib) && ok
    })
}

/// Picture on the clipboard: PNG, bitmap or a copied image file.
pub fn paste_picture(owner: HWND) -> Option<Pixels> {
    if sandbox() {
        return None;
    }
    let read = |format: u32| unsafe {
        let h = GetClipboardData(format).ok()?;
        let g = HGLOBAL(h.0);
        let p = GlobalLock(g) as *const u8;
        if p.is_null() {
            return None;
        }
        let v = std::slice::from_raw_parts(p, GlobalSize(g)).to_vec();
        let _ = GlobalUnlock(g);
        Some(v)
    };
    let (png, dib, file) = with_clipboard(owner, || {
        let png = read(png_format());
        let file = if png.is_none() { dropped_file() } else { None };
        let dib = if png.is_none() && file.is_none() { read(CF_DIB.0 as u32) } else { None };
        (png, dib, file)
    })?;
    if let Some(px) = png.and_then(|b| gfx::decode_image(&b).ok()) {
        return Some(px);
    }
    if let Some(f) = file {
        return gfx::decode_image_file(&f).ok();
    }
    // A bitmap file is the clipboard format with a small header in front.
    let dib = dib?;
    let int = |i: usize| dib.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let (size, bits, comp, colors) = (int(0)?, int(12)? >> 16, int(16)?, int(32)?);
    let table = if bits <= 8 { 4 * if colors == 0 { 1 << bits } else { colors } } else { 4 * colors };
    let masks = if comp == BI_BITFIELDS.0 && size == 40 { 12 } else { 0 };
    let mut bmp = Vec::with_capacity(dib.len() + 14);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(dib.len() as u32 + 14).to_le_bytes());
    bmp.extend_from_slice(&[0; 4]);
    bmp.extend_from_slice(&(14 + size + masks + table).to_le_bytes());
    bmp.extend_from_slice(&dib);
    gfx::decode_image(&bmp).ok()
}

fn dropped_file() -> Option<PathBuf> {
    unsafe {
        let h = GetClipboardData(CF_HDROP.0 as u32).ok()?;
        let drop = HDROP(h.0);
        let mut buf = vec![0u16; DragQueryFileW(drop, 0, None) as usize + 1];
        let n = DragQueryFileW(drop, 0, Some(&mut buf)) as usize;
        let p = PathBuf::from(String::from_utf16_lossy(&buf[..n]));
        is_picture(&p).then_some(p)
    }
}

pub fn is_picture(p: &Path) -> bool {
    let e = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    ["png", "jpg", "jpeg", "bmp", "webp", "gif", "tif", "tiff", "ico", "heic", "avif", "jxl"].contains(&e.as_str())
}

// ---- Files --------------------------------------------------------------------------------------------------------

pub fn encode(px: &Pixels, format: ImageFormat, quality: u32) -> std::result::Result<Vec<u8>, String> {
    let text = |e: windows::core::Error| e.message();
    match format {
        ImageFormat::Png => gfx::encode_png(px).map_err(text),
        ImageFormat::Jpeg => gfx::encode_jpeg(px, quality).map_err(text),
        ImageFormat::Bmp => gfx::encode_bmp(px).map_err(text),
        ImageFormat::Webp => encode_webp(px),
    }
}

/// WebP without loss: text and interfaces keep every pixel, usually in a smaller file than PNG.
fn encode_webp(px: &Pixels) -> std::result::Result<Vec<u8>, String> {
    use image_webp::{ColorType, WebPEncoder};
    let opaque = px.is_opaque();
    let mut raw = Vec::with_capacity(px.w as usize * px.h as usize * if opaque { 3 } else { 4 });
    let straight = if opaque { None } else { Some(gfx::unpremultiply(px)) };
    for p in straight.as_deref().unwrap_or(&px.data).as_chunks::<4>().0 {
        raw.extend_from_slice(&[p[2], p[1], p[0]]);
        if !opaque {
            raw.push(p[3]);
        }
    }
    let mut out = Vec::new();
    let kind = if opaque { ColorType::Rgb8 } else { ColorType::Rgba8 };
    WebPEncoder::new(&mut out).encode(&raw, px.w, px.h, kind).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Path of the next automatic file. The counter is only consumed when the file is really written.
pub fn next_path(s: &Settings, sequence: u32) -> PathBuf {
    let who = Who::current(&s.company_name);
    let stem = names::file_stem(&s.file_name_pattern, &who, time::local_now(), sequence + 1);
    names::free_path(&paths::save_folder(&s.save_folder), &stem, s.image_format.extension())
}

/// Writes a picture in the format of the extension. The file only appears when it is complete.
pub fn save(px: &Pixels, png: Option<&[u8]>, path: &Path, quality: u32) -> std::result::Result<(), String> {
    let format = ImageFormat::from_path(path).unwrap_or(ImageFormat::Png);
    let written = match png {
        Some(b) if format == ImageFormat::Png => files::write(path, b),
        _ => files::write(path, &encode(px, format, quality)?),
    };
    written.map_err(|e| e.to_string())
}

/// Folder of the files made only to be dragged to other programs.
pub fn drag_folder() -> PathBuf {
    std::env::temp_dir().join("AtlasScreenShot")
}

/// Deletes the drag files of the previous days.
pub fn clean_drag_folder() {
    let Ok(list) = std::fs::read_dir(drag_folder()) else { return };
    for e in list.flatten() {
        let old =
            e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d.as_secs() > 86_400));
        if old {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

// ---- Dialogs ------------------------------------------------------------------------------------------------------

fn item_path(i: &IShellItem) -> Option<PathBuf> {
    unsafe {
        let p = i.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}

fn shell_folder(p: &Path) -> Option<IShellItem> {
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(p.as_os_str()), None).ok() }
}

/// Where the "Save as" dialog begins. Windows goes back to the last folder of the person, unless the company decides it.
fn begin_in(d: &IFileSaveDialog, folder: &Path, required: bool) -> Result<()> {
    match shell_folder(folder) {
        Some(f) if required => unsafe { d.SetFolder(&f) },
        Some(f) => unsafe { d.SetDefaultFolder(&f) },
        None => Ok(()),
    }
}

/// Who wants to know what somebody chose.
type Tell = Rc<dyn Fn(PathBuf)>;

thread_local! {
    /// One for each dialog that is open. The last one that opened is the first one to go.
    static CHOSEN: RefCell<Vec<Tell>> = const { RefCell::new(Vec::new()) };
}

/// Hears what somebody chose, after the question about a file that is already there, and tells whoever is in this place of
/// the list.
#[implement(IFileDialogEvents, Agile = false)]
struct Ear(usize);

impl IFileDialogEvents_Impl for Ear_Impl {
    fn OnFileOk(&self, dialog: Ref<IFileDialog>) -> Result<()> {
        let chosen = CHOSEN.with_borrow(|all| all.get(self.0).cloned());
        let path = dialog.ok().and_then(|d| unsafe { d.GetResult() }).ok().and_then(|i| item_path(&i));
        if let (Some(tell), Some(p)) = (chosen, path) {
            tell(p);
        }
        Ok(())
    }

    fn OnFolderChanging(&self, _: Ref<IFileDialog>, _: Ref<IShellItem>) -> Result<()> {
        Ok(())
    }

    fn OnFolderChange(&self, _: Ref<IFileDialog>) -> Result<()> {
        Ok(())
    }

    fn OnSelectionChange(&self, _: Ref<IFileDialog>) -> Result<()> {
        Ok(())
    }

    fn OnShareViolation(&self, _: Ref<IFileDialog>, _: Ref<IShellItem>) -> Result<FDE_SHAREVIOLATION_RESPONSE> {
        Ok(FDESVR_DEFAULT)
    }

    fn OnTypeChange(&self, _: Ref<IFileDialog>) -> Result<()> {
        Ok(())
    }

    fn OnOverwrite(&self, _: Ref<IFileDialog>, _: Ref<IShellItem>) -> Result<FDE_OVERWRITE_RESPONSE> {
        Ok(FDEOR_DEFAULT)
    }
}

/// "Save as" dialog, already filled with the preferred folder, name and format. `chosen` hears the choice when it is made:
/// the dialog itself only comes back after the ones that opened later over other windows.
pub fn ask_path(owner: HWND, shared: &Shared, chosen: impl Fn(PathBuf) + 'static) {
    let (s, seq, required) = {
        let m = shared.get();
        (m.now.clone(), m.state.sequence, m.policies.locks("DefaultSaveFolder"))
    };
    let suggestion = next_path(&s, seq);
    let kinds = [
        (ImageFormat::Png, "PNG", "*.png"),
        (ImageFormat::Webp, "WebP", "*.webp"),
        (ImageFormat::Jpeg, "JPEG", "*.jpg;*.jpeg"),
        (ImageFormat::Bmp, "BMP", "*.bmp"),
    ];
    let texts: Vec<(Vec<u16>, Vec<u16>)> =
        kinds.iter().map(|(_, n, p)| (wide(&format!("{n} ({p})")), wide(p))).collect();
    let specs: Vec<COMDLG_FILTERSPEC> =
        texts.iter().map(|(n, p)| COMDLG_FILTERSPEC { pszName: pcwstr(n), pszSpec: pcwstr(p) }).collect();
    let folder = suggestion.parent().unwrap_or(&suggestion).to_path_buf();
    let _ = std::fs::create_dir_all(&folder);
    let model = shared.clone();
    let tell = Rc::new(move |p| {
        // The company may have forbidden it since the dialog opened.
        if !model.get().now.disable_save_to_disk {
            chosen(p);
        }
    });
    let place = CHOSEN.with_borrow_mut(|all| {
        all.push(tell);
        all.len() - 1
    });
    unsafe {
        let run = || -> Result<()> {
            let d: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
            d.SetFileTypes(&specs)?;
            d.SetFileTypeIndex(kinds.iter().position(|k| k.0 == s.image_format).unwrap_or(0) as u32 + 1)?;
            d.SetDefaultExtension(&HSTRING::from(s.image_format.extension()))?;
            d.SetFileName(&HSTRING::from(suggestion.file_stem().unwrap_or_default()))?;
            begin_in(&d, &folder, required)?;
            d.SetOptions(d.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT | FOS_PATHMUSTEXIST)?;
            let ear = d.Advise(&IFileDialogEvents::from(Ear(place)))?;
            let _ = d.Show(Some(owner));
            d.Unadvise(ear)
        };
        let _ = window::under_a_dialog(owner, run);
    }
    CHOSEN.with_borrow_mut(Vec::pop);
}

/// Logo of the company: a picture of a sensible size on this computer. Nothing from the network is opened.
pub fn read_logo(path: &str) -> Option<Pixels> {
    const LARGEST: u64 = 5 << 20;
    let path = paths::safe_local_image(path);
    let usable = !path.is_empty() && std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= LARGEST);
    usable.then(|| gfx::decode_image_file(Path::new(&path)).ok()).flatten()
}

pub fn ask_folder(owner: HWND, now: &Path) -> Option<PathBuf> {
    unsafe {
        let run = || -> Result<PathBuf> {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            d.SetOptions(d.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
            if let Some(f) = shell_folder(now) {
                d.SetFolder(&f)?;
            }
            d.Show(Some(owner))?;
            item_path(&d.GetResult()?).ok_or_else(windows::core::Error::empty)
        };
        window::under_a_dialog(owner, run).ok()
    }
}

pub fn ask_picture(owner: HWND) -> Option<PathBuf> {
    unsafe {
        let name = wide(t(T::Pictures));
        let spec = [COMDLG_FILTERSPEC { pszName: pcwstr(&name), pszSpec: w!("*.png;*.jpg;*.jpeg;*.bmp;*.webp;*.ico") }];
        let run = || -> Result<PathBuf> {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            d.SetFileTypes(&spec)?;
            d.SetOptions(d.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST)?;
            d.Show(Some(owner))?;
            item_path(&d.GetResult()?).ok_or_else(windows::core::Error::empty)
        };
        window::under_a_dialog(owner, run).ok()
    }
}

/// Asks a window to close as soon as it is idle.
pub fn post_close(h: HWND) {
    unsafe {
        let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

/// Sends a timer event to a window as soon as it is idle: how a dialog delivers its answer. It is there before anything
/// that somebody types after the dialog, and a timer of Windows would not be.
pub fn ring(h: HWND, timer: u32) {
    unsafe {
        let _ = PostMessageW(Some(h), WM_TIMER, WPARAM(timer as usize), LPARAM(0));
    }
}

// ---- Shell --------------------------------------------------------------------------------------------------------

/// Opens a web page in the browser. Anything that is not http(s) is refused.
pub fn open_link(url: &str) -> bool {
    match crate::overlay::web_address(url) {
        Some(u) => shell_open(u),
        None => false,
    }
}

pub fn open_folder(p: &Path) -> bool {
    let _ = std::fs::create_dir_all(p);
    // With the final bar, or Windows could open a program with the same name that is beside the folder.
    p.is_dir() && shell_open(&p.join("").to_string_lossy())
}

fn shell_open(target: &str) -> bool {
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL).0
            as isize
            > 32
    }
}

pub fn show_in_folder(p: &Path) -> bool {
    unsafe {
        let pidl = ILCreateFromPathW(&HSTRING::from(p.as_os_str()));
        if pidl.is_null() {
            return false;
        }
        let ok = SHOpenFolderAndSelectItems(pidl, None, 0).is_ok();
        ILFree(Some(pidl));
        ok
    }
}

/// Drags a file to another program. Returns true when it was dropped somewhere.
pub fn drag_file(owner: HWND, p: &Path) -> bool {
    unsafe {
        let run = || -> Result<bool> {
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(p.as_os_str()), None)?;
            let data: IDataObject = item.BindToHandler(None, &BHID_DataObject)?;
            let done = SHDoDragDrop(Some(owner), &data, None::<&IDropSource>, DROPEFFECT_COPY)?;
            Ok(done != DROPEFFECT_NONE)
        };
        run().unwrap_or(false)
    }
}

/// The discreet sound Windows uses for notices.
pub fn play_sound() {
    unsafe {
        let _ = windows::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONASTERISK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(alpha: bool) -> Pixels {
        let mut px = Pixels::new(37, 21);
        for (i, p) in px.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let a = if alpha && i % 3 == 0 { 0 } else { 255 };
            p.copy_from_slice(if a == 0 { &[0, 0, 0, 0] } else { &[1, 2, 3, 255] });
            if a == 255 {
                p[0] = (i % 251) as u8;
            }
        }
        px
    }

    #[test]
    fn logos_are_local_and_small() {
        gfx::init_com();
        let folder = std::env::temp_dir().join(format!("atlas-logo-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let read = |name: &str| read_logo(&folder.join(name).to_string_lossy()).map(|px| (px.w, px.h));
        let mut png = encode(&picture(true), ImageFormat::Png, 90).unwrap();
        std::fs::write(folder.join("logo.png"), &png).unwrap();
        assert_eq!(read("logo.png"), Some((37, 21)));
        // What comes after the end of a PNG is ignored by the decoder: only the size refuses this one.
        png.resize((5 << 20) + 1, 0);
        std::fs::write(folder.join("large.png"), &png).unwrap();
        assert_eq!(read("large.png"), None);
        std::fs::write(folder.join("text.png"), "not a picture").unwrap();
        assert_eq!(read("text.png"), None);
        assert_eq!(read("missing.png"), None);
        assert_eq!(read(""), None);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_company_decides_where_saving_begins() {
        gfx::init_com();
        let root = std::env::temp_dir().join(format!("atlas-begin-{}", std::process::id()));
        let [last, company] = ["last", "company"].map(|name| {
            std::fs::create_dir_all(root.join(name)).unwrap();
            // The temporary folder can have a short name, such as RUNNER~1, and the dialog answers with the whole one.
            item_path(&shell_folder(&root.join(name)).unwrap()).unwrap()
        });
        let begins = |required: bool| unsafe {
            let d: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).unwrap();
            // Where the person was the last time.
            d.SetFolder(&shell_folder(&last).unwrap()).unwrap();
            begin_in(&d, &company, required).unwrap();
            item_path(&d.GetFolder().unwrap()).unwrap()
        };
        assert_eq!(begins(false), last);
        assert_eq!(begins(true), company);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn lossless_formats_keep_every_pixel() {
        gfx::init_com();
        for alpha in [false, true] {
            let px = picture(alpha);
            assert_eq!(gfx::decode_image(&encode(&px, ImageFormat::Png, 90).unwrap()).unwrap(), px);
            // Read back with the decoder of the same crate: the one of Windows is an optional component.
            let webp = encode(&px, ImageFormat::Webp, 90).unwrap();
            let mut d = image_webp::WebPDecoder::new(std::io::Cursor::new(&webp)).unwrap();
            assert_eq!(d.dimensions(), (37, 21));
            assert_eq!(d.has_alpha(), alpha);
            let mut out = vec![0; d.output_buffer_size().unwrap()];
            d.read_image(&mut out).unwrap();
            let n = if alpha { 4 } else { 3 };
            for (got, want) in out.chunks_exact(n).zip(px.data.as_chunks::<4>().0) {
                assert_eq!([got[2], got[1], got[0]], want[..3]);
            }
        }
        let bmp = gfx::decode_image(&encode(&picture(false), ImageFormat::Bmp, 90).unwrap()).unwrap();
        assert_eq!(bmp, picture(false));
    }

    #[test]
    fn saves_by_extension_and_reports_errors() {
        gfx::init_com();
        let dir = std::env::temp_dir().join(format!("atlas-save-{}", std::process::id()));
        let px = picture(false);
        for (name, magic) in
            [("a.png", &b"\x89PNG"[..]), ("b.jpg", &b"\xFF\xD8"[..]), ("c.webp", &b"RIFF"[..]), ("d.bmp", &b"BM"[..])]
        {
            let p = dir.join("sub").join(name);
            save(&px, None, &p, 90).unwrap();
            assert!(std::fs::read(&p).unwrap().starts_with(magic), "{name}");
        }
        assert!(save(&px, None, Path::new("Z:\\?*\\x.png"), 90).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn links_must_be_web_pages() {
        assert!(!open_link("file:///C:/Windows/System32/calc.exe"));
        assert!(!open_link("calc.exe"));
    }

    #[test]
    fn knows_pictures() {
        assert!(
            is_picture(Path::new("C:\\x\\A.PNG")) && !is_picture(Path::new("a.exe")) && !is_picture(Path::new("png"))
        );
    }
}
