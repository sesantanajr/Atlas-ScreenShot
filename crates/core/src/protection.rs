//! Rules of the corporate protection profile (keep the application running). Same decisions as 1.x, for the same
//! policies.

use std::collections::VecDeque;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Protection {
    pub prevent_exit: bool,
    pub watchdog: bool,
    pub dacl: bool,
    pub auto_start: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ProtectionPolicy {
    pub profile: Option<i64>,
    pub prevent_exit: Option<bool>,
    pub watchdog: Option<bool>,
    pub dacl: Option<bool>,
    pub auto_start: Option<bool>,
}

impl ProtectionPolicy {
    /// Nobody exits. Starting with Windows and staying in the tray come with it.
    pub fn keeps_open(&self) -> bool {
        self.prevent_exit.unwrap_or(self.profile.is_some_and(|v| v >= 1))
    }
}

impl Protection {
    /// Machine defaults written by the installer. It writes every value, so a profile can only turn things on.
    pub fn from_machine_defaults(profile: i64, base: Protection) -> Protection {
        let p = profile.clamp(0, 2);
        let mut r = base;
        r.prevent_exit |= p >= 1;
        r.watchdog |= p >= 2;
        r.dacl |= p >= 2;
        r.auto_start |= r.prevent_exit;
        r
    }

    /// Policies on top of the choices of the person.
    pub fn resolve(base: Protection, p: ProtectionPolicy) -> Protection {
        let mut r = base;
        r.auto_start = p.auto_start.unwrap_or(base.auto_start);
        let profile = p.profile.map(|v| v.clamp(0, 2));
        if let Some(v) = profile {
            r.prevent_exit |= v >= 1;
            r.watchdog |= v >= 2;
            r.dacl |= v >= 2;
        }
        if let Some(v) = p.prevent_exit {
            r.prevent_exit = v;
            // "Prevent exit" implies the strongest tier, unless the administrator chose the tray-only profile.
            if v && profile != Some(1) {
                r.watchdog = true;
                r.dacl = true;
            }
        }
        r.watchdog = p.watchdog.unwrap_or(r.watchdog);
        r.dacl = p.dacl.unwrap_or(r.dacl);
        // What the person chose for this copy does not undo what the company says about starting with Windows.
        r.auto_start |= p.keeps_open();
        r
    }
}

/// Stops a crash loop: after some restarts in a short time it asks for longer and longer pauses.
pub struct RespawnBreaker {
    spawns: VecDeque<Duration>,
    max: usize,
    window: Duration,
    max_pause: Duration,
    trips: u32,
}

impl RespawnBreaker {
    pub fn new(max: usize, window: Duration, max_pause: Duration) -> RespawnBreaker {
        RespawnBreaker { spawns: VecDeque::new(), max: max.max(1), window, max_pause, trips: 0 }
    }

    /// How long to wait before starting the process again. `now` is any growing clock.
    pub fn delay(&mut self, now: Duration) -> Duration {
        while self.spawns.front().is_some_and(|t| now.saturating_sub(*t) > self.window) {
            self.spawns.pop_front();
        }
        if self.spawns.len() < self.max {
            if self.spawns.is_empty() {
                self.trips = 0;
            }
            return Duration::ZERO;
        }
        Duration::from_secs(15 << self.trips.min(10)).min(self.max_pause)
    }

    pub fn record(&mut self, now: Duration, after_pause: bool) {
        self.trips += after_pause as u32;
        self.spawns.push_back(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: Protection = Protection { prevent_exit: false, watchdog: false, dacl: false, auto_start: false };

    #[test]
    fn profiles() {
        let tray = Protection::resolve(BASE, ProtectionPolicy { profile: Some(1), ..Default::default() });
        assert_eq!(tray, Protection { prevent_exit: true, auto_start: true, ..BASE });
        let max = Protection::resolve(BASE, ProtectionPolicy { profile: Some(2), ..Default::default() });
        assert!(max.prevent_exit && max.watchdog && max.dacl && max.auto_start);
    }

    #[test]
    fn prevent_exit_implies_the_strongest_tier_except_with_the_tray_profile() {
        let p = ProtectionPolicy { prevent_exit: Some(true), ..Default::default() };
        assert!(Protection::resolve(BASE, p).watchdog);
        assert!(!Protection::resolve(BASE, ProtectionPolicy { profile: Some(1), ..p }).watchdog);
        assert!(!Protection::resolve(BASE, ProtectionPolicy { watchdog: Some(false), ..p }).watchdog);
    }

    #[test]
    fn machine_defaults_only_raise() {
        let r = Protection::from_machine_defaults(0, Protection { watchdog: true, ..BASE });
        assert!(r.watchdog && !r.prevent_exit);
        assert!(Protection::from_machine_defaults(2, BASE).auto_start);
    }

    #[test]
    fn breaker_pauses_then_recovers() {
        let s = Duration::from_secs;
        let mut b = RespawnBreaker::new(3, s(60), s(300));
        for i in 0..3 {
            assert_eq!(b.delay(s(i)), Duration::ZERO);
            b.record(s(i), false);
        }
        assert_eq!(b.delay(s(3)), s(15));
        b.record(s(18), true);
        assert_eq!(b.delay(s(19)), s(30));
        assert_eq!(b.delay(s(200)), Duration::ZERO);
    }
}
