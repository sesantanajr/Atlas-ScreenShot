//! What this process is allowed to do, and objects of Windows that only some people can use.

use std::ffi::c_void;
use std::path::Path;

use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows::Win32::Security::*;
use windows::Win32::Storage::FileSystem::CreateDirectoryW;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::HSTRING;

/// Runs with the rights of an administrator.
pub fn is_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut e = TOKEN_ELEVATION::default();
        let mut n = 0;
        let size = size_of::<TOKEN_ELEVATION>() as u32;
        let r = GetTokenInformation(token, TokenElevation, Some(&mut e as *mut _ as *mut c_void), size, &mut n);
        let _ = CloseHandle(token);
        r.is_ok() && e.TokenIsElevated != 0
    }
}

/// Who may use an object, in the text form of Windows (SDDL).
pub struct Security(PSECURITY_DESCRIPTOR);

impl Security {
    pub fn new(sddl: &str) -> Option<Security> {
        let mut sd = PSECURITY_DESCRIPTOR::default();
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(&HSTRING::from(sddl), SDDL_REVISION_1, &mut sd, None)
                .ok()?;
        }
        Some(Security(sd))
    }

    pub fn descriptor(&self) -> PSECURITY_DESCRIPTOR {
        self.0
    }

    /// Only valid while this object exists.
    pub fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0.0,
            bInheritHandle: false.into(),
        }
    }
}

impl Drop for Security {
    fn drop(&mut self) {
        unsafe {
            let _ = LocalFree(Some(HLOCAL(self.0.0)));
        }
    }
}

/// New folder that only administrators and the system can open, whatever the folder where it is allows.
pub fn create_private_dir(p: &Path) -> std::io::Result<()> {
    let only_admins = Security::new("D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)").ok_or_else(std::io::Error::last_os_error)?;
    let sa = only_admins.attributes();
    unsafe { CreateDirectoryW(&HSTRING::from(p.as_os_str()), Some(&sa)) }.map_err(|_| std::io::Error::last_os_error())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_private_folder_is_closed_to_everybody_else() {
        let dir = std::env::temp_dir().join(format!("atlas-private-{}", std::process::id()));
        create_private_dir(&dir).unwrap();
        assert_eq!(create_private_dir(&dir).unwrap_err().kind(), std::io::ErrorKind::AlreadyExists);
        let written = std::fs::write(dir.join("x"), b"x");
        if is_elevated() {
            written.unwrap();
        } else {
            assert_eq!(written.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
            assert!(std::fs::read_dir(&dir).is_err());
        }
        // Its owner may still give the rights back, to be able to delete it.
        let icacls = std::process::Command::new("icacls").arg(&dir).args(["/reset", "/t", "/q"]).output().unwrap();
        assert!(icacls.status.success());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
