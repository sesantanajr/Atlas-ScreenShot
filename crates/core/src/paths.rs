//! Folders used by the application, and safe handling of paths that come from settings and policies.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::UI::Shell::*;
use windows::core::{GUID, HSTRING};

pub fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, Some(HANDLE::default())).ok()?;
        let s = p.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}

/// Folder of `settings.json`. The environment variable is used by tests and by portable setups.
pub fn data_dir() -> PathBuf {
    match std::env::var("ATLAS_SCREENSHOT_DATA") {
        Ok(d) if !d.trim().is_empty() => PathBuf::from(d),
        _ => known_folder(&FOLDERID_RoamingAppData).unwrap_or_default().join("AtlasScreenShot"),
    }
}

/// Logs and downloads. Follows the data folder when it is overridden.
pub fn local_dir() -> PathBuf {
    match std::env::var("ATLAS_SCREENSHOT_DATA") {
        Ok(d) if !d.trim().is_empty() => PathBuf::from(d).join("Local"),
        _ => known_folder(&FOLDERID_LocalAppData).unwrap_or_default().join("AtlasScreenShot"),
    }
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

    #[test]
    fn network_images_are_refused() {
        for p in ["\\\\srv\\logo.png", "//srv/logo.png", "http://x/logo.png", "file://srv/x.png", "logo.png", ""] {
            assert_eq!(safe_local_image(p), "", "{p}");
        }
        assert_eq!(safe_local_image("\"C:\\logo.png\""), "C:\\logo.png");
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
