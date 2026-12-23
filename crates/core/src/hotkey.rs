//! Keyboard shortcuts: text form ("Ctrl+Shift+S"), as stored in the settings and in the policies.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Binding {
    pub mods: u8,
    pub vk: u16,
}

pub const ALT: u8 = 1;
pub const CTRL: u8 = 2;
pub const SHIFT: u8 = 4;
pub const WIN: u8 = 8;

pub const VK_SNAPSHOT: u16 = 0x2C;

/// Names understood by the 1.x versions (names of the WPF `Key` values). The first name of a code is the one written.
const KEYS: &[(u16, &str)] = &[
    (0x2C, "PrintScreen"),
    (0x2D, "Insert"),
    (0x13, "Pause"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (0x20, "Space"),
    (0xC0, "OemTilde"),
    (0xBD, "OemMinus"),
    (0xBB, "OemPlus"),
    (0x24, "Home"),
    (0x23, "End"),
    (0x25, "Left"),
    (0x26, "Up"),
    (0x27, "Right"),
    (0x28, "Down"),
    (0x2E, "Delete"),
    (0x08, "Back"),
    (0x09, "Tab"),
    (0x0D, "Return"),
    (0x0D, "Enter"),
    (0x1B, "Escape"),
    (0x1B, "Esc"),
    (0x91, "Scroll"),
    (0x91, "ScrollLock"),
    (0x90, "NumLock"),
    (0x14, "Capital"),
    (0x14, "CapsLock"),
    (0x5D, "Apps"),
    (0x6A, "Multiply"),
    (0x6B, "Add"),
    (0x6D, "Subtract"),
    (0x6E, "Decimal"),
    (0x6F, "Divide"),
    (0xBC, "OemComma"),
    (0xBE, "OemPeriod"),
    (0xBA, "Oem1"),
    (0xBA, "OemSemicolon"),
    (0xBF, "OemQuestion"),
    (0xBF, "Oem2"),
    (0xC0, "Oem3"),
    (0xDB, "OemOpenBrackets"),
    (0xDB, "Oem4"),
    (0xDC, "Oem5"),
    (0xDC, "OemPipe"),
    (0xDD, "Oem6"),
    (0xDD, "OemCloseBrackets"),
    (0xDE, "OemQuotes"),
    (0xDE, "Oem7"),
    (0xDF, "Oem8"),
    (0xE2, "OemBackslash"),
    (0xE2, "Oem102"),
    (0xAD, "VolumeMute"),
    (0xAE, "VolumeDown"),
    (0xAF, "VolumeUp"),
    (0xB0, "MediaNextTrack"),
    (0xB1, "MediaPreviousTrack"),
    (0xB2, "MediaStop"),
    (0xB3, "MediaPlayPause"),
];

const PRINT_NAMES: &[&str] = &[
    "print",
    "printscr",
    "prtsc",
    "prtscn",
    "prtscr",
    "sysrq",
    "snapshot",
    "printscreen",
    "prtscsysrq",
    "imprpant",
    "imprpantpetsis",
    "imppnt",
    "capturartela",
];

fn parse_key(token: &str) -> Option<u16> {
    let low = token.to_lowercase();
    // "Print Screen", "prt-sc/sysrq", "Impr Pant", "Page Up"...
    let tight: String = low.chars().filter(|c| !matches!(c, ' ' | '-' | '_' | '/')).collect();
    if PRINT_NAMES.contains(&tight.as_str()) {
        return Some(VK_SNAPSHOT);
    }
    match low.as_str() {
        "`" | "~" | "tilde" | "backquote" => return Some(0xC0),
        "-" | "minus" => return Some(0xBD),
        "=" | "plus" => return Some(0xBB),
        "espaco" | "espaço" | "spacebar" => return Some(0x20),
        "ins" => return Some(0x2D),
        "break" => return Some(0x13),
        "del" => return Some(0x2E),
        _ => {}
    }
    match tight.as_str() {
        "pgup" | "pageup" | "prior" => return Some(0x21),
        "pgdn" | "pagedown" | "next" => return Some(0x22),
        _ => {}
    }
    let mut chars = token.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        let c = c.to_ascii_uppercase();
        if c.is_ascii_uppercase() || c.is_ascii_digit() {
            return Some(c as u16);
        }
    }
    if let Some(n) = low.strip_prefix('f').and_then(|n| n.parse::<u16>().ok())
        && (1..=24).contains(&n)
    {
        return Some(0x70 + n - 1);
    }
    for prefix in ["numpad", "d"] {
        if let Some(d) = low.strip_prefix(prefix).filter(|d| d.len() == 1).and_then(|d| d.parse::<u16>().ok()) {
            return Some(d + if prefix == "d" { 0x30 } else { 0x60 });
        }
    }
    KEYS.iter().find(|(_, n)| n.eq_ignore_ascii_case(token)).map(|(vk, _)| *vk)
}

