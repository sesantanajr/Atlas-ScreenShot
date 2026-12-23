//! Plain geometry and color values shared by layout and painting. Everything is in device independent pixels (DIP).

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub const fn pt(x: f32, y: f32) -> Point {
    Point { x, y }
}

impl Point {
    pub fn offset(self, dx: f32, dy: f32) -> Point {
        pt(self.x + dx, self.y + dy)
    }

    pub fn distance(self, other: Point) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub w: f32,
    pub h: f32,
}

pub const fn size(w: f32, h: f32) -> Size {
    Size { w, h }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

impl Rect {
    /// Rectangle between two arbitrary corners.
    pub fn from_points(a: Point, b: Point) -> Rect {
        rect(a.x.min(b.x), a.y.min(b.y), (a.x - b.x).abs(), (a.y - b.y).abs())
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn center(&self) -> Point {
        pt(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn origin(&self) -> Point {
        pt(self.x, self.y)
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.right() && p.y < self.bottom()
    }

    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }

    /// Grows (or shrinks, with a negative amount) every side.
    pub fn inflate(&self, d: f32) -> Rect {
        rect(self.x - d, self.y - d, (self.w + 2.0 * d).max(0.0), (self.h + 2.0 * d).max(0.0))
    }

    pub fn offset(&self, dx: f32, dy: f32) -> Rect {
        rect(self.x + dx, self.y + dy, self.w, self.h)
    }

    pub fn inset(&self, e: Edges) -> Rect {
        rect(self.x + e.l, self.y + e.t, (self.w - e.l - e.r).max(0.0), (self.h - e.t - e.b).max(0.0))
    }

    pub fn intersect(&self, o: Rect) -> Rect {
        let x = self.x.max(o.x);
        let y = self.y.max(o.y);
        rect(x, y, (self.right().min(o.right()) - x).max(0.0), (self.bottom().min(o.bottom()) - y).max(0.0))
    }

    pub fn union(&self, o: Rect) -> Rect {
        let x = self.x.min(o.x);
        let y = self.y.min(o.y);
        rect(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }

    pub fn round(&self) -> Rect {
        let (x, y) = (self.x.round(), self.y.round());
        rect(x, y, self.right().round() - x, self.bottom().round() - y)
    }

    /// Moves the rectangle so it stays inside `area` (the top-left corner wins when it does not fit).
    pub fn clamp_into(&self, area: Rect) -> Rect {
        let x = self.x.min(area.right() - self.w).max(area.x);
        let y = self.y.min(area.bottom() - self.h).max(area.y);
        rect(x, y, self.w, self.h)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub l: f32,
    pub t: f32,
    pub r: f32,
    pub b: f32,
}

impl Edges {
    pub const fn all(v: f32) -> Edges {
        Edges { l: v, t: v, r: v, b: v }
    }

    pub const fn xy(x: f32, y: f32) -> Edges {
        Edges { l: x, t: y, r: x, b: y }
    }

    pub const fn new(l: f32, t: f32, r: f32, b: f32) -> Edges {
        Edges { l, t, r, b }
    }

    pub fn w(&self) -> f32 {
        self.l + self.r
    }

    pub fn h(&self) -> f32 {
        self.t + self.b
    }
}

/// Straight (not premultiplied) sRGB color.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
    pub const WHITE: Color = Color::rgb(0xFFFFFF);
    pub const BLACK: Color = Color::rgb(0x000000);

    pub const fn rgb(hex: u32) -> Color {
        Color {
            r: ((hex >> 16) & 0xFF) as f32 / 255.0,
            g: ((hex >> 8) & 0xFF) as f32 / 255.0,
            b: (hex & 0xFF) as f32 / 255.0,
            a: 1.0,
        }
    }

    pub const fn rgba(hex: u32, a: f32) -> Color {
        let c = Color::rgb(hex);
        Color { a, ..c }
    }

    pub const fn with_alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }

    /// Multiplies the current alpha.
    pub fn fade(self, f: f32) -> Color {
        Color { a: self.a * f, ..self }
    }

    pub fn mix(self, o: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let l = |a: f32, b: f32| a + (b - a) * t;
        // Interpolating towards or from a transparent color must not darken through black.
        if self.a <= 0.0 {
            return Color { a: l(self.a, o.a), ..o };
        }
        if o.a <= 0.0 {
            return Color { a: l(self.a, o.a), ..self };
        }
        Color { r: l(self.r, o.r), g: l(self.g, o.g), b: l(self.b, o.b), a: l(self.a, o.a) }
    }

    /// What is seen when this color is painted over an opaque one.
    pub fn over(self, back: Color) -> Color {
        let l = |a: f32, b: f32| b + (a - b) * self.a;
        Color { r: l(self.r, back.r), g: l(self.g, back.g), b: l(self.b, back.b), a: 1.0 }
    }

    pub fn parse_hex(s: &str) -> Option<Color> {
        let s = s.trim().trim_start_matches('#');
        if s.len() != 6 {
            return None;
        }
        u32::from_str_radix(s, 16).ok().map(Color::rgb)
    }

    pub fn to_hex(self) -> String {
        let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02X}{:02X}{:02X}", b(self.r), b(self.g), b(self.b))
    }

    /// Relative luminance (WCAG).
    pub fn luminance(self) -> f32 {
        let f = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        0.2126 * f(self.r) + 0.7152 * f(self.g) + 0.0722 * f(self.b)
    }

    pub fn contrast(self, o: Color) -> f32 {
        let (a, b) = (self.luminance(), o.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Black or white, whichever reads better on top of this color.
    pub fn readable_text(self) -> Color {
        if self.contrast(Color::WHITE) >= 3.0 { Color::WHITE } else { Color::rgb(0x10131A) }
    }

    /// [`Color::readable_text`] with the darkest tone of this same color instead of black.
    pub fn tinted_text(self) -> Color {
        let text = self.readable_text();
        if text == Color::WHITE {
            return text;
        }
        let (h, s, _) = self.to_hsl();
        Color::from_hsl(h, s * 0.9, 0.12)
    }

    pub fn to_hsl(self) -> (f32, f32, f32) {
        let (max, min) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        let l = (max + min) / 2.0;
        let d = max - min;
        if d < 1e-5 {
            return (0.0, 0.0, l);
        }
        let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
        let h = if max == self.r {
            (self.g - self.b) / d + if self.g < self.b { 6.0 } else { 0.0 }
        } else if max == self.g {
            (self.b - self.r) / d + 2.0
        } else {
            (self.r - self.g) / d + 4.0
        };
        (h * 60.0, s, l)
    }

    pub fn from_hsl(h: f32, s: f32, l: f32) -> Color {
        let h = h.rem_euclid(360.0) / 60.0;
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        Color { r: r + m, g: g + m, b: b + m, a: 1.0 }
    }

    /// Same color with the hue rotated and the lightness shifted: used to derive gradients from the accent.
    pub fn shift(self, hue: f32, light: f32) -> Color {
        let (h, s, l) = self.to_hsl();
        Color::from_hsl(h + hue, s, (l + light).clamp(0.0, 1.0)).with_alpha(self.a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        assert_eq!(Color::parse_hex("#4F6BF6").unwrap().to_hex(), "#4F6BF6");
        assert!(Color::parse_hex("#4F6BF").is_none());
        assert!(Color::parse_hex("zzzzzz").is_none());
    }

    #[test]
    fn hsl_round_trip() {
        for hex in [0x4F6BF6, 0xF43F5E, 0x10B981, 0x808080, 0xFFFFFF, 0x000000] {
            let c = Color::rgb(hex);
            let (h, s, l) = c.to_hsl();
            assert_eq!(Color::from_hsl(h, s, l).to_hex(), c.to_hex());
        }
    }

    #[test]
    fn the_text_over_a_color_can_be_read() {
        for hex in [0xEF4444, 0xF59E0B, 0xFDE047, 0x10B981, 0x3B82F6, 0x8B5CF6, 0x111318, 0xFFFFFF, 0x808080] {
            let c = Color::rgb(hex);
            assert!(c.contrast(c.readable_text()) >= 3.0, "{hex:06X}");
            assert!(c.contrast(c.tinted_text()) >= 3.0, "{hex:06X}");
        }
        let (amber, ink) = (Color::rgb(0xF59E0B), Color::rgb(0xF59E0B).tinted_text());
        assert!((amber.to_hsl().0 - ink.to_hsl().0).abs() < 2.0, "the same hue");
    }

    #[test]
    fn mixing_with_transparent_keeps_the_hue() {
        let c = Color::TRANSPARENT.mix(Color::rgb(0xFF0000), 0.5);
        assert_eq!((c.r, c.g, c.b, c.a), (1.0, 0.0, 0.0, 0.5));
    }

    #[test]
    fn rect_operations() {
        let r = Rect::from_points(pt(10.0, 20.0), pt(4.0, 2.0));
        assert_eq!(r, rect(4.0, 2.0, 6.0, 18.0));
        assert!(rect(0.0, 0.0, 5.0, 5.0).intersect(rect(10.0, 10.0, 5.0, 5.0)).is_empty());
        assert_eq!(rect(95.0, -5.0, 10.0, 10.0).clamp_into(rect(0.0, 0.0, 100.0, 100.0)), rect(90.0, 0.0, 10.0, 10.0));
    }
}
