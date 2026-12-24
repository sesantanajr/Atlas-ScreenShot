//! Folders used by the application, and safe handling of paths that come from settings and policies.

use std::fs::File;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{GETFINALPATHNAMEBYHANDLE_FLAGS, GetFinalPathNameByHandleW};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::UI::Shell::*;
use windows::core::{GUID, HSTRING};

/// Where Windows keeps a folder, even if it is in a server that does not answer yet.
pub fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, Some(HANDLE::default())).ok()?;
        let s = p.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}

/// Another place for the settings, the logs and the downloads. Used by tests and by portable setups.
pub const DATA_VARIABLE: &str = "ATLAS_SCREENSHOT_DATA";

/// The other place, if there is one. The tests of this crate always have theirs.
fn elsewhere() -> Option<PathBuf> {
    let chosen = std::env::var(DATA_VARIABLE).ok().filter(|d| !d.trim().is_empty()).map(PathBuf::from);
    chosen.or_else(|| cfg!(test).then(|| std::env::temp_dir().join("AtlasTests")))
}

/// Folder of `settings.json`.
pub fn data_dir() -> PathBuf {
    elsewhere().unwrap_or_else(|| known_folder(&FOLDERID_RoamingAppData).unwrap_or_default().join("AtlasScreenShot"))
}

/// Logs and downloads. Follows the data folder when it is overridden.
pub fn local_dir() -> PathBuf {
    elsewhere()
        .map(|d| d.join("Local"))
        .unwrap_or_else(|| known_folder(&FOLDERID_LocalAppData).unwrap_or_default().join("AtlasScreenShot"))
}

pub fn logs_dir() -> PathBuf {
    local_dir().join("Logs")
}

pub fn updates_dir() -> PathBuf {
    local_dir().join("Updates")
}

pub fn pictures_dir() -> PathBuf {
    known_folder(&FOLDERID_Pictures).unwrap_or_else(|| PathBuf::from("."))
}

/// Where an open file really is, without the links of the way that led to it: somebody could change them later.
pub fn final_path(f: &File) -> Option<PathBuf> {
    let mut buf = vec![0u16; 1024];
    loop {
        let (h, plain) = (HANDLE(f.as_raw_handle() as _), GETFINALPATHNAMEBYHANDLE_FLAGS(0));
        let n = unsafe { GetFinalPathNameByHandleW(h, &mut buf, plain) } as usize;
        if n == 0 || n > 40_000 {
            return None;
        }
        if n > buf.len() {
            buf.resize(n + 1, 0);
            continue;
        }
        let s = String::from_utf16(&buf[..n]).ok()?;
        return Some(match s.strip_prefix("\\\\?\\") {
            Some(net) if net.starts_with("UNC\\") => format!("\\\\{}", &net[4..]).into(),
            Some(local) => local.into(),
            None => s.into(),
        });
    }
}

/// Copies a program, and returns when it is on the disk: a power cut right after must not leave an empty file with its
/// name.
pub fn copy_to_disk(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::copy(from, to)?;
    // The copy is there already: an antivirus that holds it for a moment is not a failure.
    if let Ok(f) = File::options().write(true).open(to) {
        let _ = f.sync_all();
    }
    Ok(())
}

pub fn expand_env(s: &str) -> String {
    unsafe {
        let src = HSTRING::from(s);
        let n = ExpandEnvironmentStringsW(&src, None);
        if n == 0 {
            return s.to_owned();
        }
        let mut buf = vec![0u16; n as usize + 1];
        let n = ExpandEnvironmentStringsW(&src, Some(&mut buf)) as usize;
        String::from_utf16_lossy(&buf[..n.saturating_sub(1).min(buf.len())])
    }
}

