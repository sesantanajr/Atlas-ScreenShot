//! Runs a view without a window: software rendering, simulated input. Used by the automated tests and to produce the
//! screenshots of the documentation, so they are always in sync with the real interface.

use std::rc::Rc;

use windows::Win32::Foundation::HWND;

use crate::geom::*;
use crate::gfx::{Gfx, Pixels};
use crate::node::*;
use crate::painter::Canvas;
use crate::ui::{Accessible, MemoryClipboard, Output, Ui};
use crate::view::{Effect, Event, Host, Info, View};

pub struct Stage<V: View> {
    pub view: V,
    pub ui: Ui<V::Msg>,
    pub clip: MemoryClipboard,
    pub closed: bool,
    /// What is behind the view: transparent windows need something to be seen.
    pub clear: Color,
    /// Draws like a window that covers the screen, which has no transparency: Windows treats it in another way.
    pub opaque: bool,
    /// Timers that are on, in milliseconds. Time only passes for the animations: send [`Event::Timer`] instead.
    pub timers: std::collections::BTreeMap<u32, u32>,
    canvas: Canvas,
    size: Size,
    scale: f32,
    now: f64,
    dirty: bool,
}

impl<V: View> Stage<V> {
    pub fn new(gfx: &Rc<Gfx>, view: V, size: Size, scale: f32) -> Stage<V> {
        let ui = Ui::new(gfx, view.theme());
        let canvas = Canvas::new(gfx).expect("canvas");
        let mut s = Stage {
            view,
            ui,
            clip: MemoryClipboard::default(),
            closed: false,
            clear: Color::TRANSPARENT,
            opaque: false,
            timers: Default::default(),
            canvas,
            size,
            scale,
            now: 1.0,
            dirty: true,
        };
        s.event(Event::Shown);
        s
    }

    fn info(&self) -> Info {
        Info { size: self.size, scale: self.scale, mica: false, maximized: false, active: true }
    }

