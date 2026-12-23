//! Captures of the session. They normally live only in memory; they touch the disk while an update replaces the
//! program, and are erased as soon as the new version reads them.

use std::path::PathBuf;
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
}

#[derive(Serialize, Deserialize)]
struct Entry {
    file: String,
    mode: String,
    at: i64,
    unit: f32,
    path: Option<PathBuf>,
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
    clear();
    if list.is_empty() {
        return;
    }
    let dir = folder();
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(&dir)?;
        let mut shots = Vec::new();
        for (i, k) in list.iter().enumerate() {
            let file = format!("{i:03}.png");
            std::fs::write(dir.join(&file), &*k.png)?;
            shots.push(Entry {
                file,
                mode: k.mode.as_str().into(),
                at: k.at.ticks(),
                unit: k.unit,
                path: k.path.clone(),
            });
        }
        // The list comes last: without it, the pictures are only garbage to erase.
        let index = serde_json::to_vec(&Index { at: time::now_ticks(), shots })?;
        std::fs::write(dir.join("index.json"), index)
    };
    if let Err(e) = write() {
        log::write("session", &format!("the captures of the session were not kept: {e}"));
        clear();
    }
}

/// Reads what the previous version left and erases it.
pub fn take() -> Vec<Kept> {
    let dir = folder();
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
            list.push(Kept {
                png: Arc::new(png),
                mode: Mode::parse(&e.mode).unwrap_or(Mode::Region),
                at,
                unit: e.unit,
                path: e.path,
            });
        }
    }
    clear();
    list
}

pub fn clear() {
    let dir = folder();
    if dir.exists() {
        let _ = std::fs::remove_dir_all(dir);
    }
}
