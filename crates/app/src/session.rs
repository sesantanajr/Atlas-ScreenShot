//! Captures of the session. They normally live only in memory; they touch the disk while an update replaces the
//! program, and are erased as soon as the new version reads them.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use atlas_core::settings::Mode;
use atlas_core::time::{self, Date};
use atlas_core::{log, paths};
use serde::{Deserialize, Serialize};

pub struct Kept {
    pub png: Arc<Vec<u8>>,
    pub mode: Mode,
    pub at: Date,
    pub unit: f32,
    pub path: Option<PathBuf>,
    /// The same without the watermark, when it has one.
    pub bare: Option<Arc<Vec<u8>>>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    file: String,
    mode: String,
    at: i64,
    unit: f32,
    path: Option<PathBuf>,
    /// There is another file without the watermark.
    #[serde(default)]
    bare: bool,
}

/// Name of the file without the watermark.
fn bare_of(file: &str) -> String {
    file.replace(".png", "-bare.png")
}

#[derive(Serialize, Deserialize)]
struct Index {
    at: i64,
    shots: Vec<Entry>,
}

/// An update takes seconds. Anything older than this was abandoned.
const LIFE: i64 = 30 * 60 * time::TICKS_PER_SECOND;

fn folder() -> PathBuf {
    paths::local_dir().join("Session")
}

pub fn put(list: &[Kept]) {
    put_in(&folder(), list);
}

fn put_in(dir: &Path, list: &[Kept]) {
    clear_in(dir);
    if list.is_empty() {
        return;
    }
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let mut shots = Vec::new();
        for (i, k) in list.iter().enumerate() {
            let file = format!("{i:03}.png");
            std::fs::write(dir.join(&file), &*k.png)?;
            if let Some(b) = &k.bare {
                std::fs::write(dir.join(bare_of(&file)), &**b)?;
            }
            shots.push(Entry {
                file,
                mode: k.mode.as_str().into(),
                at: k.at.ticks(),
                unit: k.unit,
                path: k.path.clone(),
                bare: k.bare.is_some(),
            });
        }
        // The list comes last: without it, the pictures are only garbage to erase.
        let index = serde_json::to_vec(&Index { at: time::now_ticks(), shots })?;
        std::fs::write(dir.join("index.json"), index)
    };
    if let Err(e) = write() {
        log::write("session", &format!("the captures of the session were not kept: {e}"));
        clear_in(dir);
    }
}

/// Reads what the previous version left and erases it.
pub fn take() -> Vec<Kept> {
    take_from(&folder())
}

fn take_from(dir: &Path) -> Vec<Kept> {
    let index = std::fs::read(dir.join("index.json")).ok().and_then(|b| serde_json::from_slice::<Index>(&b).ok());
    let mut list = Vec::new();
    if let Some(i) = index
        && (0..LIFE).contains(&(time::now_ticks() - i.at))
    {
        for e in i.shots {
            // Only names made by this module.
            let ours = e.file.len() == 7 && e.file.ends_with(".png") && e.file[..3].bytes().all(|b| b.is_ascii_digit());
            let (Some(at), true) = (Date::from_ticks(e.at), ours) else { continue };
            let Ok(png) = std::fs::read(dir.join(&e.file)) else { continue };
            let bare = e.bare.then(|| std::fs::read(dir.join(bare_of(&e.file))).ok()).flatten();
            list.push(Kept {
                png: Arc::new(png),
                mode: Mode::parse(&e.mode).unwrap_or(Mode::Region),
                at,
                unit: e.unit,
                path: e.path,
                bare: bare.map(Arc::new),
            });
        }
    }
    clear_in(dir);
    list
}

pub fn clear() {
    clear_in(&folder());
}

fn clear_in(dir: &Path) {
    if dir.exists() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(n: u8, path: Option<&str>) -> Kept {
        Kept {
            png: Arc::new(vec![n; 9]),
            mode: Mode::Circular,
            at: time::local_now(),
            unit: 1.25,
            path: path.map(PathBuf::from),
            bare: (n == 2).then(|| Arc::new(vec![22; 9])),
        }
    }

    #[test]
    fn captures_cross_an_update_once() {
        let dir = std::env::temp_dir().join(format!("atlas-sessao-{}", std::process::id()));
        put_in(&dir, &[kept(1, None), kept(2, Some("C:\\x\\y.png"))]);
        let list = take_from(&dir);
        assert_eq!(list.iter().map(|k| k.png[0]).collect::<Vec<_>>(), [1, 2], "in the same order");
        assert_eq!((list[1].mode, list[1].unit), (Mode::Circular, 1.25));
        assert_eq!(list[1].path.as_deref(), Some(Path::new("C:\\x\\y.png")));
        assert_eq!(list.iter().map(|k| k.bare.as_ref().map(|b| b[0])).collect::<Vec<_>>(), [None, Some(22)]);
        assert!(!dir.exists(), "nothing stays on the disk");
        assert!(take_from(&dir).is_empty());

        // An old folder, or one with names that this module does not write, is erased without being read.
        put_in(&dir, &[kept(3, None)]);
        let index = dir.join("index.json");
        let text = std::fs::read_to_string(&index).unwrap();
        std::fs::write(&index, text.replace("000.png", "../000.png")).unwrap();
        assert!(take_from(&dir).is_empty());
        put_in(&dir, &[kept(4, None)]);
        let old = Index { at: time::now_ticks() - LIFE - 1, shots: Vec::new() };
        std::fs::write(&index, serde_json::to_vec(&old).unwrap()).unwrap();
        assert!(take_from(&dir).is_empty() && !dir.exists());
    }
}
