//! Files of the person that other programs also open: an antivirus, a backup, whoever keeps the folders of a company in
//! a server.

use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use windows::Win32::Foundation::*;

fn code(e: &io::Error) -> WIN32_ERROR {
    WIN32_ERROR(e.raw_os_error().unwrap_or_default() as u32)
}

/// Tries again while another program holds the file. Most of them only need a moment.
pub fn patiently<T>(tries: u32, pause: Duration, mut f: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for _ in 0..tries {
        match f() {
            Err(e) if matches!(code(&e), ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION) => {
                std::thread::sleep(pause)
            }
            r => return r,
        }
    }
    f()
}

/// The permissions or the disk do not let anybody read it, and waiting would change nothing.
pub fn is_hopeless(e: &io::Error) -> bool {
    matches!(code(e), ERROR_ACCESS_DENIED | ERROR_CRC | ERROR_FILE_CORRUPT)
}

/// What is in the file, or nothing when there is no such file. An error means that it may be there and is out of reach.
pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    patiently(20, Duration::from_millis(50), || read_now(path))
}

/// The same, for whoever cannot wait.
pub fn read_now(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if is_missing(code(&e), path, Path::exists) => Ok(None),
        Err(e) => Err(e),
    }
}

/// A drive that is not there says the same as a folder that nobody has created yet. In a server, a person may only see
/// their own folder, and not the ones above it.
fn is_missing(code: WIN32_ERROR, path: &Path, exists: impl Fn(&Path) -> bool) -> bool {
    code == ERROR_FILE_NOT_FOUND || code == ERROR_PATH_NOT_FOUND && path.ancestors().skip(1).any(exists)
}

/// Writes through a temporary file, so a power cut never leaves half a file behind.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        patiently(5, Duration::from_millis(40), || std::fs::rename(&tmp, path))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Each value with its name.
pub(crate) fn parts(v: &impl Serialize) -> Map<String, Value> {
    if let Ok(Value::Object(m)) = serde_json::to_value(v) { m } else { Map::default() }
}

/// Something that the person decided. On top of the file it may change more than it did here.
type Decision<T> = Box<dyn Fn(&mut T)>;

/// What is used in the place of a file that is out of reach.
pub struct StandIn<T> {
    /// As it was, with what the person decided since then. All that is not like this changed by itself.
    base: T,
    /// In order: the last one wins.
    decisions: Vec<Decision<T>>,
}

impl<T: Serialize + DeserializeOwned + Clone + PartialEq> StandIn<T> {
    pub fn new(now: &T) -> StandIn<T> {
        StandIn { base: now.clone(), decisions: Vec::new() }
    }

    pub fn decide(&mut self, f: impl Fn(&mut T) + 'static) {
        f(&mut self.base);
        self.decisions.push(Box::new(f));
    }

    /// Whether something happened here that the file does not have.
    pub fn has_news(&self, now: &T) -> bool {
        !self.decisions.is_empty() || self.base != *now
    }