    /// Pixels in a DIP. The view may change it, like the capture that goes to another monitor.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn resize(&mut self, size: Size, scale: f32) {
        self.size = size;
        self.scale = scale;
        self.dirty = true;
    }

    /// Draws one frame after `dt` seconds.
    pub fn frame(&mut self, dt: f64) -> Pixels {
        self.draw(dt, true)
    }

    /// With `picture`, everything that is on the screen. Without it, only its first pixel: the same layout and the same
    /// animations, in a fraction of the time.
    fn draw(&mut self, dt: f64, picture: bool) -> Pixels {
        self.now += dt;
        if self.dirty {
            self.dirty = false;
            self.ui.theme = self.view.theme();
            let root = self.view.view(&self.info());
            self.ui.set_root(root);
        }
        let side = |v: f32| if picture { (v * self.scale).round() as u32 } else { 1 };
        let (w, h) = (side(self.size.w), side(self.size.h));
        let (ui, size, now, clear) = (&mut self.ui, self.size, self.now, self.clear);
        let draw = |p: &mut crate::painter::Painter<'_>| ui.paint(p, size, now);
        if self.opaque {
            self.canvas.render_opaque(w, h, self.scale, Color::BLACK, draw)
        } else {
            self.canvas.render(w, h, self.scale, clear, draw)
        }
        .expect("render")
    }

    /// Lets every animation finish.
    fn rest(&mut self) {
        self.draw(0.016, false);
        for _ in 0..240 {
            if !self.ui.animating() && !self.dirty {
                break;
            }
            self.draw(0.033, false);
        }
    }

    /// Lets every animation finish and returns the final picture.
    pub fn settle(&mut self) -> Pixels {
        self.rest();
        self.frame(0.0)
    }

    fn apply(&mut self, out: Output<V::Msg>) -> bool {
        for m in out.msgs {
            self.send(m);
        }
        out.handled
    }

    pub fn send(&mut self, m: V::Msg) {
        let mut host = Host::new(HWND::default(), self.size, self.scale);
        self.view.update(m, &mut host);
        self.dirty = true;
        self.effects(host);
    }

    pub fn event(&mut self, ev: Event) -> bool {
        let mut host = Host::new(HWND::default(), self.size, self.scale);
        let used = self.view.event(ev, &mut host);
        self.dirty = true;
        self.effects(host);
        used
    }

    fn effects(&mut self, host: Host) {
        for fx in host.fx {
            match fx {
                Effect::Close => self.closed = true,
                Effect::Focus(id) => {
                    self.rest();
                    self.ui.set_focus(id, false);
                }
                Effect::SelectAll(id) => self.ui.select_all(id),
                Effect::ScrollTop(id) => self.ui.scroll_to_top(id),
                Effect::Reveal(id) => self.ui.reveal(id),
                Effect::Scale(s) => {
                    // The window keeps its size in pixels.
                    let k = self.scale / s;
                    self.resize(Size { w: self.size.w * k, h: self.size.h * k }, s);
                }
                Effect::Timer(id, ms) => {
                    self.timers.insert(id, ms);
                }
                Effect::KillTimer(id) => {
                    self.timers.remove(&id);
                }
                Effect::Run(_) => {}
            }
        }
    }

    pub fn pointer(&mut self, kind: PointerKind, pos: Point, mods: Mods) -> bool {
        let out = self.ui.pointer(kind, pos, mods);
        self.apply(out)
    }

    pub fn hover(&mut self, pos: Point) {
        self.pointer(PointerKind::Move, pos, Mods::NONE);
        self.rest();
    }

    pub fn click(&mut self, pos: Point) {
        self.rest();
        self.pointer(PointerKind::Move, pos, Mods::NONE);
        self.pointer(PointerKind::Down(Button::Left), pos, Mods::NONE);
        self.pointer(PointerKind::Up(Button::Left), pos, Mods::NONE);
        self.rest();
    }

    pub fn drag(&mut self, a: Point, b: Point, mods: Mods) {
        self.rest();
        self.pointer(PointerKind::Move, a, mods);
        self.pointer(PointerKind::Down(Button::Left), a, mods);
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            self.pointer(PointerKind::Move, pt(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t), mods);
            self.frame(0.016);
        }
        self.pointer(PointerKind::Up(Button::Left), b, mods);
        self.rest();
    }

    pub fn wheel(&mut self, pos: Point, d: f32, mods: Mods) {
        self.rest();
        self.pointer(PointerKind::Move, pos, mods);
        self.pointer(PointerKind::Wheel(d), pos, mods);
        self.rest();
    }

    /// Key press as Windows would deliver it: first to the focused control, then to the view.
    pub fn key(&mut self, vk: u16, mods: Mods) -> bool {
        self.rest();
        let chord = Chord { vk, mods };
        let mut clip = std::mem::take(&mut self.clip);
        let out = self.ui.key(chord, &mut clip);
        self.clip = clip;
        let used = self.apply(out) || self.event(Event::Key { chord, repeat: false });
        self.rest();
        used
    }

    pub fn type_text(&mut self, s: &str) {
        for c in s.chars() {
            let out = self.ui.char(&c.to_string());
            if !self.apply(out) {
                self.event(Event::Text(c.to_string()));
            }
        }
        self.rest();
    }

    pub fn find(&mut self, label: &str) -> Option<Accessible> {
        self.rest();
        self.ui.find(label).cloned()
    }

    /// Clicks the element with this accessible name, scrolling to it when needed.
    pub fn press(&mut self, label: &str) {
        self.rest();
        let a = self.ui.accessible().iter().rev().find(|a| a.label == label && !is_text(a)).cloned();
        let a = a.unwrap_or_else(|| panic!("no element named \"{label}\" on screen; have: {:?}", self.labels()));
        self.ui.reveal(a.id);
        self.rest();
        let a = self.ui.accessible().iter().rev().find(|x| x.id == a.id).cloned().unwrap();
        self.click(a.rect.center());
    }

    pub fn labels(&self) -> Vec<String> {
        self.ui.accessible().iter().filter(|a| !is_text(a)).map(|a| a.label.clone()).collect()
    }
}

fn is_text(a: &Accessible) -> bool {
    matches!(a.role, Role::Label | Role::Message)
}
