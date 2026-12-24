//! Capture that stays on the screen, above the other windows.

use std::rc::Rc;

use atlas_ui::node::Kind;
use atlas_ui::*;

use crate::model::{Act, Ask, BY_CARD, Shared};
use crate::output;
use crate::overlay::hud;
use crate::render::Document;
use crate::strings::{T, t};
use crate::tools::{tool, with_key};

#[derive(Clone, Debug)]
pub enum Msg {
    Pointer(CanvasEvent),
    Over(bool),
    Act(Act),
    Save,
    Text,
    Top,
    Reset,
    Close,
}

/// Space around the picture for its shadow.
pub const PAD: f32 = 16.0;
const SAVE: u32 = 1;

pub struct Pin {
    shared: Shared,
    image: Image,
    /// Pixels per DIP of the capture, so it opens with its original size.
    unit: f32,
    pub zoom: f32,
    pub opacity: f32,
    over: bool,
    over_bar: bool,
    top: bool,
    path: Rc<std::cell::RefCell<Option<std::path::PathBuf>>>,
}

impl Pin {
    /// `room` is the free area of the monitor, in DIP: a big capture opens reduced.
    pub fn new(shared: Shared, image: Image, unit: f32, room: Size) -> Pin {
        let s = image.size();
        let zoom = (room.w * 0.8 * unit / s.w).min(room.h * 0.8 * unit / s.h).min(1.0);
        Pin { shared, image, unit, zoom, opacity: 1.0, over: false, over_bar: false, top: true, path: Rc::default() }
    }

    /// Size of the window in DIP.
    pub fn window_size(&self) -> Size {
        let s = self.image.size();
        let k = self.zoom / self.unit;
        size((s.w * k).max(24.0) + 2.0 * PAD, (s.h * k).max(24.0) + 2.0 * PAD)
    }

    fn set_zoom(&mut self, z: f32, host: &mut Host) {
        self.zoom = z.clamp(0.1, 4.0);
        let s = self.window_size();
        host.run(move |h| window::resize_around_center(h, s));
    }

    fn act(&mut self, act: Act, path: Option<std::path::PathBuf>) {
        self.shared.ask(Ask::Edited { window: BY_CARD, act, px: self.image.px().clone(), bare: None, path });
    }

    fn save(&mut self, host: &mut Host) {
        if self.shared.get().now.disable_save_to_disk {
            return;
        }
        let (shared, slot) = (self.shared.clone(), self.path.clone());
        host.run(move |h| {
            if let Some(p) = output::ask_path(h, &shared) {
                *slot.borrow_mut() = Some(p);
                output::ring(h, SAVE);
            }
        });
    }

    fn read(&mut self) {
        if !self.shared.get().now.disable_ocr {
            self.shared.ask(Ask::Read { codes: false, doc: Document::plain(self.image.clone()), window: BY_CARD });
        }
    }

    fn bar(&self, th: &Theme) -> Node<Msg> {
        let model = self.shared.get();
        let s = &model.now;
        let small = |n: Node<Msg>| n.size(30.0, 30.0);
        hud(
            th,
            row()
                .pad(4.0)
                .gap(1.0)
                .child(small(tool(th, Icon::Copy, &with_key(t(T::Copy), "Ctrl+C"), false, Msg::Act(Act::Copy))))
                .child_if(!s.disable_save_to_disk, || {
                    small(tool(th, Icon::Save, &with_key(t(T::SaveFile), "Ctrl+S"), false, Msg::Save))
                })
                .child_if(!s.disable_ocr, || {
                    small(tool(th, Icon::ScanText, &with_key(t(T::ReadText), "O"), false, Msg::Text))
                })
                .child(small(tool(th, if self.top { Icon::Pin } else { Icon::PinOff }, t(T::PinTop), false, Msg::Top)))
                .child_if((self.zoom - 1.0).abs() > 0.01 || self.opacity < 1.0, || {
                    small(tool(th, Icon::RotateCcw, t(T::PinReset), false, Msg::Reset))
                })
                .child(small(tool(th, Icon::X, &with_key(t(T::PinClose), "Esc"), false, Msg::Close))),
            11.0,
        )
        .on_hover(Msg::Over)
        .key("pin-bar")
        .enter(-4.0)
    }
}

impl View for Pin {
    type Msg = Msg;

    fn theme(&self) -> Rc<Theme> {
        self.shared.theme()
    }

