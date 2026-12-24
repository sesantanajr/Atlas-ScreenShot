//! Card in the corner of the screen: the capture that was just made, or a short message.

use std::path::Path;
use std::rc::Rc;

use atlas_ui::*;

use crate::model::{Cmd, Shared, ShotCmd};
use crate::overlay::{Found, web_address};
use crate::strings::{T, t, tf};
use crate::tools::tool;
use crate::widgets::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Capture of the history, with a title.
    Shot { id: u64, title: String, ok: bool },
    Note {
        ok: bool,
        title: String,
        body: String,
        /// The body is what was on the screen: it never leaves the card.
        read: bool,
        link: Option<(String, Cmd)>,
    },
}

impl Content {
    pub fn note(ok: bool, title: &str, body: &str) -> Content {
        Content::Note { ok, title: title.into(), body: body.into(), read: false, link: None }
    }
}

#[derive(Clone, Debug)]
pub enum Msg {
    Show(Content),
    Over(bool),
    Do(Cmd),
    Close,
}

const HIDE: u32 = 1;
/// Space for the shadow around the card.
pub const PAD: f32 = 18.0;
const W: f32 = 344.0;
const THUMB: f32 = 176.0;

pub struct Card {
    shared: Shared,
    pub content: Content,
    over: bool,
}

impl Card {
    pub fn new(shared: Shared, content: Content) -> Card {
        Card { shared, content, over: false }
    }

    /// Size of the window in DIP.
    pub fn window_size(&self) -> Size {
        let h = match &self.content {
            Content::Shot { .. } => THUMB + 12.0 + 44.0 + 42.0 + 10.0,
            Content::Note { title, body, link, .. } => {
                let lines = |s: &str, st: TextStyle, w: f32| {
                    if s.is_empty() {
                        return 0.0;
                    }
                    window::gfx().map_or(40.0, |g| g.text.borrow_mut().block(s, &st, w).size.h)
                };
                let w = W - 32.0 - 34.0 - 30.0;
                let b = lines(body, body_style(), w);
                34.0 + lines(title, title_style(), w)
                    + if b > 0.0 { b + 5.0 } else { 0.0 }
                    + if link.is_some() { 42.0 } else { 0.0 }
            }
        };
        size(W + 2.0 * PAD, h.ceil() + 2.0 * PAD)
    }

    fn life(&self) -> u32 {
        match &self.content {
            Content::Shot { .. } => 6000,
            Content::Note { ok, title, body, .. } => {
                reading_time(&format!("{title}{body}")) + if *ok { 0 } else { 3000 }
            }
        }
    }

    fn shot(&self, th: &Theme, id: u64, title: &str, ok: bool) -> Option<Node<Msg>> {
        let model = self.shared.get();
        let shot = model.shots.iter().find(|s| s.id == id)?;
        let s = &model.now;
        let act = |c: ShotCmd| Msg::Do(Cmd::Shot(id, c));
        let mut thumb = picture(shot.thumb.clone()).fill_w().h(THUMB);
        thumb.kind = Kind::Picture { image: shot.thumb.clone(), cover: true, radius: 0.0 };
        let (ic, c) = if ok { (Icon::CircleCheck, th.success) } else { (Icon::CircleAlert, th.danger) };
        let about = match &shot.path {
            Some(p) => file_name(p),
            None => format!("{} × {} px", shot.size.0, shot.size.1),
        };
        let b = |ic: Icon, tip: &str, c: ShotCmd| tool(th, ic, tip, false, act(c)).size(34.0, 32.0);
        let may = |c: ShotCmd| c.is_allowed(s);
        let mut cover = stack()
            .fill_w()
            .h(THUMB)
            .clip()
            .bg(th.field)
            .child(thumb)
            .on_click(act(ShotCmd::Edit))
            .no_focus()
            .cursor(Cursor::Hand)
            .label(t(T::Edit))
            .role(Role::Button);
        if may(ShotCmd::Drag) {
            cover = cover.on_drag(act(ShotCmd::Drag)).tip(t(T::DragHint));
        }
        Some(
            col()
                .fill()
                .child(cover)
                .child(
                    row()
                        .fill_w()
                        .pad_ltrb(16.0, 12.0, 12.0, 0.0)
                        .gap(11.0)
                        .child(icon(ic, 19.0, c))
                        .child(
                            col()
                                .fill_w()
                                .gap(1.0)
                                .child(text(title, 13.5, th.text).weight(640).max_lines(2).role(Role::Message))
                                .child(text(about, 12.0, th.text3).one_line()),
                        )
                        .child(tool(th, Icon::X, t(T::Close), false, Msg::Close).size(28.0, 28.0)),
                )
                .child(spacer())
                .child(
                    row()
                        .fill_w()
                        .pad_ltrb(12.0, 0.0, 12.0, 10.0)
                        .gap(2.0)
                        .child(secondary(th, t(T::Edit), Some(Icon::PencilLine), act(ShotCmd::Edit)).h(32.0).no_focus())
                        .child(spacer())
                        .child(b(Icon::Copy, t(T::Copy), ShotCmd::Copy))
                        .child_if(may(ShotCmd::Text), || b(Icon::ScanText, t(T::CopyText), ShotCmd::Text))
                        .child_if(may(ShotCmd::Pin), || b(Icon::Pin, t(T::Pin), ShotCmd::Pin))
                        .child_if(may(ShotCmd::Save), || {
                            if shot.path.is_some() {
                                b(Icon::FolderOpen, t(T::OpenFile), ShotCmd::ShowInFolder)
                            } else {
                                b(Icon::Save, t(T::SaveFile), ShotCmd::Save)
                            }
                        }),
                ),
        )
    }