    /// What is in the file, with what happened here on top.
    pub fn onto(&self, file: &T, now: &T) -> T {
        let (base, mut all) = (parts(&self.base), parts(file));
        all.extend(parts(now).into_iter().filter(|(name, v)| base.get(name) != Some(v)));
        let mut all = serde_json::from_value(Value::Object(all)).unwrap_or_else(|_| file.clone());
        self.decisions.iter().for_each(|f| f(&mut all));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct Folder(PathBuf);

    impl Folder {
        fn new(tag: &str) -> Folder {
            let d = std::env::temp_dir().join(format!("AtlasTest-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Folder(d)
        }

        fn names(&self) -> Vec<String> {
            let all = std::fs::read_dir(&self.0).unwrap().flatten();
            all.map(|e| e.file_name().to_string_lossy().into_owned()).collect()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Another program has the file and lets the others do this much with it. 1 = read.
    fn hold(path: &Path, others: u32) -> std::fs::File {
        OpenOptions::new().read(true).share_mode(others).open(path).unwrap()
    }

    /// Lets the file go just after `f` has begun.
    fn for_a_moment<R>(held: std::fs::File, has_begun: impl Fn() -> bool + Send, f: impl FnOnce() -> R) -> R {
        let is_over = &AtomicBool::new(false);
        std::thread::scope(|s| {
            s.spawn(move || {
                while !has_begun() && !is_over.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(1));
                }
                std::thread::sleep(Duration::from_millis(20));
                drop(held);
            });
            let r = f();
            is_over.store(true, Ordering::Relaxed);
            r
        })
    }

    #[test]
    fn a_file_held_for_a_moment_is_read_and_written() {
        let d = Folder::new("moment");
        let path = d.0.join("x.json");
        write(&path, b"one").unwrap();
        assert_eq!(for_a_moment(hold(&path, 0), || true, || read(&path)).unwrap().unwrap(), b"one");
        // It insists for less time when it writes, and the first thing that it does is another file.
        // On a computer with a lot to do, that moment may last longer.
        let two = || for_a_moment(hold(&path, 1), || d.names().len() == 2, || write(&path, b"two"));
        assert!((0..5).any(|_| two().is_ok()));
        assert_eq!(read(&path).unwrap().unwrap(), b"two");
        assert_eq!(d.names(), ["x.json"]);
    }

    #[test]
    fn a_file_that_stays_held_is_neither_missing_nor_lost() {
        let d = Folder::new("held");
        let path = d.0.join("x.json");
        assert!(read(&path).unwrap().is_none(), "there is none yet");
        assert!(read(&d.0.join("new").join("x.json")).unwrap().is_none(), "nor the folder of a new person");
        write(&path, b"one").unwrap();
        let held = hold(&path, 0);
        assert!(read(&path).is_err());
        let start = std::time::Instant::now();
        assert!(read_now(&path).is_err());
        assert!(start.elapsed() < Duration::from_millis(400), "{:?}", start.elapsed());
        assert!(write(&path, b"two").is_err());
        drop(held);
        assert_eq!(read(&path).unwrap().unwrap(), b"one");
        assert_eq!(d.names(), ["x.json"]);
    }

    /// The folders of a company may be in a server where each person only sees their own.
    #[test]
    fn a_place_that_is_not_there_yet_is_not_a_missing_file() {
        let at = Path::new(r"\\server\people\ana\AppData\Roaming\AtlasScreenShot\settings.json");
        let hers = |p: &Path| p.starts_with(r"\\server\people\ana") && !p.ends_with("AtlasScreenShot");
        let nobody = |_: &Path| false;
        assert!(is_missing(ERROR_FILE_NOT_FOUND, at, nobody), "the folder itself answered");
        assert!(is_missing(ERROR_PATH_NOT_FOUND, at, hers), "a new person, who cannot see the folder of the others");
        assert!(!is_missing(ERROR_BAD_NETPATH, at, nobody), "the server does not answer");
        let drive = Path::new(r"Z:\ana\AtlasScreenShot\settings.json");
        assert!(!is_missing(ERROR_PATH_NOT_FOUND, drive, nobody), "the drive was not connected yet");
        assert!(is_missing(ERROR_PATH_NOT_FOUND, drive, |p| p == Path::new(r"Z:\")));
    }

    #[test]
    fn what_changed_meanwhile_stays_on_top_of_the_file() {
        use crate::settings::{Language, Settings, ThemeMode};
        let file =
            Settings { jpeg_quality: 71, language: Language::Es, theme_mode: ThemeMode::Dark, ..Default::default() };
        let before = Settings { jpeg_quality: 80, ..Default::default() };
        let now = Settings { language: Language::Pt, ..before.clone() };
        let mut here = StandIn::new(&before);
        assert_eq!(here.onto(&file, &now), Settings { language: Language::Pt, ..file.clone() });
        assert_eq!(here.onto(&file, &before), file);
        assert_eq!([here.has_news(&before), here.has_news(&now)], [false, true]);
        // Somebody changed it here, and then changed it back.
        for language in [Language::Pt, before.language] {
            here.decide(move |s: &mut Settings| s.language = language);
        }
        assert!(here.has_news(&before));
        assert_eq!(here.onto(&file, &before), Settings { language: before.language, ..file.clone() });
    }
}
