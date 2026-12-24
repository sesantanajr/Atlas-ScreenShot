//! File names and the watermark text.

use std::path::{Path, PathBuf};

use crate::time::Date;

pub struct Who {
    pub user: String,
    pub machine: String,
    pub company: String,
}

impl Who {
    pub fn current(company: &str) -> Who {
        let env = |n: &str, d: &str| std::env::var(n).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| d.into());
        Who { user: env("USERNAME", "user"), machine: env("COMPUTERNAME", "PC"), company: company.trim().into() }
    }
}

/// File name (without extension) from a pattern such as `Atlas_{date}_{time}_{seq}`.
pub fn file_stem(pattern: &str, who: &Who, now: Date, seq: u32) -> String {
    let pattern = if pattern.trim().is_empty() { crate::settings::DEFAULT_PATTERN } else { pattern };
    let company = if who.company.is_empty() { "Atlas" } else { &who.company };
    let name = pattern
        .replace("{company}", company)
        .replace("{user}", &who.user)
        .replace("{machine}", &who.machine)
        .replace("{date}", &now.ymd())
        .replace("{time}", &now.hms('-'))
        .replace("{seq}", &format!("{seq:03}"));
    sanitize(&name)
}

/// Makes a text safe to be a file name in Windows.
pub fn sanitize(name: &str) -> String {
    let clean: String =
        name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).take(180).collect();
    let clean = clean.trim().trim_end_matches('.').trim_end().to_owned();
    let stem = clean.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let numbered = |p: &str| stem.strip_prefix(p).is_some_and(|d| d.len() == 1 && d.as_bytes()[0].is_ascii_digit());
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT");
    if clean.is_empty() {
        "Atlas".into()
    } else if reserved {
        format!("_{clean}")
    } else {
        clean
    }
}

/// First free path: `name.png`, `name (2).png`...
pub fn free_path(folder: &Path, stem: &str, ext: &str) -> PathBuf {
    let mut p = folder.join(format!("{stem}.{ext}"));
    let mut n = 2;
    while p.exists() {
        p = folder.join(format!("{stem} ({n}).{ext}"));
        n += 1;
    }
    p
}

/// Watermark text. A missing company does not leave a separator behind. When nothing is left, it is the text that the
/// program comes with, which always says something.
pub fn watermark(template: &str, who: &Who, now: Date) -> String {
    let fill = |t: &str| {
        let s = t
            .replace("{company}", &who.company)
            .replace("{user}", &who.user)
            .replace("{machine}", &who.machine)
            .replace("{date}", &now.ymd())
            .replace("{time}", &format!("{:02}:{:02}", now.hour, now.minute));
        s.split('·').map(str::trim).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" · ")
    };
    let s = fill(template);
    if s.is_empty() { fill(crate::settings::DEFAULT_WATERMARK) } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who() -> Who {
        Who { user: "ana".into(), machine: "PC-01".into(), company: String::new() }
    }

    const NOW: Date = Date { year: 2026, month: 12, day: 5, hour: 9, minute: 7, second: 3, ms: 0 };

    #[test]
    fn patterns() {
        assert_eq!(file_stem("Atlas_{date}_{time}_{seq}", &who(), NOW, 7), "Atlas_2026-12-05_09-07-03_007");
        assert_eq!(file_stem("{company} {user}@{machine}", &who(), NOW, 1), "Atlas ana@PC-01");
        assert_eq!(file_stem("a:b/c?", &who(), NOW, 1), "a_b_c_");
        assert_eq!(file_stem("", &who(), NOW, 12), "Atlas_2026-12-05_09-07-03_012");
    }

    #[test]
    fn reserved_and_odd_names() {
        assert_eq!(sanitize("CON"), "_CON");
        assert_eq!(sanitize("com1.png"), "_com1.png");
        assert_eq!(sanitize("..."), "Atlas");
        assert_eq!(sanitize("relatório. "), "relatório");
        assert_eq!(sanitize("Contato"), "Contato");
    }

    #[test]
    fn watermarks() {
        assert_eq!(watermark("{company} · {user} · {date}", &who(), NOW), "ana · 2026-12-05");
        assert_eq!(watermark("", &who(), NOW), "ana · PC-01 · 2026-12-05 09:07");
        let w = Who { company: "Contoso".into(), ..who() };
        assert_eq!(watermark("{company} · {time}", &w, NOW), "Contoso · 09:07");
    }

    /// Whoever cannot turn it off must not get rid of it through its text.
    #[test]
    fn a_watermark_is_never_empty() {
        for t in ["·", " · · ", "{company}", "{company} · "] {
            assert_eq!(watermark(t, &who(), NOW), "ana · PC-01 · 2026-12-05 09:07", "{t:?}");
        }
    }

    #[test]
    fn never_overwrites() {
        let d = std::env::temp_dir().join(format!("atlas-names-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(free_path(&d, "a", "png"), d.join("a.png"));
        std::fs::write(d.join("a.png"), "x").unwrap();
        std::fs::write(d.join("a (2).png"), "x").unwrap();
        assert_eq!(free_path(&d, "a", "png"), d.join("a (3).png"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