    fn note(&self, th: &Theme, ok: bool, title: &str, about: &str, link: Option<&(String, Cmd)>) -> Node<Msg> {
        let (ic, c) = if ok { (Icon::CircleCheck, th.success) } else { (Icon::CircleAlert, th.warning) };
        row()
            .fill()
            .cross(Cross::Start)
            .pad_ltrb(16.0, 16.0, 10.0, 14.0)
            .gap(13.0)
            .child(icon(ic, 21.0, c))
            .child(
                col()
                    .fill_w()
                    .gap(5.0)
                    .child(styled(title, title_style(), th.text).role(Role::Message))
                    .child_if(!about.is_empty(), || styled(about, body_style(), th.text2))
                    .child_opt(link.map(|(name, cmd)| {
                        row()
                            .pad_ltrb(0.0, 5.0, 0.0, 0.0)
                            .child(secondary(th, name, None, Msg::Do(cmd.clone())).h(32.0).no_focus())
                    })),
            )
            .child(tool(th, Icon::X, t(T::Close), false, Msg::Close).size(28.0, 28.0).offset(0.0, -4.0))
    }
}

fn title_style() -> TextStyle {
    TextStyle { max_lines: 2, ..TextStyle::new(13.5, 640) }
}

fn body_style() -> TextStyle {
    TextStyle { max_lines: 5, leading: 1.4, ..TextStyle::new(12.5, 420) }
}

fn styled<M>(s: &str, st: TextStyle, c: Color) -> Node<M> {
    text(s, st.size, c).weight(st.weight).leading(st.leading).max_lines(st.max_lines)
}

pub fn file_name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Title of the card of a finished capture.
pub fn title_of(copied: bool, path: Option<&Path>) -> String {
    match (copied, path) {
        (true, None) => t(T::CaptureCopied).into(),
        (_, Some(_)) => t(T::CaptureSaved).into(),
        _ => t(T::CaptureReady).into(),
    }
}

/// What was read on the screen, or why it could not be.
pub fn read(f: &Found) -> Content {
    match &f.text {
        Ok(s) => {
            let link = web_address(s).map(|u| (t(T::OpenAddress).to_owned(), Cmd::Link(u.to_owned())));
            Content::Note { ok: f.copied, title: t(f.title()).into(), body: s.trim().to_owned(), read: true, link }
        }
        Err(why) => Content::note(false, why, ""),
    }
}

impl Content {
    /// In one line, for the log and for whoever is looking at a window of the program.
    pub fn line(&self) -> String {
        match self {
            Content::Note { ok: false, title, body, read: false, .. } if !body.is_empty() => format!("{title}. {body}"),
            Content::Shot { title, .. } | Content::Note { title, .. } => title.clone(),
        }
    }
}

/// Message about a file that could not be written.
pub fn save_failed(why: &str) -> Content {
    Content::note(false, &tf(T::SaveFailed, &[("why", why)]), "")
}

impl View for Card {
    type Msg = Msg;

    fn theme(&self) -> Rc<Theme> {
        self.shared.theme()
    }

    fn view(&mut self, _: &Info) -> Node<Msg> {
        let th = self.shared.theme();
        let inside = match &self.content {
            Content::Shot { id, title, ok } => {
                self.shot(&th, *id, title, *ok).unwrap_or_else(|| self.note(&th, *ok, title, "", None))
            }
            Content::Note { ok, title, body, link, .. } => self.note(&th, *ok, title, body, link.as_ref()),
        };
        let card = stack()
            .fill()
            .clip()
            .bg(th.raised)
            .border(1.0, th.line_strong)
            .radius(16.0)
            .shadow(Shadow { blur: 22.0, dy: 7.0, color: Color::rgba(0x000000, 0.36) })
            .block()
            .on_hover(Msg::Over)
            .child(inside);
        stack().fill().pad(PAD).child(card.key("card").enter(16.0))
    }

    fn update(&mut self, msg: Msg, host: &mut Host) {
        match msg {
            Msg::Show(c) => {
                self.content = c;
                let s = self.window_size();
                host.run(move |h| crate::screen::move_to_corner(h, s));
                if !self.over {
                    host.timer(HIDE, self.life());
                }
            }
            Msg::Over(on) => {
                self.over = on;
                if on { host.kill_timer(HIDE) } else { host.timer(HIDE, 1800) }
            }
            Msg::Do(c) => {
                let keep = matches!(c, Cmd::Shot(_, ShotCmd::Drag | ShotCmd::Copy | ShotCmd::Save | ShotCmd::Text));
                self.shared.send(c);
                if !keep {
                    host.close();
                }
            }
            Msg::Close => host.close(),
        }
    }

    fn event(&mut self, ev: Event, host: &mut Host) -> bool {
        match ev {
            Event::Shown => {
                host.timer(HIDE, self.life());
                true
            }
            Event::Timer(HIDE) => {
                host.kill_timer(HIDE);
                host.close();
                true
            }
            _ => false,
        }
    }
}
