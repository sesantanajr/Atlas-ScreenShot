//! Version numbers of the releases.

use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub core: [u32; 4],
    pub pre: String,
}

impl Version {
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim();
        let s = s.strip_prefix(['v', 'V']).unwrap_or(s);
        let s = s.split_once('+').map_or(s, |(a, _)| a);
        let (core, pre) = s.split_once('-').map_or((s, ""), |(a, b)| (a, b));
        if s.contains('-') && pre.is_empty() {
            return None;
        }
        let parts: Vec<&str> = core.split('.').collect();
        if !(2..=4).contains(&parts.len()) {
            return None;
        }
        let mut v = [0u32; 4];
        for (slot, p) in v.iter_mut().zip(parts) {
            if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            *slot = p.parse().ok()?;
        }
        Some(Version { core: v, pre: pre.into() })
    }

    /// Plain number, without a pre-release suffix.
    pub fn stable(s: &str) -> Option<Version> {
        Version::parse(s).filter(|v| v.pre.is_empty() && !s.contains('+'))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Version) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Semantic Versioning order: 2.0.0-beta.1 < 2.0.0-beta.2 < 2.0.0 < 2.0.1.
impl Ord for Version {
    fn cmp(&self, o: &Version) -> Ordering {
        self.core.cmp(&o.core).then_with(|| match (self.pre.is_empty(), o.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            _ => {
                let mut a = self.pre.split('.');
                let mut b = o.pre.split('.');
                loop {
                    let r = match (a.next(), b.next()) {
                        (None, None) => return Ordering::Equal,
                        (None, _) => Ordering::Less,
                        (_, None) => Ordering::Greater,
                        (Some(x), Some(y)) => match (x.parse::<u64>(), y.parse::<u64>()) {
                            (Ok(x), Ok(y)) => x.cmp(&y),
                            (Ok(_), _) => Ordering::Less,
                            (_, Ok(_)) => Ordering::Greater,
                            _ => x.cmp(y),
                        },
                    };
                    if r != Ordering::Equal {
                        return r;
                    }
                }
            }
        })
    }
}

/// True when both are versions and the first is newer.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    matches!((Version::parse(candidate), Version::parse(current)), (Some(a), Some(b)) if a > b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order() {
        for (a, b) in [
            ("1.2.10", "1.2.9"),
            ("v2.0.0", "1.2.7"),
            ("2.0", "1.9.9.9"),
            ("1.3.0", "1.3.0-beta.2"),
            ("1.3.0-beta.2", "1.3.0-beta.1"),
            ("1.3.0-beta.11", "1.3.0-beta.2"),
            ("1.3.0-rc.1", "1.3.0-beta.9"),
            ("1.3.0-beta.1", "1.3.0-beta"),
            ("1.2.6.1", "1.2.6"),
        ] {
            assert!(is_newer(a, b), "{a} > {b}");
            assert!(!is_newer(b, a), "{b} < {a}");
        }
        assert!(!is_newer("2.0.0", "2.0"));
        assert!(!is_newer("2.0.0+build5", "2.0.0"));
        assert!(!is_newer("lixo", "1.0.0") && !is_newer("1.0.0", ""));
    }

    #[test]
    fn stable_only() {
        assert!(Version::stable("v2.0.0").is_some());
        for bad in ["2.0.0-beta.1", "2.0.0+x", "2", "2.0.0.0.0", "2..0", "", "2.0.x", "2.0.0-"] {
            assert!(Version::stable(bad).is_none(), "{bad}");
        }
    }
}
