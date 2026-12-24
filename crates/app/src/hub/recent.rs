//! Captures of the session.

use super::*;
use crate::model::{Shot, ShotCmd};

pub fn page(cx: &Cx) -> Node<Msg> {
    let th = cx.t;
    let s = cx.s();
    let head = row()
        .fill_w()
        .gap(10.0)
        .cross(Cross::End)
        .child(page_head(th, t(T::RecentTitle), t(T::RecentSubtitle)).fill_w())
        .child_if(!s.disable_save_to_disk, || {
            secondary(th, t(T::OpenFolder), Some(Icon::FolderOpen), Msg::Do(Cmd::OpenFolder))
        })
        .child_if(!cx.m.shots.is_empty(), || {
            secondary(th, t(T::ClearAll), Some(Icon::Trash2), Msg::Do(Cmd::ClearShots))
        });
    let c = col().gap(22.0).child(head);
    if cx.m.shots.is_empty() {
        let key = if s.primary_print_hotkey.is_empty() {
            "Print Screen".into()
        } else {
            capture::spoken(&s.primary_print_hotkey)
        };
        return c.child(capture::empty(th, t(T::RecentEmptyTitle), &tf(T::RecentEmptyText, &[("key", &key)])));
    }
    c.child(col().fill_w().grid(230.0).gap(14.0).children(cx.m.shots.iter().rev().map(|x| shot(cx, x))))
        .child_if(!s.disable_save_to_disk, || {
            row().gap(8.0).child(icon(Icon::Hand, 15.0, th.text3)).child(text(t(T::DragHint), 12.5, th.text3))
        })
}

pub fn shot(cx: &Cx, x: &Shot) -> Node<Msg> {
    let th = cx.t;
    let s = cx.s();
    let act = |ic: Icon, tip: T, c: ShotCmd| icon_button(th, ic, t(tip), Msg::Do(Cmd::Shot(x.id, c))).size(30.0, 30.0);
    let may = |c: ShotCmd| c.is_allowed(s);
    let mode = capture::MODES.iter().find(|m| m.0 == x.mode).map_or(T::ModeRegion, |m| m.1);
    let mut pic = picture(x.thumb.clone());
    pic.kind = Kind::Picture { image: x.thumb.clone(), cover: true, radius: 0.0 };
    let mut thumb = col()
        .fill_w()
        .h(122.0)
        .bg(th.field)
        .clip()
        .child(pic.fill())
        .bg_states(Color::TRANSPARENT, Color::TRANSPARENT)
        .on_click(Msg::Do(Cmd::Shot(x.id, ShotCmd::Edit)))
        .label(format!("{} {}", t(T::Edit), x.at.hms(':')))
        .role(Role::Button);
    if may(ShotCmd::Drag) {
        thumb = thumb.on_drag(Msg::Do(Cmd::Shot(x.id, ShotCmd::Drag)));
    }
    card(th)
        .key(&format!("shot-{}", x.id))
        .fill_w()
        .clip()
        .enter(12.0)
        .border_hover(th.accent_line)
        .child(thumb)
        .child(divider(th))
        .child(
            col()
                .fill_w()
                .pad_ltrb(12.0, 9.0, 6.0, 6.0)
                .gap(3.0)
                .child(text(t(mode), 13.0, th.text).weight(600).one_line())
                .child(
                    text(format!("{} × {} · {:02}:{:02}", x.size.0, x.size.1, x.at.hour, x.at.minute), 12.0, th.text2)
                        .one_line(),
                )
                .child(
                    row()
                        .fill_w()
                        .offset(-7.0, 0.0)
                        .gap(1.0)
                        .child(act(Icon::PencilLine, T::Edit, ShotCmd::Edit))
                        .child(act(Icon::Copy, T::Copy, ShotCmd::Copy))
                        .child_if(may(ShotCmd::Text), || act(Icon::ScanText, T::CopyText, ShotCmd::Text))
                        .child_if(may(ShotCmd::Pin), || act(Icon::Pin, T::Pin, ShotCmd::Pin))
                        .child_if(may(ShotCmd::Save), || act(Icon::Save, T::SaveAs, ShotCmd::Save))
                        .child(spacer())
                        .child(act(Icon::Trash2, T::Remove, ShotCmd::Remove).offset(7.0, 0.0)),
                ),
        )
}
