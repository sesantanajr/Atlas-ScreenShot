//! When to look for a new version and when to install it: never while the person is using the application.

use atlas_core::time;
use atlas_core::update::{self, Release};

use super::*;
use crate::updater::{Step, Swap};

#[derive(Default)]
pub struct Updates {
    /// Newer version found in the last check.
    release: Option<Release>,
    /// A check or an installation is running.
    busy: bool,
    /// The person asked for what is running, and wants to see how it ends.
    asked: bool,
    /// There is a version to install, or to open, when nobody is using the program.
    waits: bool,
    /// The new version is in place and waits for a quiet moment to open.
    ready: Option<Swap>,
    /// The application is closing to give way to this version.
    pub(super) swap: Option<Swap>,
}

const HALF_HOUR: u32 = 30 * 60 * 1000;
const RETRY: u32 = 30_000;
/// The installer closes this program in a second or two. After this long, the page stops saying that it is about to.
const LATE: u32 = 20_000;
/// Somebody who has just captured something may capture again.
const QUIET: Duration = Duration::from_secs(60);

impl App {
    /// First seconds after the start and then every half hour.
    pub(super) fn update_time(self: &Rc<Self>) {
        self.set_timer(timer::UPDATE, HALF_HOUR);
        guard::works();
        if self.waits_for_windows() {
            return;
        }
        // Whoever turned the updates off said so in the settings.
        if self.is_unread() {
            return self.set_timer(timer::UPDATE, RETRY);
        }
        let s = self.shared.get().user.clone();
        let now = self.now();
        let merged = Settings { last_update_check_utc: s.last_update_check_utc, ..now };
        let settled = {
            let u = self.updates.borrow();
            u.busy || u.ready.is_some()
        };
        if updater::is_off(&merged) || settled {
            return;
        }
        if update::check_is_due(&merged, time::utc_now()) {
            self.check_updates(false);
        } else if updater::is_automatic(&merged) && self.updates.borrow().release.is_some() {
            self.install_update(false);
        }
    }

    /// A version is installed, and takes the place of this one when Windows starts again. Until then there is nothing to
    /// look for, and nothing that this program could install over it.
    fn waits_for_windows(&self) -> bool {
        if self.shared.get().installed != Installed::Machine {
            return false;
        }
        let Some(v) = install::after_restart() else { return false };
        let news = UpdateStatus::AfterRestart(v);
        if self.shared.get().update != news {
            log::write("update", &format!("waiting for Windows to start again: {news:?}"));
            self.show_update(news);
        }
        true
    }

    pub(super) fn check_updates(self: &Rc<Self>, asked: bool) {
        if updater::is_forbidden(&self.shared.get()) || self.waits_for_windows() {
            return;
        }
        {
            let mut u = self.updates.borrow_mut();
            u.asked |= asked;
            if std::mem::replace(&mut u.busy, true) {
                return;
            }
        }
        if asked {
            self.show_update(UpdateStatus::Checking);
        }
        let (s, protected) = {
            let m = self.shared.get();
            (m.now.clone(), install::protects(&m.policies))
        };
        jobs::update(&self.mail, move |_| {
            let step = updater::check_step(&s);
            install::ask_for_protection(protected, matches!(step, Step::Checked(Ok(None))));
            step
        });
    }

    /// Installs the version that was found. Without being asked, only when nobody would notice.
    pub(super) fn install_update(self: &Rc<Self>, asked: bool) {
        if asked && self.asks_about_pictures() {
            return;
        }
        let ready = if asked { self.updates.borrow_mut().ready.take() } else { None };
        if let Some(s) = ready {
            return self.give_way(s);
        }
        // The policy may have arrived after the version was found. The one that is already in its place only has to open.
        if updater::is_forbidden(&self.shared.get()) || self.waits_for_windows() {
            return;
        }
        let Some(release) = self.updates.borrow().release.clone() else {
            if asked {
                self.check_updates(true);
            }
            return;
        };
        let (s, kind, broken) = {
            let m = self.shared.get();
            (m.user.clone(), m.installed, m.state.broken_version.clone())
        };
        if !asked {
            let tired = !update::attempt_is_due(&s, &release.version, time::utc_now()) || broken == release.version;
            if tired || self.shared.get().needs_admin || self.is_unread() {
                return;
            }
            if !self.is_quiet() {
                return self.wait_for_quiet(true);
            }
        }
        self.wait_for_quiet(false);
        {
            let mut u = self.updates.borrow_mut();
            u.asked |= asked;
            if std::mem::replace(&mut u.busy, true) {
                return;
            }
        }
        {
            let mut m = self.shared.edit();
            m.user.last_attempted_auto_update_version = release.version.clone();
            m.user.last_attempted_auto_update_utc = time::utc_now().iso();
            if asked {
                // Whoever insists gives the version another chance.
                m.state.broken_version.clear();
            }
        }
        self.unsaved.set(true);
        self.save();
        self.show_update(UpdateStatus::Downloading(release.version.clone(), 0.0));
        if kind == Installed::Machine {
            if asked && self.shared.get().needs_admin {
                return self.install_with_permission(release);
            }
            guard::ask_relaunch();
            jobs::update(&self.mail, updater::by_task);
        } else {
            let exe = proc::this_exe();
            jobs::update(&self.mail, move |say| {
                let run = || {
                    let net = updater::network()?;
                    updater::swap(&*net, &release, &exe, &paths::updates_dir(), &update::trusted_keys(), say)
                };
                match run() {
                    Ok(s) => Step::Swapped(s),
                    Err(e) => Step::Failed { why: e.to_string(), retry: e.retryable(), needs_admin: false },
                }
            });
        }
    }

