//! HTTPS through WinHTTP: uses the proxy and the certificates configured in Windows, and works as SYSTEM.

use std::ffi::c_void;
use std::io::Write;
use std::path::Path;

use windows::Win32::Foundation::{ERROR_CANCELLED, GetLastError};
use windows::Win32::Networking::WinHttp::*;
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

/// What the updater needs from the network; tests use a fake one.
pub trait Fetch {
    /// Address reached after following the redirects, whatever the status of the final page.
    fn final_url(&self, url: &str) -> Result<String, NetError>;
    fn get_text(&self, url: &str) -> Result<String, NetError>;
    /// Downloads to a file, reporting (received, total).
    fn download(
        &self,
        url: &str,
        to: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
    ) -> Result<(), NetError>;
}

#[derive(Clone, Debug, PartialEq)]
pub enum NetError {
    Status(u32),
    Cancelled,
    Other(String),
}

impl std::fmt::Display for NetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NetError::Status(s) => write!(f, "HTTP {s}"),
            NetError::Cancelled => f.write_str("cancelled"),
            NetError::Other(s) => f.write_str(s),
        }
    }
}

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn last(what: &str) -> NetError {
    let e = unsafe { GetLastError() };
    if e == ERROR_CANCELLED {
        return NetError::Cancelled;
    }
    // WinHTTP errors are not in the system message table.
    let known = match e.0 {
        12002 => "timeout",
        12007 => "server name not found",
        12029 => "could not connect",
        12030 => "connection interrupted",
        12175 => "TLS failure",
        12180 => "proxy detection failed",
        _ => "",
    };
    NetError::Other(format!("{what}: {known} ({})", e.0))
}

pub struct WinHttp {
    session: Handle,
}

// The session handle may be used from any thread.
unsafe impl Send for WinHttp {}
unsafe impl Sync for WinHttp {}

struct Response {
    request: Handle,
    _connection: Handle,
    status: u32,
}

impl WinHttp {
    pub fn new(agent: &str) -> Result<WinHttp, NetError> {
        unsafe {
            let h = WinHttpOpen(
                &HSTRING::from(agent),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            );
            if h.is_null() {
                return Err(last("WinHttpOpen"));
            }
            let s = Handle(h);
            let _ = WinHttpSetTimeouts(s.0, 15_000, 20_000, 30_000, 60_000);
            let protocols = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3;
            if set_option(s.0, WINHTTP_OPTION_SECURE_PROTOCOLS, protocols).is_err() {
                // Older Windows 10 without TLS 1.3
                let _ = set_option(s.0, WINHTTP_OPTION_SECURE_PROTOCOLS, WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2);
            }
            Ok(WinHttp { session: s })
        }
    }

    fn send(&self, verb: PCWSTR, url: &str) -> Result<Response, NetError> {
        let rest = url.strip_prefix("https://").ok_or_else(|| NetError::Other("only HTTPS is allowed".into()))?;
        let (authority, path) = rest.find('/').map_or((rest, "/"), |i| (&rest[..i], &rest[i..]));
        let (host, port) = match authority.rsplit_once(':') {
            Some((h, p)) => (h, p.parse().map_err(|_| NetError::Other("invalid port".into()))?),
            None => (authority, 443u16),
        };
        unsafe {
            let c = WinHttpConnect(self.session.0, &HSTRING::from(host), port, 0);
            if c.is_null() {
                return Err(last("WinHttpConnect"));
            }
            let c = Handle(c);
            let r = WinHttpOpenRequest(
                c.0,
                verb,
                &HSTRING::from(path),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            );
            if r.is_null() {
                return Err(last("WinHttpOpenRequest"));
            }
            let r = Handle(r);
            // Never from HTTPS to HTTP.
            let _ =
                set_option(r.0, WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP);
            WinHttpSendRequest(r.0, None, None, 0, 0, 0).map_err(|_| last("send"))?;
            WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(|_| last("receive"))?;
            let mut status = 0u32;
            let mut len = 4u32;
            WinHttpQueryHeaders(
                r.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(&mut status as *mut _ as _),
                &mut len,
                std::ptr::null_mut(),
            )
            .map_err(|_| last("status"))?;
            Ok(Response { request: r, _connection: c, status })
        }
    }
}

unsafe fn set_option(h: *mut c_void, option: u32, value: u32) -> windows::core::Result<()> {
    unsafe { WinHttpSetOption(Some(h), option, Some(&value.to_le_bytes())) }
}