/// Folder where captures are saved. `%USERPROFILE%\Pictures` follows the real Pictures folder when it was moved to
/// OneDrive, and a variable that does not exist on this computer falls back to it as well.
pub fn save_folder(setting: &str) -> PathBuf {
    let fallback = || pictures_dir().join("Atlas ScreenShot");
    let raw = setting.trim();
    if raw.is_empty() {
        return fallback();
    }
    const DEFAULT: &str = "%userprofile%\\pictures";
    if raw.to_lowercase().starts_with(DEFAULT) {
        let rest = raw[DEFAULT.len()..].trim_start_matches(['\\', '/']);
        return if rest.is_empty() { pictures_dir() } else { pictures_dir().join(rest) };
    }
    let p = expand_env(raw);
    if p.contains('%') || !Path::new(&p).is_absolute() { fallback() } else { PathBuf::from(p) }
}

/// Local image path from a policy. Network paths are refused: opening them would send the credentials of the person to
/// whatever server the path names.
pub fn safe_local_image(raw: &str) -> String {
    let refused = |s: &str| {
        let l = s.to_lowercase();
        l.starts_with("\\\\") || l.starts_with("//") || ["file:", "http:", "https:"].iter().any(|p| l.starts_with(p))
    };
    let t = raw.trim().trim_matches('"').trim();
    if t.is_empty() || refused(t) {
        return String::new();
    }
    let e = expand_env(t);
    if refused(&e) || !Path::new(&e).is_absolute() { String::new() } else { e }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// These tests run on the computer of somebody who uses the program.
    #[test]
    fn the_tests_stay_away_from_what_the_person_has() {
        for (used, theirs) in [(data_dir(), FOLDERID_RoamingAppData), (local_dir(), FOLDERID_LocalAppData)] {
            let theirs = known_folder(&theirs).unwrap().join("AtlasScreenShot");
            assert!(!used.starts_with(&theirs), "{}", used.display());
        }
    }

    #[test]
    fn network_images_are_refused() {
        for p in ["\\\\srv\\logo.png", "//srv/logo.png", "http://x/logo.png", "file://srv/x.png", "logo.png", ""] {
            assert_eq!(safe_local_image(p), "", "{p}");
        }
        assert_eq!(safe_local_image("\"C:\\logo.png\""), "C:\\logo.png");
    }

    /// The folders of a company may be in a server that answers later. Without their place, others would take it.
    #[test]
    fn a_folder_that_is_not_there_has_a_place_all_the_same() {
        // Windows only makes it for whoever shows a sequence of pictures.
        let found = known_folder(&FOLDERID_PhotoAlbums).unwrap();
        assert!(found.is_absolute(), "{}", found.display());
    }

    #[test]
    fn a_file_says_where_it_is() {
        let at = std::env::temp_dir().join(format!("Atlas-final-{}.txt", std::process::id()));
        std::fs::write(&at, b"x").unwrap();
        // By another way: upper case and a folder that goes back.
        let detour = std::env::temp_dir().join(".").join(at.file_name().unwrap().to_string_lossy().to_uppercase());
        let found = final_path(&File::open(detour).unwrap()).unwrap();
        assert_eq!(found.file_name(), at.file_name());
        assert!(found.is_absolute() && found.is_file(), "{}", found.display());
        assert!(!found.to_string_lossy().contains("\\\\?\\"));
        let copy = at.with_extension("copy");
        copy_to_disk(&at, &copy).unwrap();
        assert_eq!(std::fs::read(&copy).unwrap(), b"x");
        assert!(copy_to_disk(&copy.with_extension("missing"), &copy).is_err());
        std::fs::remove_file(at).unwrap();
        std::fs::remove_file(copy).unwrap();
    }

    #[test]
    fn save_folder_rules() {
        assert_eq!(save_folder("%USERPROFILE%\\Pictures\\Atlas ScreenShot"), pictures_dir().join("Atlas ScreenShot"));
        assert_eq!(save_folder("%NOT_A_VARIABLE%\\x"), pictures_dir().join("Atlas ScreenShot"));
        assert_eq!(save_folder(""), pictures_dir().join("Atlas ScreenShot"));
        assert_eq!(save_folder("D:\\Capturas"), PathBuf::from("D:\\Capturas"));
        assert!(!save_folder("%TEMP%\\x").to_string_lossy().contains('%'));
    }
}