    fn install_with_permission(self: &Rc<Self>, release: Release) {
        let owner = self.hub_window().0 as isize;
        jobs::update(&self.mail, move |say| updater::with_permission(owner, &release, say));
    }

    /// Nothing open, nothing being captured and nothing captured in the last minute.
    fn is_quiet(&self) -> bool {
        self.nothing_open() && !self.capturing.get() && self.last_capture.get().is_none_or(|t| t.elapsed() >= QUIET)
    }

    fn wait_for_quiet(&self, waits: bool) {
        self.updates.borrow_mut().waits = waits;
        if waits { self.set_timer(timer::IDLE, RETRY) } else { self.kill_timer(timer::IDLE) }
    }

    /// Every now and then, and as soon as the last window closes.
    pub(super) fn idle_time(self: &Rc<Self>) {
        if !self.updates.borrow().waits || !self.is_quiet() {
            return;
        }
        self.wait_for_quiet(false);
        let ready = self.updates.borrow_mut().ready.take();
        if let Some(s) = ready {
            return self.give_way(s);
        }
        // Somebody may have decided something else while it waited.
        if updater::is_automatic(&self.now()) {
            self.install_update(false);
        }
    }

    fn give_way(self: &Rc<Self>, s: Swap) {
        if self.leaving.replace(true) {
            return;
        }
        self.keep_session();
        self.give_back_print.set(false);
        self.save();
        self.updates.borrow_mut().swap = Some(s);
        window::quit();
    }

    pub(super) fn late_time(&self) {
        self.kill_timer(timer::LATE);
        let status = self.shared.get().update.clone();
        if let UpdateStatus::Installing(v) = status
            && self.updates.borrow().busy
        {
            log::write("update", &format!("{v}: the installer has not closed this program yet"));
            self.show_update(UpdateStatus::Delayed(v));
        }
    }

    pub(super) fn show_update(&self, u: UpdateStatus) {
        self.shared.edit().update = u;
        self.refresh();
    }

    pub(super) fn update_step(self: &Rc<Self>, step: Step) {
        let version = self.updates.borrow().release.as_ref().map(|r| r.version.clone()).unwrap_or_default();
        match step {
            Step::Progress(f) => self.show_update(UpdateStatus::Downloading(version, f)),
            Step::Waiting => self.show_update(UpdateStatus::Waiting(version)),
            Step::Installing => {
                self.set_timer(timer::LATE, LATE);
                self.show_update(UpdateStatus::Installing(version));
            }
            Step::Checked(result) => {
                let asked = {
                    let mut u = self.updates.borrow_mut();
                    u.busy = false;
                    std::mem::take(&mut u.asked)
                };
                self.checked(result, asked);
            }
            Step::Swapped(s) => {
                let asked = {
                    let mut u = self.updates.borrow_mut();
                    u.busy = false;
                    std::mem::take(&mut u.asked)
                };
                if self.is_quiet() || asked && !self.would_lose_a_picture() {
                    return self.give_way(s);
                }
                self.show_update(UpdateStatus::InPlace(version));
                self.updates.borrow_mut().ready = Some(s);
                self.wait_for_quiet(true);
            }
            Step::AfterRestart(v) => {
                let mut u = self.updates.borrow_mut();
                (u.busy, u.asked) = (false, false);
                drop(u);
                self.show_update(UpdateStatus::AfterRestart(v));
            }
            Step::Failed { why, retry, needs_admin } => {
                // The policy may have arrived after the person asked.
                let forbidden = updater::is_forbidden(&self.shared.get());
                let before = std::mem::replace(&mut self.shared.edit().needs_admin, needs_admin);
                let (asked, release) = {
                    let mut u = self.updates.borrow_mut();
                    u.busy = false;
                    // The task of the installer does not do it: Windows asks for an administrator instead.
                    let ask_now = u.asked && needs_admin && !before && !forbidden;
                    (std::mem::take(&mut u.asked), u.release.clone().filter(|_| ask_now))
                };
                log::write("update", &format!("{version}: {why}"));
                if let Some(r) = release {
                    let mut u = self.updates.borrow_mut();
                    (u.busy, u.asked) = (true, true);
                    drop(u);
                    return self.install_with_permission(r);
                }
                if retry {
                    self.shared.edit().user.last_attempted_auto_update_version.clear();
                    self.save_soon();
                }
                self.show_update(if asked {
                    UpdateStatus::InstallFailed(version, why)
                } else {
                    UpdateStatus::Available(version)
                });
            }
        }
    }

    fn checked(self: &Rc<Self>, result: Result<Option<Release>, String>, asked: bool) {
        match result {
            Err(why) => {
                log::write("update", &why);
                if asked {
                    self.show_update(UpdateStatus::CheckFailed(why));
                }
            }
            Ok(found) => {
                // Only an answer counts: without network, the next attempt does not wait a whole day.
                self.shared.edit().user.last_update_check_utc = time::utc_now().iso();
                self.save_soon();
                let known = std::mem::replace(&mut self.updates.borrow_mut().release, found.clone());
                let Some(r) = found else {
                    return self.show_update(if asked { UpdateStatus::UpToDate } else { UpdateStatus::Idle });
                };
                self.show_update(UpdateStatus::Available(r.version.clone()));
                if updater::is_automatic(&self.now()) {
                    self.install_update(false);
                } else if !asked && !self.now().hide_update_settings && known.is_none_or(|k| k.version != r.version) {
                    self.tell(Content::Note {
                        ok: true,
                        title: tf(T::UpdateFound, &[("v", &r.version)]),
                        body: t(T::UpdateCard).into(),
                        read: false,
                        link: Some((t(T::InstallNow).into(), Cmd::InstallUpdate)),
                    });
                }
            }
        }
    }
}
