//! Rules of the updater. The way a release is found and verified is a contract with every version already installed:
//! 1.x looks for exactly these addresses and file names (see docs/MIGRACAO-1X-PARA-2X.md).

use std::fs::File;
use std::io::{Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::http::{Fetch, NetError};
use crate::settings::{Settings, UpdateMode};
use crate::time::{Date, TICKS_PER_SECOND};
use crate::version::Version;
use crate::{crypto, paths, rights};

pub const DEFAULT_REPO: &str = "sesantanajr/Atlas-ScreenShot";
const HOUR: i64 = 3600 * TICKS_PER_SECOND;

/// Where the releases are published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// Base address, without the final slash.
    pub base: String,
    /// "owner/repository" when it is GitHub.
    pub slug: Option<String>,
}

impl Default for Source {
    fn default() -> Source {
        Source::github(DEFAULT_REPO)
    }
}

impl Source {
    fn github(slug: &str) -> Source {
        Source { base: format!("https://github.com/{slug}"), slug: Some(slug.into()) }
    }

    /// Accepts nothing (the official repository), "owner/repository" or an HTTPS address.
    pub fn parse(raw: &str) -> Option<Source> {
        let raw = raw.trim().trim_end_matches('/');
        if raw.is_empty() {
            return Some(Source::default());
        }
        let part = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b));
        let slug = |s: &str| s.split_once('/').is_some_and(|(a, b)| part(a) && part(b));
        if !raw.contains("://") {
            return slug(raw).then(|| Source::github(raw));
        }
        let lower = raw.to_ascii_lowercase();
        let rest = raw.get("https://".len()..).filter(|_| lower.starts_with("https://"))?;
        let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
        let clean = |s: &str| !s.contains(|c: char| c.is_whitespace() || c.is_control() || "@?#\\\"<>".contains(c));
        let (name, port) = host.rsplit_once(':').map_or((host, None), |(h, p)| (h, Some(p)));
        if !part(name) || port.is_some_and(|p| p.parse::<u16>().is_err()) || !clean(path) {
            return None;
        }
        match name.to_ascii_lowercase().as_str() {
            "api.github.com" => None,
            "github.com" | "www.github.com" => slug(path).then(|| Source::github(path)),
            _ => Some(Source { base: format!("https://{rest}"), slug: None }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Package {
    /// Installed for the whole computer.
    Msi,
    /// Portable copy or installed for one person.
    Portable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    base: String,
}

impl Release {
    pub fn new(source: &Source, version: &str) -> Release {
        Release { version: version.trim_start_matches(['v', 'V']).into(), base: source.base.clone() }
    }

    pub fn page(&self) -> String {
        format!("{}/releases/tag/v{}", self.base, self.version)
    }

    pub fn file_name(&self, p: Package) -> String {
        match p {
            Package::Msi => format!("Atlas-ScreenShot-{}-x64.msi", self.version),
            Package::Portable => format!("Atlas-ScreenShot-{}-portable-x64.zip", self.version),
        }
    }

    pub fn url(&self, file: &str) -> String {
        format!("{}/releases/download/v{}/{file}", self.base, self.version)
    }
}

/// Version in the address of a release page; only stable releases count.
pub fn version_from_url(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?.trim_end_matches('/');
    let i = path.to_ascii_lowercase().rfind("/releases/tag/")?;
    let tag = &path[i + "/releases/tag/".len()..];
    Version::stable(tag).map(|_| tag.trim_start_matches(['v', 'V']).to_owned())
}

/// Highest stable release in an answer of the GitHub API (one release or a list).
pub fn version_from_api(json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let list = match v {
        serde_json::Value::Array(a) => a,
        o => vec![o],
    };
    list.iter()
        .filter(|r| r["draft"] != true && r["prerelease"] != true)
        .filter_map(|r| r["tag_name"].as_str())
        .filter_map(|t| Some((Version::stable(t)?, t.trim().trim_start_matches(['v', 'V']).to_owned())))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|x| x.1)
}

/// Hash of a file in a SHA256SUMS.txt.
pub fn expected_hash(sums: &str, file: &str) -> Option<Vec<u8>> {
    sums.lines().find_map(|l| {
        let (hash, name) = l.trim().split_once(char::is_whitespace)?;
        let name = name.trim_start();
        let name = name.strip_prefix('*').unwrap_or(name).trim();
        let hash = crypto::unhex(hash).filter(|h| h.len() == 32)?;
        name.eq_ignore_ascii_case(file).then_some(hash)
    })
}

/// Public keys built into this program.
pub fn trusted_keys() -> Vec<Vec<u8>> {
    include_str!("../update-keys.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| crypto::unhex(l.split_whitespace().next()?))
        .filter(|k| k.len() == 64)
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateError {
    /// Worth trying again later.
    Network(String),
    /// The release does not have the expected files, or they do not match: trying again will not help.
    Verification(String),
    Cancelled,
    /// Installer or file system failure. The flag says if it is worth trying again.
    Install(String, bool),
}

impl UpdateError {
    pub fn retryable(&self) -> bool {
        match self {
            UpdateError::Network(_) => true,
            UpdateError::Install(_, r) => *r,
            _ => false,
        }
    }
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UpdateError::Network(s) | UpdateError::Verification(s) | UpdateError::Install(s, _) => f.write_str(s),
            UpdateError::Cancelled => f.write_str("cancelled"),
        }
    }
}

fn network(e: NetError) -> UpdateError {
    match e {
        NetError::Cancelled => UpdateError::Cancelled,
        e => UpdateError::Network(e.to_string()),
    }
}

/// Newest published release.
pub fn latest(net: &dyn Fetch, source: &Source) -> Result<Release, UpdateError> {
    // The redirect of /releases/latest has no request limit and also exists in compatible servers.
    let first = net.final_url(&format!("{}/releases/latest", source.base));
    if let Ok(url) = &first
        && let Some(v) = version_from_url(url)
    {
        return Ok(Release::new(source, &v));
    }
    if let Some(slug) = &source.slug {
        let json = net.get_text(&format!("https://api.github.com/repos/{slug}/releases/latest")).map_err(network)?;
        if let Some(v) = version_from_api(&json) {
            return Ok(Release::new(source, &v));
        }
    }
    Err(match first {
        Err(e) => network(e),
        Ok(_) => UpdateError::Network("no published release was found".into()),
    })
}

/// Verified package. The file stays open without write access for others, so what was checked is what is installed.
#[derive(Debug)]
pub struct Download {
    pub file: File,
    pub path: PathBuf,
    pub folder: PathBuf,
}

pub fn download(
    net: &dyn Fetch,
    release: &Release,
    package: Package,
    folder: &Path,
    keys: &[Vec<u8>],
    progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
) -> Result<Download, UpdateError> {
    use std::os::windows::fs::OpenOptionsExt;
    if Version::stable(&release.version).is_none() {
        return Err(UpdateError::Verification("only stable releases are installed".into()));
    }
    let name = release.file_name(package);
    let folder = new_folder(folder, &release.version).map_err(|e| UpdateError::Install(e.to_string(), true))?;
    let result = (|| {
        let sums = net.get_text(&release.url("SHA256SUMS.txt")).map_err(network)?;
        if !keys.is_empty() {
            let sig = net.get_text(&release.url("SHA256SUMS.txt.sig")).map_err(|e| match e {
                NetError::Status(404) => UpdateError::Verification("the release is not signed".into()),
                e => network(e),
            })?;
            let sig = crypto::unhex(&sig).unwrap_or_default();
            if !keys.iter().any(|k| crypto::verify(k, sums.as_bytes(), &sig)) {
                return Err(UpdateError::Verification("the signature of the release is not valid".into()));
            }
        }
        let expected = expected_hash(&sums, &name)
            .ok_or_else(|| UpdateError::Verification(format!("SHA256SUMS.txt does not mention {name}")))?;
        let path = folder.join(&name);
        net.download(&release.url(&name), &path, progress).map_err(network)?;
        const READ_ONLY: u32 = 1; // FILE_SHARE_READ
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(READ_ONLY)
            .open(&path)
            .map_err(|e| UpdateError::Install(e.to_string(), true))?;
        let actual = crypto::sha256_reader(&mut file).map_err(|e| UpdateError::Install(e.to_string(), true))?;
        if actual[..] != expected[..] {
            return Err(UpdateError::Verification(format!("SHA-256 of {name} does not match")));
        }
        file.seek(SeekFrom::Start(0)).map_err(|e| UpdateError::Install(e.to_string(), true))?;
        // Whoever installs it opens it again by its name, which must lead to this same file.
        let path = paths::final_path(&file).unwrap_or(path);
        let folder = path.parent().unwrap_or(&folder).to_owned();
        Ok(Download { file, path, folder })
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&folder);
    }
    result
}

/// Creates a folder that did not exist: a download never mixes with another one. What an administrator is about to run
/// is out of reach of the other programs of the same person.
fn new_folder(root: &Path, version: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(root)?;
    let start = crate::time::now_ticks();
    let private = rights::is_elevated();
    for i in 0.. {
        let folder = root.join(format!("{version}-{:x}", start + i));
        match if private { rights::create_private_dir(&folder) } else { std::fs::create_dir(&folder) } {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && i < 100 => {}
            r => return r.map(|_| folder),
        }
    }
    unreachable!()
}

/// Deletes downloads left behind by earlier updates.
pub fn clean_downloads(root: &Path) {
    let Ok(list) = std::fs::read_dir(root) else { return };
    for e in list.flatten() {
        let old =
            e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a.as_secs() > 86_400));
        if old && e.path().is_dir() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Automatic checks are on and the interval has passed. A date in the future (clock corrected backwards) does not block
/// the checks for ever.
pub fn check_is_due(s: &Settings, now: Date) -> bool {
    if !s.enable_auto_update || matches!(s.auto_update_mode, UpdateMode::Off | UpdateMode::Manual) {
        return false;
    }
    match Date::parse_iso(&s.last_update_check_utc) {
        None => true,
        Some(last) => {
            let passed = now.ticks() - last.ticks();
            passed < -HOUR || passed >= s.update_check_interval_hours as i64 * HOUR
        }
    }
}

/// A version that failed is tried again at most every 12 hours; a new version at once.
pub fn attempt_is_due(s: &Settings, version: &str, now: Date) -> bool {
    if !s.last_attempted_auto_update_version.eq_ignore_ascii_case(version) {
        return true;
    }
    Date::parse_iso(&s.last_attempted_auto_update_utc)
        .is_none_or(|t| !(-HOUR..=12 * HOUR).contains(&(now.ticks() - t.ticks())))
}

/// Meaning of a msiexec exit code: (installed, worth trying again).
pub fn msi_result(code: u32) -> (bool, bool) {
    match code {
        0 | 3010 | 1641 => (true, false),
        1618 | 1603 => (false, true),
        _ => (false, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[test]
    fn sources() {
        let ok = |s: &str| Source::parse(s).unwrap();
        assert_eq!(ok("").base, "https://github.com/sesantanajr/Atlas-ScreenShot");
        assert_eq!(ok("contoso/fork").base, "https://github.com/contoso/fork");
        assert_eq!(ok("https://github.com/contoso/fork/").slug.as_deref(), Some("contoso/fork"));
        assert_eq!(ok("https://git.contoso.com:8443/ti/atlas").base, "https://git.contoso.com:8443/ti/atlas");
        for bad in [
            "http://github.com/a/b",
            "https://api.github.com/repos/a/b",
            "https://user:pw@host/x",
            "https://host/x?y=1",
            "\\\\srv\\share",
            "file:///c:/x",
            "https://github.com/a",
            "https://github.com/a/b/c",
            "só texto",
        ] {
            assert_eq!(Source::parse(bad), None, "{bad}");
        }
        let fake = ok("https://github.com.evil.example/a/b");
        assert_eq!(fake.slug, None, "not treated as GitHub");
    }

    #[test]
    fn versions_from_addresses_and_api() {
        assert_eq!(version_from_url("https://github.com/a/b/releases/tag/v2.0.1").as_deref(), Some("2.0.1"));
        for bad in
            ["https://github.com/a/b/releases", "https://x/releases/tag/v2.0.0-beta.1", "https://x/releases/tag/novo"]
        {
            assert_eq!(version_from_url(bad), None);
        }
        let json = r#"[{"tag_name":"v2.0.0-rc.1"},{"tag_name":"v3.0.0","prerelease":true},{"tag_name":"v9.0.0","draft":true},
            {"tag_name":"v1.2.9"},{"tag_name":"v1.2.10"}]"#;
        assert_eq!(version_from_api(json).as_deref(), Some("1.2.10"));
        assert_eq!(version_from_api(r#"{"tag_name":"2.0.0"}"#).as_deref(), Some("2.0.0"));
        assert_eq!(version_from_api("oops"), None);
    }

    #[test]
    fn sums() {
        let h = "a".repeat(64);
        let s = format!("{h}  Other.msi\r\n{}  *Atlas-ScreenShot-2.0.0-x64.msi\r\n", "b".repeat(64));
        assert_eq!(expected_hash(&s, "atlas-screenshot-2.0.0-X64.msi"), Some(vec![0xBB; 32]));
        assert_eq!(expected_hash(&s, "missing"), None);
        assert_eq!(expected_hash("zz  file", "file"), None);
    }

    struct Fake {
        files: HashMap<String, Vec<u8>>,
        asked: RefCell<Vec<String>>,
    }

    impl Fetch for Fake {
        fn final_url(&self, url: &str) -> Result<String, NetError> {
            self.files.get(url).map(|b| String::from_utf8(b.clone()).unwrap()).ok_or(NetError::Status(404))
        }
        fn get_text(&self, url: &str) -> Result<String, NetError> {
            self.asked.borrow_mut().push(url.into());
            self.files.get(url).map(|b| String::from_utf8(b.clone()).unwrap()).ok_or(NetError::Status(404))
        }
        fn download(&self, url: &str, to: &Path, p: &mut dyn FnMut(u64, Option<u64>) -> bool) -> Result<(), NetError> {
            let b = self.files.get(url).ok_or(NetError::Status(404))?;
            if !p(b.len() as u64, Some(b.len() as u64)) {
                return Err(NetError::Cancelled);
            }
            std::fs::write(to, b).map_err(|e| NetError::Other(e.to_string()))
        }
    }

    const BASE: &str = "https://github.com/sesantanajr/Atlas-ScreenShot/releases";

    fn published(sign_with: Option<&[u8]>) -> Fake {
        let msi = b"conteudo do instalador".to_vec();
        let name = "Atlas-ScreenShot-2.0.0-x64.msi";
        let sums = format!("{}  {name}\r\n", crypto::hex(&crypto::sha256(&msi)));
        let mut files = HashMap::new();
        if let Some(k) = sign_with {
            let sig = crypto::hex(&crypto::sign(k, sums.as_bytes()).unwrap());
            files.insert(format!("{BASE}/download/v2.0.0/SHA256SUMS.txt.sig"), sig.into_bytes());
        }
        files.insert(format!("{BASE}/latest"), format!("{BASE}/tag/v2.0.0").into_bytes());
        files.insert(format!("{BASE}/download/v2.0.0/SHA256SUMS.txt"), sums.into_bytes());
        files.insert(format!("{BASE}/download/v2.0.0/{name}"), msi);
        Fake { files, asked: RefCell::new(Vec::new()) }
    }

    fn get(net: &Fake, keys: &[Vec<u8>]) -> Result<(Download, Trash), UpdateError> {
        let r = latest(net, &Source::default())?;
        assert_eq!(r.version, "2.0.0");
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let trash = Trash(std::env::temp_dir().join(format!("atlas-update-{}-{n}", std::process::id())));
        let d = download(net, &r, Package::Msi, &trash.0, keys, &mut |_, _| true);
        if d.is_err() {
            assert_eq!(std::fs::read_dir(&trash.0).unwrap().count(), 0, "nothing is left behind");
        }
        Ok((d?, trash))
    }

    /// Folder deleted at the end. It comes after the download, which holds the file open.
    struct Trash(PathBuf);

    impl Drop for Trash {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn finds_downloads_and_verifies() {
        let (d, trash) = get(&published(None), &[]).unwrap();
        assert!(d.path.ends_with("Atlas-ScreenShot-2.0.0-x64.msi") && d.path.starts_with(&d.folder));
        let ours = std::fs::read_dir(&trash.0).unwrap().next().unwrap().unwrap().file_name();
        assert_eq!(d.folder.file_name(), Some(&*ours));
        assert!(std::fs::OpenOptions::new().write(true).open(&d.path).is_err(), "nobody can change it after the check");
        // Two downloads at the same instant do not share a folder.
        let r = latest(&published(None), &Source::default()).unwrap();
        let other = download(&published(None), &r, Package::Msi, &trash.0, &[], &mut |_, _| true).unwrap();
        assert_ne!(d.folder, other.folder);
        drop((d, other));
    }

    #[test]
    fn refuses_a_changed_package() {
        let mut net = published(None);
        *net.files.get_mut(&format!("{BASE}/download/v2.0.0/Atlas-ScreenShot-2.0.0-x64.msi")).unwrap() =
            b"virus".to_vec();
        assert!(matches!(get(&net, &[]), Err(UpdateError::Verification(_))));
    }

    #[test]
    fn with_a_key_only_signed_releases_are_accepted() {
        let (public, private) = crypto::generate().unwrap();
        let (_, stranger) = crypto::generate().unwrap();
        let keys = [public];
        get(&published(Some(&private)), &keys).unwrap();
        for net in [published(None), published(Some(&stranger))] {
            let e = get(&net, &keys).err().unwrap();
            assert!(matches!(e, UpdateError::Verification(_)) && !e.retryable(), "{e}");
        }
    }

    #[test]
    fn falls_back_to_the_api_and_reports_network_failures() {
        let mut net = published(None);
        net.files.remove(&format!("{BASE}/latest"));
        assert!(latest(&net, &Source::default()).unwrap_err().retryable());
        net.files.insert(
            "https://api.github.com/repos/sesantanajr/Atlas-ScreenShot/releases/latest".into(),
            br#"{"tag_name":"v2.0.0"}"#.to_vec(),
        );
        assert_eq!(latest(&net, &Source::default()).unwrap().version, "2.0.0");
    }

    #[test]
    fn schedule() {
        let now = Date::parse_iso("2026-12-22T12:00:00Z").unwrap();
        let mut s = Settings::default();
        assert!(check_is_due(&s, now));
        s.last_update_check_utc = "2026-12-22T01:00:00.0000000Z".into();
        assert!(!check_is_due(&s, now));
        s.last_update_check_utc = "2026-12-21T11:00:00.0000000Z".into();
        assert!(check_is_due(&s, now));
        s.last_update_check_utc = "2031-01-01T00:00:00.0000000Z".into();
        assert!(check_is_due(&s, now), "a wrong clock does not stop updates for years");
        s.auto_update_mode = UpdateMode::Manual;
        assert!(!check_is_due(&s, now));

        assert!(attempt_is_due(&s, "2.0.0", now));
        s.last_attempted_auto_update_version = "2.0.0".into();
        assert!(attempt_is_due(&s, "2.0.0", now), "1.2.6 did not record the time");
        s.last_attempted_auto_update_utc = "2026-12-22T05:00:00Z".into();
        assert!(!attempt_is_due(&s, "2.0.0", now));
        s.last_attempted_auto_update_utc = "2026-12-21T20:00:00Z".into();
        assert!(attempt_is_due(&s, "2.0.0", now));
    }

    #[test]
    fn installer_codes() {
        assert_eq!(msi_result(0), (true, false));
        assert_eq!(msi_result(3010), (true, false));
        assert_eq!(msi_result(1618), (false, true));
        assert_eq!(msi_result(1602), (false, false));
    }
}
