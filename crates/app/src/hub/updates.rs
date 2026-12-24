//! Updates.

use atlas_core::settings::UpdateMode;
use atlas_core::time::Date;

use super::*;
use crate::model::UpdateStatus;

pub fn page(cx: &Cx) -> Node<Msg> {
    let (th, s) = (cx.t, cx.s());
    let head = page_head(th, t(T::NavUpdates), t(T::UpdatesSubtitle));
    let modes = [
        (UpdateMode::Auto, t(T::UpdateModeAuto).to_owned()),
        (UpdateMode::Notify, t(T::UpdateModeNotify).to_owned()),
        (UpdateMode::Manual, t(T::UpdateModeManual).to_owned()),
        (UpdateMode::Off, t(T::UpdateModeOff).to_owned()),
    ];
    let hours = |n: i32| match n {
        24 => t(T::OneDay).to_owned(),
        n if n % 24 == 0 => tf(T::Days, &[("n", &(n / 24).to_string())]),
        n => tf(T::Hours, &[("n", &n.to_string())]),
    };
    let mut every = vec![6, 12, 24, 72, 168];
    if !every.contains(&s.update_check_interval_hours) {
        every.push(s.update_check_interval_hours);
        every.sort_unstable();
    }
    let every: Vec<_> = every.into_iter().map(|n| (n, hours(n))).collect();
    let mut rows = vec![cx.row("AutoUpdateMode", Icon::Rocket, T::UpdateMode, "", {
        cx.choice("AutoUpdateMode", s.auto_update_mode, &modes, |s, v| {
            s.auto_update_mode = v;
            s.enable_auto_update = v != UpdateMode::Off;
        })
        .min_w(190.0)
    })];
    if matches!(s.auto_update_mode, UpdateMode::Auto | UpdateMode::Notify) {
        rows.push(cx.row("UpdateCheckIntervalHours", Icon::Clock, T::UpdateEvery, "", {
            cx.choice("UpdateCheckIntervalHours", s.update_check_interval_hours, &every, |s, v| {
                s.update_check_interval_hours = v
            })
        }));
    }
    let fact = |ic: Icon, title: T, about: T| {
        card(th)
            .fill_w()
            .pad(16.0)
            .gap(8.0)
            .child(tile(th, ic))
            .child(text(t(title), 14.0, th.text).weight(600).pad_ltrb(0.0, 4.0, 0.0, 0.0))
            .child(small(th, t(about)))
    };
    col().gap(22.0).child(head).child_opt(away(cx)).child(status(cx)).child(group(th, "", rows)).child(
        col().fill_w().grid(280.0).gap(12.0).child(fact(Icon::ShieldCheck, T::SafeTitle, T::SafeText)).child(fact(
            Icon::Moon,
            T::QuietTitle,
            T::QuietText,
        )),
    )
}

