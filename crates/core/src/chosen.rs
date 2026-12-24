//! What the person decided, which is worth more than what the company only suggests.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::files::parts;
use crate::settings::{ONLY_OF_THE_COMPANY, Settings};

/// Names of `settings.json` that the program writes by itself, or that are left from 1.x.
const NOT_CHOICES: [&str; 8] = [
    "ConfigSchemaVersion",
    "LastAttemptedAutoUpdateUtc",
    "LastAttemptedAutoUpdateVersion",
    "LastUpdateCheckUtc",
    "LockHotkeys",
    "PreviousWindowsSnippingSetting",
    "ProtectionProfile",
    "UpdateChannel",
];

/// Whether somebody can change this one in the program.
pub(crate) fn is_a_choice(name: &str) -> bool {
    !NOT_CHOICES.contains(&name) && !ONLY_OF_THE_COMPANY.contains(&name)
}

/// Names of `settings.json` that the person changed. They are not in that file because the 1.x versions share it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chosen {
    names: BTreeSet<String>,
    /// Until 2.0.1 nobody wrote them down. There, whatever is not as it came was chosen.
    complete: bool,
}

impl Chosen {
    /// Somebody new, or who went back to how everything came.
    pub fn begin(&mut self) {
        *self = Chosen { names: BTreeSet::new(), complete: true };
    }

    pub fn add<S: Into<String>>(&mut self, names: impl IntoIterator<Item = S>) {
        self.names.extend(names.into_iter().map(Into::into));
    }

    pub fn has(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    /// Whether what the person had before is already here.
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// The same names, when what was there before still has to be looked at again.
    pub(crate) fn unfinished(&self) -> Chosen {
        Chosen { names: self.names.clone(), complete: false }
    }

    /// What the person had before anybody wrote it down. `came` is how a new installation begins here.
    pub fn complete(&mut self, user: &Settings, came: &Settings) {
        if !std::mem::replace(&mut self.complete, true) {
            self.add(changed(came, user));
        }
    }

    /// `s`, which has the suggestions, with what the person chose back in its place.
    pub fn keep(&self, user: &Settings, came: impl Fn() -> Settings, s: Settings) -> Settings {
        if !self.complete {
            let mut all = self.clone();
            all.complete(user, &came());
            return all.keep(user, came, s);
        }
        if self.names.is_empty() { s } else { with_these(&s, user, |name| self.has(name)) }
    }
}

/// `s` with some of its preferences as in `other`.
pub(crate) fn with_these(s: &Settings, other: &Settings, these: impl Fn(&str) -> bool) -> Settings {
    let mut all = parts(s);
    all.extend(parts(other).into_iter().filter(|(name, _)| these(name)));
    serde_json::from_value(serde_json::Value::Object(all)).unwrap_or_else(|_| s.clone())
}

/// Names of the preferences that are not the same in both.
pub fn changed(before: &Settings, after: &Settings) -> Vec<String> {
    let before = parts(before);
    let other = |(name, v): (String, _)| (before.get(&name) != Some(&v)).then_some(name);
    parts(after).into_iter().filter_map(other).filter(|n| is_a_choice(n)).collect()
}

/// Names of the preferences that a decision changes in what the file has or in what is seen. A company may suggest
/// something else, and then going back to what the file already has is also a decision.
pub fn touched(file: &Settings, seen: &Settings, decision: impl Fn(&mut Settings)) -> Vec<String> {
    let names = |s: &Settings| {
        let mut after = s.clone();
        decision(&mut after);
        changed(s, &after)
    };
    let mut all = names(file);
    all.extend(names(seen));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Language, ThemeMode};

    #[test]
    fn only_preferences_are_choices() {
        let names = parts(&Settings::default());
        for n in NOT_CHOICES.iter().chain(&ONLY_OF_THE_COMPANY) {
            assert!(names.contains_key(*n), "{n} is not a name of the settings");
        }
        let before = Settings::default();
        let after = Settings {
            language: Language::Es,
            jpeg_quality: 60,
            last_update_check_utc: "today".into(),
            disable_ocr: true,
            ..before.clone()
        };
        assert_eq!(changed(&before, &after), ["JpegQuality", "Language"]);
        assert!(changed(&after, &after).is_empty());
    }

    #[test]
    fn settings_of_before_say_what_was_chosen_only_once() {
        let mut c = Chosen::default();
        c.add(["ThemeMode"]);
        let mine = Settings { language: Language::Es, ..Default::default() };
        c.complete(&mine, &Settings::default());
        assert!(c.has("Language") && c.has("ThemeMode") && !c.has("JpegQuality"));
        // Later nobody guesses again.
        c.complete(&Settings { jpeg_quality: 60, ..mine }, &Settings::default());
        assert!(!c.has("JpegQuality"));
        c.begin();
        assert!(!c.has("Language"));
    }

    #[test]
    fn what_was_chosen_stays_on_top_of_a_suggestion() {
        let user = Settings { dim_opacity: 0.35, ..Default::default() };
        let suggested =
            Settings { language: Language::Es, theme_mode: ThemeMode::Dark, dim_opacity: 0.7, ..user.clone() };
        let mut c = Chosen::default();
        c.begin();
        let nobody = || unreachable!("it was written down");
        assert_eq!(c.keep(&user, nobody, suggested.clone()), suggested);
        c.add(["Language", "DimOpacity", "NameOfALaterVersion"]);
        let kept = Settings { theme_mode: ThemeMode::Dark, ..user.clone() };
        assert_eq!(c.keep(&user, nobody, suggested.clone()), kept);
        // Without the record, what is not as it came.
        let guessed = Settings { dim_opacity: 0.35, ..suggested.clone() };
        assert_eq!(Chosen::default().keep(&user, Settings::default, suggested), guessed);
    }
}
