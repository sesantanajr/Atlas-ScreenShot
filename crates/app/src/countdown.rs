//! Countdown of a delayed capture. It never takes the focus, so an open menu stays open to be captured.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use atlas_ui::*;

use crate::model::Shared;
use crate::strings::{T, t};
use crate::widgets::*;

#[derive(Clone, Debug)]
pub enum Msg {
    Skip,
    Cancel,
}

pub const SIZE: Size = Size { w: 336.0, h: 124.0 };
const TICK: u32 = 1;

pub struct Countdown {
    shared: Shared,
    total: Duration,
    start: Instant,
    /// Tells whoever opened the window if the capture goes on.
    go: Rc<Cell<bool>>,
}

impl Countdown {
    pub fn new(shared: Shared, seconds: u32, go: Rc<Cell<bool>>) -> Countdown {
        Countdown { shared, total: Duration::from_secs(seconds as u64), start: Instant::now(), go }
    }

    /// For pictures of the documentation.
    pub fn with_elapsed(mut self, d: Duration) -> Countdown {
        self.start = Instant::now() - d;
        self
    }

    fn finish(&mut self, go: bool, host: &mut Host) {
        self.go.set(go);
        host.close();
    }
}

impl View for Countdown {
    type Msg = Msg;

    fn theme(&self) -> Rc<Theme> {
        self.shared.theme()
    }

    fn view(&mut self, _: &Info) -> Node<Msg> {
        let th = self.shared.theme();
        let (start, total) = (self.start, self.total);
        let (track, a, b, ink) = (th.field, th.accent, th.accent2, th.text);
        let left = total.saturating_sub(start.elapsed());
        let mut ring = canvas(move |p, r, _| {
            let left = total.saturating_sub(start.elapsed()).as_secs_f32();
            let f = (left / total.as_secs_f32().max(0.1)).clamp(0.0, 1.0);
            let c = r.center();
            let radius = r.w / 2.0 - 3.0;
            p.stroke_ellipse(rect(c.x - radius, c.y - radius, 2.0 * radius, 2.0 * radius), 4.0, track);
            // Arc in small segments, from the top, clockwise.
            let n = (72.0 * f).ceil() as i32;
            let at = |i: f32| {
                let angle = (i / 72.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                pt(c.x + radius * angle.cos(), c.y + radius * angle.sin())
            };
            for i in 0..n {
                let to = ((i + 1) as f32).min(72.0 * f);
                p.line(at(i as f32), at(to), 4.0, a.mix(b, i as f32 / 72.0));
            }
            let s = TextStyle { align: Align::Center, max_lines: 1, face: Face::Display, ..TextStyle::new(24.0, 650) };
            p.text(&format!("{}", left.ceil() as u32), &s, rect(r.x, c.y - 17.0, r.w, 34.0), ink);
        })
        .size(60.0, 60.0);
        if let Kind::Canvas { animated, .. } = &mut ring.kind {
            *animated = true;
        }
        let said = format!("{} {}", t(T::CountdownTitle), left.as_secs_f32().ceil() as u32);
        let card = row()
            .fill()
            .pad(14.0)
            .gap(16.0)
            .child(ring)
            .child(
                col()
                    .fill_w()
                    .gap(8.0)
                    .child(text(t(T::CountdownTitle), 13.5, th.text).weight(620).one_line().label(&said))
                    .child(
                        row()
                            .gap(8.0)
                            .child(primary(&th, t(T::CountdownSkip), None, Msg::Skip).h(32.0).no_focus())
                            .child(secondary(&th, t(T::Cancel), None, Msg::Cancel).h(32.0).no_focus()),
                    ),
            )
            .bg(th.raised)
            .border(1.0, th.line_strong)
            .radius(18.0)
            .shadow(Shadow { blur: 22.0, dy: 7.0, color: Color::rgba(0x000000, 0.36) })
            .block();
        stack().fill().pad(18.0).child(card.key("card").enter(-10.0))
    }

    fn update(&mut self, msg: Msg, host: &mut Host) {
        self.finish(matches!(msg, Msg::Skip), host);
    }

    fn event(&mut self, ev: Event, host: &mut Host) -> bool {
        match ev {
            Event::Shown => {
                self.start = Instant::now();
                host.timer(TICK, self.total.as_millis() as u32);
                true
            }
            Event::Timer(TICK) => {
                host.kill_timer(TICK);
                self.finish(true, host);
                true
            }
            Event::Key { chord, .. } if chord.vk == vk::ESCAPE => {
                self.finish(false, host);
                true
            }
            _ => false,
        }
    }
}