fn status(cx: &Cx) -> Node<Msg> {
    let (th, s) = (cx.t, cx.s());
    let version = tf(T::InstalledVersion, &[("v", crate::model::VERSION)]);
    let off = crate::updater::is_off(s);
    let forbidden = crate::updater::is_forbidden(cx.m);
    let checked = Date::parse_iso(&s.last_update_check_utc).map(|d| tf(T::LastChecked, &[("when", &when(d))]));
    let idle_line = match &checked {
        Some(c) => format!("{version}  ·  {c}"),
        None => version.clone(),
    };
    let ok = (Icon::CircleCheck, th.success);
    let busy = (Icon::RefreshCw, th.accent_text);
    let bad = (Icon::CircleAlert, th.danger);
    let check = |primary_look: bool| {
        let f = if primary_look { primary::<Msg> } else { secondary::<Msg> };
        f(th, t(T::CheckNow), Some(Icon::RefreshCw), Msg::Do(Cmd::CheckUpdates))
    };
    let install = |label: T| primary(th, t(label), Some(Icon::Download), Msg::Do(Cmd::InstallUpdate));
    let mut progress = None;
    let (look, title, about, action) = match &cx.m.update {
        UpdateStatus::Idle
        | UpdateStatus::UpToDate
        | UpdateStatus::Available(_)
        | UpdateStatus::CheckFailed(_)
        | UpdateStatus::InstallFailed(..)
            if forbidden =>
        {
            ((Icon::Building2, th.text2), t(T::UpdateManaged).to_owned(), t(T::UpdateManagedText).to_owned(), None)
        }
        UpdateStatus::Idle if off => ((Icon::Power, th.text3), t(T::UpdateOff).to_owned(), version, Some(check(false))),
        UpdateStatus::Idle => (ok, t(T::UpdateIdle).to_owned(), idle_line, Some(check(false))),
        UpdateStatus::Checking => (busy, t(T::UpdateChecking).to_owned(), version, None),
        UpdateStatus::UpToDate => (ok, t(T::UpToDate).to_owned(), idle_line, Some(check(false))),
        UpdateStatus::Available(v) => (
            (Icon::Sparkles, th.accent_text),
            tf(T::UpdateFound, &[("v", v)]),
            if cx.m.state.broken_version == *v {
                tf(T::UpdateBroken, &[("v", v)])
            } else if crate::updater::is_automatic(s) && !cx.m.needs_admin {
                t(T::UpdateFoundAuto).to_owned()
            } else {
                version
            },
            Some(install(T::InstallNow)),
        ),
        UpdateStatus::Downloading(v, f) => {
            progress = Some(*f);
            (busy, tf(T::UpdateDownloading, &[("v", v)]), format!("{:.0}%", f * 100.0), None)
        }
        UpdateStatus::Waiting(v) => {
            ((Icon::Clock, th.accent_text), tf(T::UpdateWaiting, &[("v", v)]), t(T::UpdateWaitingText).to_owned(), None)
        }
        UpdateStatus::Installing(v) => {
            (busy, tf(T::UpdateApplying, &[("v", v)]), t(T::UpdateApplyingText).to_owned(), None)
        }
        UpdateStatus::InPlace(v) => {
            let restart = primary(th, t(T::RestartNow), Some(Icon::RotateCcw), Msg::Do(Cmd::InstallUpdate));
            (ok, tf(T::UpdateInPlace, &[("v", v)]), t(T::UpdateInPlaceText).to_owned(), Some(restart))
        }
        UpdateStatus::Delayed(v) => {
            (busy, tf(T::UpdateApplying, &[("v", v)]), t(T::UpdateDelayedText).to_owned(), None)
        }
        UpdateStatus::AfterRestart(v) => (
            (Icon::RotateCcw, th.accent_text),
            tf(T::UpdateAfterRestart, &[("v", v)]),
            t(T::UpdateAfterRestartText).to_owned(),
            None,
        ),
        UpdateStatus::CheckFailed(why) => (bad, t(T::UpdateCheckFailed).to_owned(), why.clone(), Some(check(false))),
        UpdateStatus::InstallFailed(_, why) => {
            (bad, t(T::UpdateFailed).to_owned(), why.clone(), Some(install(T::TryAgain)))
        }
    };
    let spin = look.0 == Icon::RefreshCw;
    let (glyph, color) = look;
    let emblem = canvas(move |p, r, s| {
        p.fill_ellipse(r, color.with_alpha(0.14));
        let q = rect(r.center().x - 13.0, r.center().y - 13.0, 26.0, 26.0);
        if spin {
            p.rotated((s.time * 220.0 % 360.0) as f32, q.center(), |p| p.icon(glyph, q, color, 1.9));
            p.again = true;
        } else {
            p.icon(glyph, q, color, 1.9);
        }
    })
    .size(56.0, 56.0);
    let bar = progress.map(|f| {
        let (track, a, b) = (th.text.with_alpha(0.1), th.accent, th.accent2);
        canvas(move |p, r, _| {
            p.fill_round(r, 3.0, track);
            p.fill_round(rect(r.x, r.y, (r.w * f).max(6.0), r.h), 3.0, Fill::diagonal(a, b));
        })
        .fill_w()
        .h(6.0)
        .offset(0.0, 6.0)
    });
    let newer = match &cx.m.update {
        UpdateStatus::Available(v) | UpdateStatus::InPlace(v) | UpdateStatus::InstallFailed(v, _) => Some(v.clone()),
        _ => None,
    };
    card(th).fill_w().pad(22.0).child(
        row()
            .fill_w()
            .gap(18.0)
            .child(emblem)
            .child(
                col()
                    .fill_w()
                    .gap(4.0)
                    .child(text(title, 17.0, th.text).weight(620).face(Face::Display).role(Role::Heading))
                    .child(small(th, about))
                    .child_opt(bar),
            )
            .child_opt(newer.and_then(|v| {
                let source = atlas_core::update::Source::parse(&s.custom_update_url)?;
                let page = atlas_core::update::Release::new(&source, &v).page();
                Some(link(th, t(T::WhatsNew), Some(Icon::ExternalLink), Msg::Do(Cmd::Link(page))))
            }))
            .child_opt(action),
    )
}

/// Date and time in the local time zone.
fn when(utc: Date) -> String {
    let d = utc.to_local();
    format!("{:02}/{:02}/{} {:02}:{:02}", d.day, d.month, d.year, d.hour, d.minute)
}
