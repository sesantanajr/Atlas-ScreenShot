//! How the next marks look, and what stays from one capture to the next.

use atlas_core::settings::Settings;
use atlas_core::state::Marks;
use atlas_ui::Color;

use crate::markup::Tool;

/// As on paper, the highlighter and the bar that hides do not have the color of the pens. Each kind of mark also has its
/// own size: a bigger text does not make the arrows thicker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    ink: Color,
    marker: Color,
    bar: Color,
    /// Sizes in DIP.
    line: f32,
    highlight: f32,
    text: f32,
    number: f32,
    /// Strength of the effects.
    effect: f32,
    filled: bool,
    text_filled: bool,
}

impl Default for Style {
    fn default() -> Style {
        Style {
            ink: Color::rgb(0xEF4444),
            marker: Color::rgb(0xFACC15),
            bar: Color::rgb(0x111318),
            line: 3.0,
            highlight: 3.0,
            text: 3.0,
            number: 3.0,
            effect: 14.0,
            filled: false,
            text_filled: false,
        }
    }
}

impl Style {
    /// The preferences, and what the last capture left for the rest.
    pub fn new(s: &Settings, last: &Marks) -> Style {
        let first = Style::default();
        let color = |c: &str, or| Color::parse_hex(c).unwrap_or(or);
        let line = s.stroke_thickness as f32;
        // What comes from a file may be anything.
        let size = |v: Option<f32>, t: Tool| {
            let (min, max, _) = t.sizes().unwrap();
            v.unwrap_or(line).clamp(min, max)
        };
        Style {
            ink: color(&s.stroke_color, first.ink),
            marker: color(&last.marker_color, first.marker),
            bar: color(&last.bar_color, first.bar),
            line: size(None, Tool::Line),
            highlight: size(last.marker_size, Tool::Marker),
            text: size(last.text_size, Tool::Text),
            number: size(last.number_size, Tool::Step),
            effect: size(Some(s.blur_strength as f32), Tool::Blur),
            filled: last.filled,
            text_filled: last.text_filled,
        }
    }

    /// Leaves for the next capture what is not a preference and is not like in `before`. A size that is missing there is
    /// the one of the lines: when that one changes, the others stay as they were.
    pub fn leave(self, before: Style, last: &mut Marks) {
        if self.marker != before.marker {
            last.marker_color = self.marker.to_hex();
        }
        if self.bar != before.bar {
            last.bar_color = self.bar.to_hex();
        }
        let thicker = self.line != before.line;
        for (size, now, old) in [
            (&mut last.marker_size, self.highlight, before.highlight),
            (&mut last.text_size, self.text, before.text),
            (&mut last.number_size, self.number, before.number),
        ] {
            if now != old || thicker && size.is_none() {
                *size = Some(now);
            }
        }
        if self.filled != before.filled {
            last.filled = self.filled;
        }
        if self.text_filled != before.text_filled {
            last.text_filled = self.text_filled;
        }
    }

    /// Only what changed since `was`, over what the other windows left meanwhile.
    pub fn changed(self, was: Style, others: Style) -> Style {
        fn pick<T: PartialEq>(now: T, was: T, others: T) -> T {
            if now == was { others } else { now }
        }
        Style {
            ink: pick(self.ink, was.ink, others.ink),
            marker: pick(self.marker, was.marker, others.marker),
            bar: pick(self.bar, was.bar, others.bar),
            line: pick(self.line, was.line, others.line),
            highlight: pick(self.highlight, was.highlight, others.highlight),
            text: pick(self.text, was.text, others.text),
            number: pick(self.number, was.number, others.number),
            effect: pick(self.effect, was.effect, others.effect),
            filled: pick(self.filled, was.filled, others.filled),
            text_filled: pick(self.text_filled, was.text_filled, others.text_filled),
        }
    }

    pub fn color_mut(&mut self, t: Tool) -> &mut Color {
        match t {
            Tool::Marker => &mut self.marker,
            Tool::Redact => &mut self.bar,
            _ => &mut self.ink,
        }
    }

    pub fn size_mut(&mut self, t: Tool) -> &mut f32 {
        match t {
            Tool::Blur | Tool::Pixelate => &mut self.effect,
            Tool::Marker => &mut self.highlight,
            Tool::Text => &mut self.text,
            Tool::Step => &mut self.number,
            _ => &mut self.line,
        }
    }

    pub fn fill_mut(&mut self, t: Tool) -> &mut bool {
        if t == Tool::Text { &mut self.text_filled } else { &mut self.filled }
    }

    pub fn color(mut self, t: Tool) -> Color {
        *self.color_mut(t)
    }

    pub fn size(mut self, t: Tool) -> f32 {
        *self.size_mut(t)
    }

    pub fn fill(mut self, t: Tool) -> bool {
        *self.fill_mut(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1.x saved thicknesses and strengths that the controls of the capture cannot show, and anybody can edit the files.
    #[test]
    fn what_the_files_say_stays_inside_the_limits() {
        let s =
            Settings { stroke_color: "red".into(), stroke_thickness: 20.0, blur_strength: 32, ..Default::default() };
        let last = Marks {
            marker_color: "yellow".into(),
            text_size: Some(1e9),
            number_size: Some(-4.0),
            ..Default::default()
        };
        let (x, first) = (Style::new(&s, &last), Style::default());
        for t in Tool::ALL {
            assert_eq!(x.color(t), first.color(t));
            if let Some((min, max, _)) = t.sizes() {
                let expected = if t == Tool::Step { min } else { max };
                assert_eq!(x.size(t), expected, "{t:?}");
            }
        }
    }
}