impl Response {
    fn ok(self) -> Result<Response, NetError> {
        if (200..300).contains(&self.status) { Ok(self) } else { Err(NetError::Status(self.status)) }
    }

    fn length(&self) -> Option<u64> {
        let mut buf = [0u16; 32];
        let mut len = size_of_val(&buf) as u32;
        unsafe {
            WinHttpQueryHeaders(
                self.request.0,
                WINHTTP_QUERY_CONTENT_LENGTH,
                PCWSTR::null(),
                Some(buf.as_mut_ptr() as _),
                &mut len,
                std::ptr::null_mut(),
            )
            .ok()?;
        }
        String::from_utf16_lossy(&buf[..len as usize / 2]).trim().parse().ok()
    }

    fn read(&self, buf: &mut [u8]) -> Result<usize, NetError> {
        let mut n = 0;
        unsafe {
            WinHttpReadData(self.request.0, buf.as_mut_ptr() as _, buf.len() as u32, &mut n)
                .map_err(|_| last("read"))?;
        }
        Ok(n as usize)
    }
}

/// A text from the address of the updates. The PowerShell of Windows writes files in UTF-16, or in UTF-8 with a byte
/// order mark, and 1.x accepted both.
fn text(bytes: &[u8]) -> String {
    let utf16 = |bytes: &[u8], order: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes.as_chunks().0.iter().copied().map(order).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] | rest => String::from_utf8_lossy(rest).into_owned(),
    }
}

impl Fetch for WinHttp {
    fn final_url(&self, url: &str) -> Result<String, NetError> {
        let r = self.send(w!("HEAD"), url)?;
        let mut buf = vec![0u16; 4096];
        let mut len = (buf.len() * 2) as u32;
        unsafe {
            WinHttpQueryOption(r.request.0, WINHTTP_OPTION_URL, Some(buf.as_mut_ptr() as _), &mut len)
                .map_err(|_| last("url"))?;
        }
        let s = PWSTR(buf.as_mut_ptr());
        Ok(unsafe { s.to_string() }.unwrap_or_default())
    }

    fn get_text(&self, url: &str) -> Result<String, NetError> {
        let r = self.send(w!("GET"), url)?.ok()?;
        let mut out = Vec::new();
        let mut buf = [0u8; 16384];
        loop {
            let n = r.read(&mut buf)?;
            if n == 0 {
                break;
            }
            out.extend_from_slice(&buf[..n]);
            if out.len() > 4 << 20 {
                return Err(NetError::Other("answer too large".into()));
            }
        }
        Ok(text(&out))
    }

    fn download(
        &self,
        url: &str,
        to: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
    ) -> Result<(), NetError> {
        let io = |e: std::io::Error| NetError::Other(e.to_string());
        let r = self.send(w!("GET"), url)?.ok()?;
        let total = r.length();
        let mut f = std::fs::File::create(to).map_err(io)?;
        let mut buf = vec![0u8; 1 << 17];
        let mut done = 0u64;
        loop {
            let n = r.read(&mut buf)?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n]).map_err(io)?;
            done += n as u64;
            if !progress(done, total) {
                return Err(NetError::Cancelled);
            }
        }
        if total.is_some_and(|t| t != done) {
            return Err(NetError::Other(format!("incomplete download ({done} of {} bytes)", total.unwrap())));
        }
        f.sync_all().map_err(io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::expected_hash;

    /// A company that makes SHA256SUMS.txt again on its own server, with the PowerShell of Windows.
    #[test]
    fn reads_the_encodings_of_windows_powershell() {
        let list = format!("{}  Atlas-ScreenShot-9.0.0-x64.msi\r\n", "ab".repeat(32));
        let utf16 = |order: fn(u16) -> [u8; 2]| "\u{feff}".encode_utf16().chain(list.encode_utf16()).flat_map(order);
        for (name, bytes) in [
            ("UTF-8", list.clone().into_bytes()),
            ("UTF-8 with a byte order mark", format!("\u{feff}{list}").into_bytes()),
            ("UTF-16", utf16(u16::to_le_bytes).collect()),
            ("UTF-16, big end first", utf16(u16::to_be_bytes).collect()),
        ] {
            assert_eq!(expected_hash(&text(&bytes), "Atlas-ScreenShot-9.0.0-x64.msi"), Some(vec![0xAB; 32]), "{name}");
        }
        assert_eq!((text(b""), text(b"\xFF\xFE"), text(b"\xFF\xFEa")), (String::new(), String::new(), String::new()));
    }
}