    fn view(&mut self, info: &Info) -> Node<Msg> {
        let th = self.shared.theme();
        let (image, scale) = (self.image.clone(), info.scale);
        let (line, active) = (th.accent_text, info.active || self.over || self.over_bar);
        let mut picture = canvas(move |p, r, _| {
            p.shadow(r, 6.0, Shadow { blur: 18.0, dy: 5.0, color: Color::rgba(0x000000, 0.4) });
            let exact = (image.size().w - r.w * scale).abs() < 1.0;
            p.clip_round(r, 6.0, |p| p.image(&image, r, None, !exact));
            let c = if active { line } else { Color::rgba(0x808080, 0.45) };
            p.stroke_round(r, 6.0, 1.0, c);
        })
        .fill()
        .cursor(Cursor::Move);
        if let Kind::Canvas { pointer, .. } = &mut picture.kind {
            *pointer = Some(Rc::new(|e| Some(Msg::Pointer(e))));
        }
        let room = self.window_size().w - 2.0 * PAD;
        let show = (self.over || self.over_bar) && room > 210.0;
        stack()
            .fill()
            .child(stack().fill().pad(PAD).opacity(self.opacity).child(picture))
            .child_if(show, || self.bar(&th).place(1.0, 0.0).offset(-PAD - 8.0, PAD + 8.0))
    }

    fn update(&mut self, msg: Msg, host: &mut Host) {
        match msg {
            Msg::Pointer(e) => match e.kind {
                PointerKind::Down(Button::Left) => host.run(window::drag_window),
                PointerKind::Double => host.close(),
                PointerKind::Move => self.over = true,
                PointerKind::Leave => self.over = false,
                PointerKind::Wheel(d) if e.mods.ctrl => self.set_zoom(self.zoom * 1.1f32.powf(d), host),
                PointerKind::Wheel(d) => self.opacity = (self.opacity + 0.08 * d).clamp(0.25, 1.0),
                _ => {}
            },
            Msg::Over(on) => self.over_bar = on,
            Msg::Act(a) => self.act(a, None),
            Msg::Save => self.save(host),
            Msg::Text => self.read(),
            Msg::Top => {
                self.top = !self.top;
                let on = self.top;
                host.run(move |h| window::set_topmost(h, on));
            }
            Msg::Reset => {
                self.opacity = 1.0;
                self.set_zoom(1.0, host);
            }
            Msg::Close => host.close(),
        }
    }

    fn event(&mut self, ev: Event, host: &mut Host) -> bool {
        match ev {
            Event::Key { chord: c, .. } => {
                let key = |k: u8| c.vk == k as u16;
                match c.mods {
                    Mods::NONE if c.vk == vk::ESCAPE => host.close(),
                    Mods::NONE if key(b'O') => self.read(),
                    Mods::CTRL if key(b'C') => self.act(Act::Copy, None),
                    Mods::CTRL if key(b'S') => self.save(host),
                    Mods::CTRL if key(b'0') => self.set_zoom(1.0, host),
                    _ => return false,
                }
                true
            }
            Event::Timer(SAVE) => {
                host.kill_timer(SAVE);
                let path = self.path.borrow_mut().take();
                if path.is_some() {
                    self.act(Act::Save, path);
                }
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use atlas_ui::headless::Stage;

    use super::*;
    use crate::model::Model;

    #[test]
    fn the_buttons_are_there_only_while_the_pointer_is_over_the_picture() {
        gfx::init_com();
        let g = Gfx::new(Driver::Software).unwrap();
        let v = Pin::new(Shared::new(Model::default()), Image::new(Pixels::new(600, 400)), 1.0, size(1536.0, 820.0));
        let z = v.window_size();
        let mut s = Stage::new(&g, v, z, 1.0);
        let close = with_key(t(T::PinClose), "Esc");
        let away = |s: &mut Stage<Pin>| {
            s.pointer(PointerKind::Leave, pt(-1.0, -1.0), Mods::NONE);
            s.find(&close).is_none()
        };
        assert!(s.find(&close).is_none());
        s.hover(pt(300.0, 300.0));
        let button = s.find(&close).expect("over the picture").rect.center();
        s.hover(button);
        assert!(s.find(&close).is_some(), "over the buttons themselves");
        assert!(away(&mut s));
        // Windows moves the window from here on, and is the one that sees the mouse button go up.
        s.hover(pt(300.0, 300.0));
        s.pointer(PointerKind::Down(Button::Left), pt(300.0, 300.0), Mods::NONE);
        s.ui.let_go();
        assert!(s.find(&close).is_some());
        assert!(away(&mut s));
    }
}