/// Name of a key, as written in the settings file.
pub fn key_name(vk: u16) -> Option<String> {
    match vk {
        0x2A => Some("PrintScreen".into()),
        0x30..=0x39 | 0x41..=0x5A => Some((vk as u8 as char).to_string()),
        0x60..=0x69 => Some(format!("NumPad{}", vk - 0x60)),
        0x70..=0x87 => Some(format!("F{}", vk - 0x70 + 1)),
        _ => KEYS.iter().find(|(k, _)| *k == vk).map(|(_, n)| (*n).to_owned()),
    }
}

impl Binding {
    pub fn parse(text: &str) -> Option<Binding> {
        let (mut mods, mut vk) = (0u8, None);
        for token in text.split('+').map(str::trim).filter(|t| !t.is_empty()) {
            match token.to_lowercase().as_str() {
                // The Fn key is handled by the keyboard itself: Windows never sees it.
                "fn" | "fnlk" | "function" => {}
                "ctrl" | "control" | "ctl" => mods |= CTRL,
                "alt" | "menu" => mods |= ALT,
                "altgr" => mods |= CTRL | ALT,
                "shift" | "mayus" => mods |= SHIFT,
                "win" | "windows" | "meta" | "super" => mods |= WIN,
                _ => vk = Some(parse_key(token)?),
            }
        }
        Some(Binding { mods, vk: vk? })
    }

    /// Reads an optional shortcut and writes it back in the standard form; anything invalid becomes empty.
    pub fn normalize(text: &str) -> String {
        Binding::parse(text).map(|b| b.to_string()).unwrap_or_default()
    }

    pub fn is_print(&self) -> bool {
        self.vk == VK_SNAPSHOT
    }

    /// Keys that may be used without Ctrl/Alt/Win. Letters alone would take the key away from every program.
    pub fn is_safe(&self) -> bool {
        let special = matches!(self.vk, 0x2C | 0x13 | 0x91 | 0x70..=0x87 | 0xAD..=0xB7);
        special || self.mods & (CTRL | ALT | WIN) != 0
    }
}

impl std::fmt::Display for Binding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (m, n) in [(CTRL, "Ctrl+"), (ALT, "Alt+"), (SHIFT, "Shift+"), (WIN, "Win+")] {
            if self.mods & m != 0 {
                f.write_str(n)?;
            }
        }
        match key_name(self.vk) {
            Some(n) => f.write_str(&n),
            None => write!(f, "{}", self.vk),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats() {
        for (raw, out) in [
            ("ctrl+shift+s", "Ctrl+Shift+S"),
            ("Shift + Control + s", "Ctrl+Shift+S"),
            ("Print Screen", "PrintScreen"),
            ("prt sc/sysrq", "PrintScreen"),
            ("Fn+Print", "PrintScreen"),
            ("Ctrl+Fn+PrtSc", "Ctrl+PrintScreen"),
            ("Impr Pant", "PrintScreen"),
            ("impr pant pet sis", "PrintScreen"),
            ("Alt+PrtScn", "Alt+PrintScreen"),
            ("F12", "F12"),
            ("win+f24", "Win+F24"),
            ("Ctrl+Page Up", "Ctrl+PageUp"),
            ("Ctrl+`", "Ctrl+OemTilde"),
            ("Ctrl+D5", "Ctrl+5"),
            ("Ctrl+NumPad7", "Ctrl+NumPad7"),
            ("AltGr+Enter", "Ctrl+Alt+Return"),
        ] {
            assert_eq!(Binding::normalize(raw), out, "{raw}");
            assert_eq!(Binding::normalize(out), out, "stable: {out}");
        }
    }

    #[test]
    fn rejects_what_is_not_a_shortcut() {
        for raw in ["", "   ", "Ctrl+", "Ctrl+Shift", "banana", "Ctrl+F25", "Ctrl+F0"] {
            assert_eq!(Binding::parse(raw), None, "{raw}");
        }
    }

    #[test]
    fn plain_letters_are_not_safe_shortcuts() {
        assert!(!Binding::parse("S").unwrap().is_safe());
        assert!(!Binding::parse("Shift+S").unwrap().is_safe());
        assert!(Binding::parse("F9").unwrap().is_safe());
        assert!(Binding::parse("PrintScreen").unwrap().is_safe());
        assert!(Binding::parse("Ctrl+S").unwrap().is_safe());
    }
}
