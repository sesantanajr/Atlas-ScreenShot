//! Things the application remembers that are not choices of the person. Kept apart from `settings.json`, which is shared
//! with the 1.x versions.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Number of the last saved capture (`{seq}`).
    pub sequence: u32,
    /// Last region, in pixels of the desktop: x, y, width, height.
    pub last_region: Option<[i32; 4]>,
    /// Position of the main window, in pixels.
    pub window: Option<[i32; 4]>,
    pub maximized: bool,
    /// The main window was opened once, and said how to begin.
    pub welcomed: bool,
    /// Version that ran last, to tell the person what changed after an update.
    pub version: String,
    pub last_tool: String,
    pub marks: Marks,
    pub tray_promoted: bool,
    /// Version that was installed, did not open and was undone. It is not installed by itself again.
    pub broken_version: String,
}

/// How the marks of the last capture looked, for what is not a preference. What is missing starts like the preferences.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Marks {
    pub marker_color: String,
    pub bar_color: String,
    pub marker_size: Option<f32>,
    pub text_size: Option<f32>,
    pub number_size: Option<f32>,
    pub filled: bool,
    pub text_filled: bool,
}

impl Marks {
    /// Every tool begins again with the thickness of the preferences.
    pub fn forget_sizes(&mut self) {
        (self.marker_size, self.text_size, self.number_size) = (None, None, None);
    }
}

fn path() -> std::path::PathBuf {
    crate::paths::data_dir().join("state.json")
}

pub fn load() -> State {
    std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn save(s: &State) {
    if let Ok(j) = serde_json::to_string_pretty(s) {
        let _ = crate::settings::write_atomic(&path(), j.as_bytes());
    }
}
