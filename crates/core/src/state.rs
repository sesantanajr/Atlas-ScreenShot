//! Things the application remembers that are not choices of the person. Kept apart from `settings.json`, which is shared
//! with the 1.x versions.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::chosen::Chosen;
use crate::files::{self, StandIn};
use crate::paths;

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
    pub chosen: Chosen,
    /// What the company required was never among the settings of this person: 1.x kept it apart, and so does this version.
    /// The first run of 2.0.0 and 2.0.1 wrote it there, and neither of them wrote this.
    pub apart: bool,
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

/// Stands for any version 1.x, which did not write its number.
pub const ONE: &str = "1";

impl State {
    /// Nobody had this file yet: this person is new, or comes straight from 1.x.
    fn new() -> State {
        State { apart: true, ..State::default() }
    }

    /// The settings of this person may have what the company required, as if it had been chosen. The number of the version
    /// does not say it: 2.0.0 wrote none until somebody opened the main window, and 2.0.1 took that for a version 1.
    pub fn may_have_orders(&self) -> bool {
        !self.apart && !self.chosen.is_complete()
    }

    /// This one, which was in the file, with what happened here while it was out of reach. Here the count began again.
    pub fn with(&self, here: &StandIn<State>, now: &State) -> State {
        State { sequence: self.sequence + now.sequence, ..here.onto(self, now) }
    }
}

fn path() -> PathBuf {
    paths::data_dir().join("state.json")
}

/// Nothing means that the file is out of reach for now. Whoever writes another one loses what is in it.
pub fn load() -> Option<State> {
    let path = path();
    match files::read(&path) {
        // Whoever insisted knows that it is for good.
        Err(e) if files::is_hopeless(&e) && std::fs::remove_file(&path).is_ok() => Some(State::default()),
        file => understand(file),
    }
}

/// The same, without waiting for whoever is using the file.
pub fn load_now() -> Option<State> {
    understand(files::read_now(&path()))
}

fn understand(file: std::io::Result<Option<Vec<u8>>>) -> Option<State> {
    Some(file.ok()?.map_or_else(State::new, |b| serde_json::from_slice(&b).unwrap_or_default()))
}

pub fn save(s: &State) -> std::io::Result<()> {
    write(&path(), s)
}

fn write(path: &Path, s: &State) -> std::io::Result<()> {
    files::write(path, serde_json::to_string_pretty(s)?.as_bytes())
}

/// The same, when the settings could not be written. A complete record says that what the company required is no longer
/// among them, and until they are written it still is.
pub fn save_before_the_settings(s: &State) -> std::io::Result<()> {
    write_before_the_settings(&path(), s)
}

fn write_before_the_settings(path: &Path, s: &State) -> std::io::Result<()> {
    // One that cannot be read now may be complete.
    let there = understand(Ok(files::read_now(path)?));
    if there.is_some_and(|there| there.chosen.is_complete()) {
        return write(path, s);
    }
    write(path, &State { chosen: s.chosen.unfinished(), ..s.clone() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_count_goes_on_from_the_file() {
        let file = State { version: "2.0.0".into(), sequence: 41, last_tool: "Arrow".into(), ..State::default() };
        let before = State { version: "2.0.1".into(), welcomed: true, ..State::default() };
        let now = State { sequence: 3, window: Some([0, 0, 9, 9]), ..before.clone() };
        let expected = State { sequence: 44, window: now.window, ..file.clone() };
        assert_eq!(file.with(&StandIn::new(&before), &now), expected);
    }

    #[test]
    fn a_state_that_cannot_be_read_now_is_not_an_empty_one() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = std::env::temp_dir().join(format!("AtlasTest-state-{}.json", std::process::id()));
        let load = || understand(files::read_now(&path));
        let _ = std::fs::remove_file(&path);
        assert_eq!(load(), Some(State::new()), "there is none yet");
        std::fs::write(&path, r#"{"sequence":41,"something_of_later":true}"#).unwrap();
        assert_eq!(load().unwrap().sequence, 41);
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        assert_eq!(load(), None);
        drop(held);
        std::fs::write(&path, "{").unwrap();
        assert_eq!(load(), Some(State::default()), "nobody can use it");
        std::fs::remove_file(&path).unwrap();
    }

    /// Whoever holds the file may keep others from reading it and still let it be replaced.
    #[test]
    fn a_complete_record_does_not_become_an_unfinished_one() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = std::env::temp_dir().join(format!("AtlasTest-record-{}.json", std::process::id()));
        let load = || understand(files::read_now(&path)).unwrap();
        let mut there = State { sequence: 41, ..State::default() };
        there.chosen.begin();
        write(&path, &there).unwrap();
        let next = State { sequence: 42, ..there.clone() };
        let held = std::fs::OpenOptions::new().write(true).share_mode(2 | 4).open(&path).unwrap();
        assert!(write_before_the_settings(&path, &next).is_err(), "it waits until it can be read");
        drop(held);
        assert_eq!(load(), there);
        write_before_the_settings(&path, &next).unwrap();
        assert_eq!(load(), next);
        std::fs::remove_file(&path).unwrap();
        write_before_the_settings(&path, &next).unwrap();
        assert!(!load().chosen.is_complete(), "nobody had written one");
        std::fs::remove_file(&path).unwrap();
    }
}
