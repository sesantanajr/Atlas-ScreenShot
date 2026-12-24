//! Policies, protection and diagnostics.

use super::*;
use crate::model::Installed;

pub fn page(cx: &Cx) -> Node<Msg> {
    let (th, s) = (cx.t, cx.s());
    let (entries, unknown) = (cx.m.policies.entries(), cx.m.policies.unknown());
    let line = |name: &str| {
        let name = text(name, 13.0, th.text).weight(550).fill_w();
        row().fill_w().min_h(42.0).pad_xy(16.0, 8.0).gap(12.0).child(name)
    };
    let list = if entries.is_empty() && unknown.is_empty() {
        card(th).fill_w().pad(20.0).child(
            row().fill_w().gap(14.0).child(tile(th, Icon::ShieldCheck)).child(body(th, t(T::PoliciesNone)).fill_w()),
        )
    } else {
        let rows = entries.iter().map(|e| {
            line(&e.name)
                .child(text(e.value.clone(), 13.0, th.text2).face(Face::Mono).font_size(12.0).one_line().max_w(260.0))
                .child_if(!e.enforced, || badge(t(T::PolicySuggested), th.text2, th.field))
                .child(badge(
                    t(if e.machine { T::PolicyMachine } else { T::PolicyUser }),
                    th.accent_text,
                    th.accent_soft,
                ))
        });
        // It has no effect, and whoever wrote it would look for the reason somewhere else.
        let wrong = unknown
            .iter()
            .map(|name| line(name).child(badge(t(T::PolicyUnknown), th.warning, th.warning.with_alpha(0.14))));
        group(th, "", rows.chain(wrong).collect())
    };
    let mut protection = vec![
        cx.switch("PreventUserExit", Icon::Lock, T::PreventExit, T::PreventExitText, s.prevent_user_exit, |s, v| {
            s.prevent_user_exit = v
        }),
        cx.switch(
            "EnableWatchdogGuardian",
            Icon::Repeat,
            T::Watchdog,
            T::WatchdogText,
            s.enable_watchdog_guardian,
            |s, v| s.enable_watchdog_guardian = v,
        ),
        cx.switch("ProtectProcessDacl", Icon::Shield, T::Dacl, T::DaclText, s.protect_process_dacl, |s, v| {
            s.protect_process_dacl = v
        }),
    ];
    protection.truncate(3);
    let mut tools = vec![setting(th, Icon::FileText, t(T::Diagnostics), t(T::DiagnosticsText), {
        secondary(th, t(T::CopyReport), Some(Icon::Copy), Msg::Do(Cmd::CopyReport))
    })];
    if cx.m.installed == Installed::Portable {
        tools.push(setting(th, Icon::Download, t(T::InstallHere), t(T::InstallHereText), {
            secondary(th, t(T::Install), None, Msg::Do(Cmd::InstallHere))
        }));
    }
    col()
        .gap(24.0)
        .child(page_head(th, t(T::NavOrganization), t(T::OrgSubtitle)))
        .child(col().gap(8.0).child(text(t(T::Policies), 13.0, th.text2).weight(600).pad_xy(4.0, 0.0)).child(list))
        .child(group(th, t(T::Protection), protection))
        .child(group(th, "", tools))
}
