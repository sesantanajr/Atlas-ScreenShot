//! The finished picture: capture, annotations, frame and watermark. The editor preview and the exported file are drawn by
//! the same function, so what is seen is what is saved.

use std::rc::Rc;

use atlas_core::names::{self, Who};
use atlas_core::settings::{Backdrop, Settings};
use atlas_core::time;
use atlas_ui::*;
use windows::core::Result;

use crate::markup::{Item, Look, Markup};
use crate::model::Act;

/// Shape of a capture.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Cut {
    #[default]
    Rect,
    Ellipse,
    /// Outline drawn by hand, in pixels of the picture.
    Free(Rc<Vec<Point>>),
}

impl Cut {
    fn hole(&self, r: Rect, radius: f32, at: Point, k: f32) -> Hole {
        match self {
            Cut::Rect => Hole::Rect(r, radius),
            Cut::Ellipse => Hole::Ellipse(r),
            Cut::Free(v) => Hole::Polygon(v.iter().map(|p| pt(at.x + p.x * k, at.y + p.y * k)).collect()),
        }
    }

    /// Whether what is at `p` can be seen in a capture with this shape that fills `r`.
    pub fn shows(&self, r: Rect, p: Point) -> bool {
        match self {
            Cut::Rect => r.contains(p),
            Cut::Ellipse => {
                let c = r.center();
                ((p.x - c.x) / (r.w / 2.0)).hypot((p.y - c.y) / (r.h / 2.0)) <= 1.0
            }
            Cut::Free(v) => {
                // The rule of the painter: how many times the outline goes round the point. Twice is also inside.
                let turn = |a: &Point, b: &Point| {
                    let crossed = (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x);
                    if !crossed {
                        0
                    } else if b.y > a.y {
                        1
                    } else {
                        -1
                    }
                };
                v.iter().zip(v.iter().skip(1).chain(v.first())).map(|(a, b)| turn(a, b)).sum::<i32>() != 0
            }
        }
    }
}

/// A capture that can still be edited.
#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    pub image: Image,
    pub cut: Cut,
    pub items: Vec<Item>,
    /// Pixels of the picture per DIP: the scale of the monitor it came from.
    pub unit: f32,
}

impl Document {
    pub fn plain(image: Image) -> Document {
        Document { image, cut: Cut::Rect, items: Vec::new(), unit: 1.0 }
    }

    /// Only the pixels matter: nothing drawn, nothing cut.
    pub fn is_plain(&self) -> bool {
        self.items.is_empty() && self.cut == Cut::Rect
    }
}

/// Background placed around a capture to present it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameStyle {
    pub backdrop: Backdrop,
    /// Sizes in DIP.
    pub margin: f32,
    pub radius: f32,
    pub bar: bool,
    pub shadow: bool,
}

pub const BAR: f32 = 34.0;

impl FrameStyle {
    pub fn new(backdrop: Backdrop) -> FrameStyle {
        FrameStyle { backdrop, margin: 44.0, radius: 14.0, bar: false, shadow: true }
    }

    pub fn fill(backdrop: Backdrop) -> Option<Fill> {
        let c = |a: u32, b: u32, c: u32| {
            Some(Fill::Linear(
                pt(0.0, 0.0),
                pt(1.0, 1.0),
                vec![(0.0, Color::rgb(a)), (0.55, Color::rgb(b)), (1.0, Color::rgb(c))],
            ))
        };
        match backdrop {
            Backdrop::None => None,
            Backdrop::Obsidian => c(0x0F121C, 0x1C2134, 0x0A0C12),
            Backdrop::Aurora => c(0x4F46E5, 0x7C3AED, 0x06B6D4),
            Backdrop::Oceanic => c(0x0F172A, 0x1D4ED8, 0x0EA5E9),
            Backdrop::Emerald => c(0x064E3B, 0x059669, 0x14B8A6),
            Backdrop::Sunset => c(0x7C2D12, 0xEA580C, 0xF43F5E),
            Backdrop::Slate => c(0xE2E8F0, 0xCBD5E1, 0xF1F5F9),
        }
    }
}

/// Where things go in the finished picture, for a capture of a given size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    pub size: Size,
    pub content: Rect,
    /// Capture plus the window bar.
    panel: Rect,
}

pub fn sheet(content: Size, frame: Option<&FrameStyle>, unit: f32) -> Sheet {
    let (m, bar) = match frame {
        Some(f) => ((f.margin * unit).round(), if f.bar { (BAR * unit).round() } else { 0.0 }),
        None => (0.0, 0.0),
    };
    let panel = rect(m, m, content.w, content.h + bar);
    Sheet {
        size: size(content.w + 2.0 * m, content.h + bar + 2.0 * m),
        content: rect(m, m + bar, content.w, content.h),
        panel,
    }
}

/// What goes around the capture when there is no frame.
#[derive(Clone, Debug)]
pub enum Outside {
    Transparent,
    Fill(Color),
    /// Nothing: the caller paints it.
    Keep,
}

/// Everything needed to draw a picture.
pub struct Scene<'a> {
    pub image: &'a Image,
    pub cut: &'a Cut,
    pub markup: &'a Markup,
    pub frame: Option<FrameStyle>,
    pub watermark: Option<&'a str>,
    pub unit: f32,
}

impl Scene<'_> {
    pub fn sheet(&self) -> Sheet {
        sheet(self.image.size(), self.frame.as_ref(), self.unit)
    }

    /// Draws the picture with its corner at `at` and `k` target units per pixel.
    pub fn paint(&self, p: &mut Painter<'_>, at: Point, k: f32, outside: Outside) {
        let u = self.unit;
        let s = self.sheet();
        let content = rect(0.0, 0.0, s.content.w, s.content.h);
        if let Some(f) = &self.frame {
            // Seen through what is transparent in the capture.
            let all = rect(0.0, 0.0, s.size.w, s.size.h);
            p.scaled(k, at.x, at.y, |p| paint_fill(p, f.backdrop, all));
        }
        // The capture goes first, without any clip, because blur and pixelate read what is already drawn. The rest is
        // painted around it.
        let whole = 1.0 - (k * p.scale).fract().abs() < 0.001 || (k * p.scale).fract().abs() < 0.001;
        p.scaled(k, at.x + s.content.x * k, at.y + s.content.y * k, |p| {
            p.image(self.image, content, None, !whole);
            self.markup.paint(p, content, self.image);
        });
        p.scaled(k, at.x, at.y, |p| {
            let all = rect(0.0, 0.0, s.size.w, s.size.h);
            // Annotations may stick out of the capture.
            let reach = all.inflate(40_000.0);
            let radius = self.frame.map_or(0.0, |f| f.radius * u).min(s.panel.w.min(s.panel.h) / 2.0);
            let hole =
                self.cut.hole(if self.frame.is_some() { s.panel } else { s.content }, radius, s.content.origin(), 1.0);
            match (self.frame, &outside) {
                (Some(f), _) => {
                    p.clip_outside(reach, std::slice::from_ref(&hole), |p| self.paint_backdrop(p, &f, &s, all, radius));
                    if f.bar && *self.cut == Cut::Rect {
                        self.paint_bar(p, &s, radius);
                    }
                    match self.cut {
                        Cut::Rect => {
                            p.stroke_round(s.panel.inflate(0.5 * u), radius, 1.2 * u, Color::rgba(0xFFFFFF, 0.24))
                        }
                        Cut::Ellipse => p.stroke_ellipse(s.content, 1.2 * u, Color::rgba(0xFFFFFF, 0.24)),
                        Cut::Free(_) => {}
                    }
                }
                (None, Outside::Transparent) => p.erase_outside(reach, &[hole]),
                (None, Outside::Fill(c)) => p.clip_outside(reach, &[hole], |p| p.fill_rect(reach, *c)),
                (None, Outside::Keep) => {}
            }
        });
        // Last of all: the outline of the capture may not pass where it goes.
        if let Some(w) = self.watermark {
            // A capture that is too small for it may have a frame around.
            let on_the_frame = self.frame.is_some() && !has_room(size(s.content.w / u, s.content.h / u));
            let r = if on_the_frame { rect(0.0, 0.0, s.size.w, s.size.h) } else { s.content };
            p.scaled(k, at.x + r.x * k, at.y + r.y * k, |p| {
                self.paint_watermark(p, rect(0.0, 0.0, r.w, r.h), w);
            });
        }
    }

    fn paint_backdrop(&self, p: &mut Painter<'_>, f: &FrameStyle, s: &Sheet, all: Rect, radius: f32) {
        let u = self.unit;
        paint_fill(p, f.backdrop, all);
        if f.shadow && !matches!(self.cut, Cut::Free(_)) {
            let r = if *self.cut == Cut::Ellipse { s.content.w.min(s.content.h) / 2.0 } else { radius };
            let blur = (f.margin * 0.9).clamp(10.0, 48.0) * u;
            let around = if *self.cut == Cut::Ellipse { s.content } else { s.panel };
            p.shadow(around, r, Shadow { blur, dy: blur * 0.32, color: Color::rgba(0x05060A, 0.5) });
        }
    }

    fn paint_bar(&self, p: &mut Painter<'_>, s: &Sheet, radius: f32) {
        let u = self.unit;
        let bar = rect(s.panel.x, s.panel.y, s.panel.w, s.content.y - s.panel.y);
        p.clip_round(s.panel, radius, |p| {
            p.fill_rect(bar, Color::rgb(0x161922));
            p.fill_rect(rect(bar.x, bar.bottom() - u, bar.w, u), Color::rgba(0xFFFFFF, 0.08));
        });
        for (i, c) in [0xFF5F56, 0xFFBD2E, 0x27C93F].into_iter().enumerate() {
            let m = pt(bar.x + (18.0 + 18.0 * i as f32) * u, bar.center().y);
            p.fill_ellipse(rect(m.x - 5.5 * u, m.y - 5.5 * u, 11.0 * u, 11.0 * u), Color::rgb(c));
        }
    }

    fn paint_watermark(&self, p: &mut Painter<'_>, r: Rect, s: &str) {
        let room = size(r.w / self.unit, r.h / self.unit);
        if !has_room(room) {
            return;
        }
        let narrow = room.w < WORD;
        // In a thin picture the letters are smaller, and in a narrow one they take as many lines as they need.
        let u = self.unit * (room.h / 28.0).min(room.w / 70.0).clamp(0.4, 1.0);
        let (side, pad, lines) =
            if narrow { (2.0 * u, 4.0 * u, ((r.h / u - 24.0) / 16.0) as u32) } else { (12.0 * u, 10.0 * u, 1) };
        let style = TextStyle { max_lines: lines, ..TextStyle::new(12.0 * u, 600) };
        let b = p.block(s, &style, (r.w - 2.0 * (side + pad)).max(u));
        let (w, h) = (b.size.w + 2.0 * pad, b.size.h + 10.0 * u);
        let middle = (r.h - h) / 2.0;
        let q = match self.cut {
            Cut::Rect => rect(r.right() - w - side, r.bottom() - h - middle.min(12.0 * u), w, h),
            // Round and free captures have no corners: use the middle.
            _ => rect(r.center().x - w / 2.0, r.bottom() - h - middle.min(r.h * 0.12), w, h),
        };
        p.fill_round(q, 7.0 * u, Color::rgba(0x0A1122, 0.62));
        p.stroke_round(q, 7.0 * u, u, Color::rgba(0xFFFFFF, 0.2));
        p.text_block(&b, pt(q.x + pad, q.y + 5.0 * u), Color::rgba(0xF1F5F9, 0.95));
    }
}

/// Points that a word of the watermark takes, from side to side.
const WORD: f32 = 90.0;

/// Whether a picture with these points has where to put the watermark: a word at least, or some lines of letters.
fn has_room(points: Size) -> bool {
    points.w >= WORD || points.h >= 50.0
}

fn paint_fill(p: &mut Painter<'_>, b: Backdrop, all: Rect) {
    if let Some(fill) = FrameStyle::fill(b) {
        p.fill_rect(all, fill);
        let light = if b == Backdrop::Slate { 0.5 } else { 0.12 };
        let glow = vec![(0.0, Color::rgba(0xFFFFFF, light)), (1.0, Color::rgba(0xFFFFFF, 0.0))];
        p.fill_rect(all, Fill::Radial(pt(0.25, 0.16), 0.65, glow));
    }
}

/// Options that come from the preferences when a capture is finished without passing through the editor.
pub struct Finish {
    pub frame: Option<FrameStyle>,
    pub watermark: Option<String>,
}

impl Finish {
    pub fn from(s: &Settings, framed: bool) -> Finish {
        let backdrop =
            if s.default_studio_backdrop == Backdrop::None { Backdrop::Aurora } else { s.default_studio_backdrop };
        Finish { frame: framed.then(|| FrameStyle::new(backdrop)), watermark: watermark(s) }
    }

    pub fn nothing() -> Finish {
        Finish { frame: None, watermark: None }
    }

    /// For a capture that ends like this.
    pub fn of(act: Act, s: &Settings, framed: bool) -> Finish {
        match act {
            // Nobody sees the picture.
            Act::Text => Finish::nothing(),
            // The frame is chosen in the editor, but from now on it is among the recent captures, ready to leave.
            Act::Edit => Finish { frame: None, watermark: watermark(s) },
            Act::Copy | Act::Save | Act::SaveAndCopy | Act::Pin => Finish::from(s, framed),
        }
    }
}

/// Text of the watermark, when it is on.
pub fn watermark(s: &Settings) -> Option<String> {
    s.enable_watermark
        .then(|| names::watermark(&s.watermark_template, &Who::current(&s.company_name), time::local_now()))
}

/// Pixels of a finished picture.
pub fn flatten(doc: &Document, s: &Settings, f: &Finish) -> Result<Pixels> {
    let once = || flatten_with(&window::gfx()?, doc, s, f);
    // The video card may have been lost since the last drawing: the second time uses another one.
    once().or_else(|_| once())
}

pub fn flatten_with(g: &Rc<Gfx>, doc: &Document, s: &Settings, f: &Finish) -> Result<Pixels> {
    if doc.is_plain() && f.frame.is_none() && f.watermark.is_none() {
        return Ok(doc.image.px().clone());
    }
    let mut markup = Markup::new(Look::of(s, doc.unit));
    markup.load(doc.items.clone());
    let scene = Scene {
        image: &doc.image,
        cut: &doc.cut,
        markup: &markup,
        frame: f.frame,
        watermark: f.watermark.as_deref(),
        unit: doc.unit,
    };
    let size = scene.sheet().size;
    let mut px = Canvas::new(g)?.render(size.w as u32, size.h as u32, 1.0, Color::TRANSPARENT, |p| {
        scene.paint(p, pt(0.0, 0.0), 1.0, Outside::Transparent)
    })?;
    if f.frame.is_some_and(|f| f.backdrop != Backdrop::None) {
        // Drawing over an opaque background can leave 254 here and there, which would cost an alpha channel in the file.
        for p in px.data.as_chunks_mut::<4>().0 {
            p[3] = 255;
        }
    }
    Ok(px)
}

/// Smaller copy that fits in a box, for previews.
pub fn thumbnail(g: &Rc<Gfx>, px: &Image, max: Size) -> Result<Image> {
    let s = px.size();
    let k = (max.w / s.w).min(max.h / s.h).min(1.0);
    let (w, h) = ((s.w * k).round().max(1.0), (s.h * k).round().max(1.0));
    let mut c = Canvas::new(g)?;
    Ok(Image::new(
        c.render(w as u32, h as u32, 1.0, Color::TRANSPARENT, |p| p.image(px, rect(0.0, 0.0, w, h), None, true))?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markup::{self, Shape};

    fn solid(w: u32, h: u32, c: [u8; 4]) -> Image {
        let mut px = Pixels::new(w, h);
        px.data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.copy_from_slice(&c));
        Image::new(px)
    }

    fn gfx() -> Rc<Gfx> {
        atlas_ui::gfx::init_com();
        Gfx::new(Driver::Software).unwrap()
    }

    fn doc(cut: Cut) -> Document {
        Document { image: solid(200, 120, [30, 60, 200, 255]), cut, items: Vec::new(), unit: 1.0 }
    }

    #[test]
    fn a_plain_capture_is_untouched() {
        let d = doc(Cut::Rect);
        let out = flatten_with(&gfx(), &d, &Settings::default(), &Finish::nothing()).unwrap();
        assert_eq!(&out, d.image.px());
    }

    #[test]
    fn round_and_free_captures_have_transparent_smooth_edges() {
        let g = gfx();
        let s = Settings::default();
        let out = flatten_with(&g, &doc(Cut::Ellipse), &s, &Finish::nothing()).unwrap();
        assert_eq!(out.get(0, 0).unwrap()[3], 0);
        assert_eq!(out.get(100, 60).unwrap(), [200, 60, 30, 255]);
        assert!(out.data.as_chunks::<4>().0.iter().any(|p| p[3] > 40 && p[3] < 215), "the border is antialiased");
        // Smooth edges keep the color of the capture instead of a dark halo.
        let edge = (0..200).find_map(|x| out.get(x, 8).filter(|p| p[3] > 100 && p[3] < 200)).unwrap();
        assert!(edge[0].abs_diff(200) < 6 && edge[2].abs_diff(30) < 6, "{edge:?}");

        let tri = Cut::Free(Rc::new(vec![pt(0.0, 0.0), pt(199.0, 0.0), pt(0.0, 119.0)]));
        let out = flatten_with(&g, &doc(tri), &s, &Finish::nothing()).unwrap();
        assert_eq!(out.get(20, 20).unwrap()[3], 255);
        assert_eq!(out.get(190, 110).unwrap()[3], 0);
    }

    #[test]
    fn the_frame_surrounds_the_capture() {
        let mut f = FrameStyle::new(Backdrop::Emerald);
        f.bar = true;
        let fin = Finish { frame: Some(f), watermark: None };
        let out = flatten_with(&gfx(), &doc(Cut::Rect), &Settings::default(), &fin).unwrap();
        assert_eq!((out.w, out.h), (288, 242));
        assert!(out.is_opaque());
        assert_eq!(out.get(144, 140).unwrap(), [200, 60, 30, 255], "the capture keeps its pixels");
        assert_ne!(out.get(46, 46).unwrap(), [0x16, 0x19, 0x22, 255], "rounded corner of the bar");
        assert_eq!(out.get(144, 60).unwrap(), [0x16, 0x19, 0x22, 255]);
    }

    /// The outline may not pass where the text goes.
    #[test]
    fn the_watermark_is_whole_in_a_capture_of_any_shape() {
        let g = gfx();
        // Nothing else is this light, neither in the capture nor in the background.
        let letters = |cut: &Cut, frame: Option<FrameStyle>| {
            let f = Finish { frame, watermark: Some("Contoso · PC-01 · 2026".into()) };
            let out = flatten_with(&g, &doc(cut.clone()), &Settings::default(), &f).unwrap();
            out.data.as_chunks::<4>().0.iter().filter(|p| p[..3].iter().all(|c| *c > 180)).count()
        };
        let whole = letters(&Cut::Rect, None);
        assert!(whole > 60, "{whole}");
        let arch = [(0, 0), (199, 0), (199, 119), (180, 119), (180, 20), (20, 20), (20, 119), (0, 119)];
        let arch = Cut::Free(Rc::new(arch.map(|(x, y)| pt(x as f32, y as f32)).to_vec()));
        for (name, cut) in [("ellipse", Cut::Ellipse), ("arch", arch)] {
            for frame in [None, Some(FrameStyle::new(Backdrop::Obsidian))] {
                let n = letters(&cut, frame);
                assert!(n.abs_diff(whole) < whole / 5, "{name}, framed {}: {n} of {whole}", frame.is_some());
            }
        }
    }

    /// A line of a table is as thin as this, and the company wants its watermark there too.
    #[test]
    fn a_thin_capture_also_has_the_watermark() {
        let g = gfx();
        let blue = [30, 60, 200, 255];
        for (w, h, cut) in [
            (300, 40, Cut::Rect),
            (300, 24, Cut::Rect),
            (300, 14, Cut::Rect),
            (300, 40, Cut::Ellipse),
            (70, 200, Cut::Rect),
            (40, 200, Cut::Rect),
            (40, 200, Cut::Ellipse),
            (20, 200, Cut::Rect),
            (12, 300, Cut::Rect),
        ] {
            for unit in [1.0, 1.5] {
                let px = |v: u32| (v as f32 * unit) as u32;
                let image = solid(px(w), px(h), blue);
                let d = Document { image, cut: cut.clone(), items: Vec::new(), unit };
                let with = |year: u32| {
                    let f = Finish { frame: None, watermark: Some(format!("Contoso · PC-01 · {year}")) };
                    flatten_with(&g, &d, &Settings::default(), &f).unwrap()
                };
                let out = with(2026);
                let light = |x: u32, y: u32| out.get(x, y).unwrap()[..3].iter().all(|c| *c > 150);
                let all = (0..out.h).flat_map(|y| (0..out.w).map(move |x| (x, y)));
                let letters: Vec<_> = all.filter(|(x, y)| light(*x, *y)).collect();
                let case = format!("{w} × {h}, {cut:?}, {unit}: {} points", letters.len());
                assert!(letters.len() > 40, "{case}");
                // The letters are whole: none goes on beyond the picture.
                let edge = |(x, y): &(u32, u32)| *x == 0 || *y == 0 || *x + 1 == out.w || *y + 1 == out.h;
                assert!(!letters.iter().any(edge), "{case}");
                assert!(out != with(2027), "{case}: the end of the text is not there");
                if let Some(d) = std::env::var_os("ATLAS_SHOTS") {
                    let name =
                        format!("marca-{w}x{h}-{}-{unit}.png", if cut == Cut::Rect { "reto" } else { "redondo" });
                    std::fs::write(std::path::PathBuf::from(d).join(name), atlas_ui::gfx::encode_png(&out).unwrap())
                        .unwrap();
                }
            }
        }
    }

    /// Alone it has no room for the text. With a frame around, the picture that leaves has.
    #[test]
    fn a_small_capture_has_the_watermark_on_its_frame() {
        let g = gfx();
        let d = Document { image: solid(60, 30, [30, 60, 200, 255]), ..doc(Cut::Rect) };
        let with = |s: &str| {
            let f = Finish { frame: Some(FrameStyle::new(Backdrop::Obsidian)), watermark: Some(s.into()) };
            flatten_with(&g, &d, &Settings::default(), &f).unwrap()
        };
        let out = with("PC-01");
        assert!(out.w >= 90 && out.h >= 50, "{} × {}", out.w, out.h);
        assert!(out != with("PC-02"));
        let light = |p: &&[u8; 4]| p[..3].iter().all(|c| *c > 150);
        let letters = out.data.as_chunks::<4>().0.iter().filter(light).count();
        assert!(letters > 40, "{letters}");
        let m = ((out.w - 60) / 2, (out.h - 30) / 2);
        assert_eq!(out.get(m.0 + 30, m.1 + 10).unwrap(), [200, 60, 30, 255], "the capture is still seen");
        if let Some(d) = std::env::var_os("ATLAS_SHOTS") {
            let name = std::path::PathBuf::from(d).join("marca-na-moldura.png");
            std::fs::write(name, atlas_ui::gfx::encode_png(&out).unwrap()).unwrap();
        }
    }

    /// Part of a round capture has real transparent corners, and so has a picture opened from a file.
    #[test]
    fn the_background_is_seen_through_what_is_transparent() {
        let mut image = solid(200, 120, [0, 0, 0, 0]).px().clone();
        for p in image.data.as_chunks_mut::<4>().0.iter_mut().take(200 * 60) {
            p.copy_from_slice(&[30, 60, 200, 255]);
        }
        let d = Document { image: Image::new(image), ..doc(Cut::Rect) };
        let fin = Finish { frame: Some(FrameStyle::new(Backdrop::Slate)), watermark: None };
        let out = flatten_with(&gfx(), &d, &Settings::default(), &fin).unwrap();
        assert!(out.is_opaque());
        assert_eq!(out.get(144, 60).unwrap(), [200, 60, 30, 255], "the capture keeps its pixels");
        let through = out.get(144, 130).unwrap();
        assert!(through[..3].iter().all(|v| *v > 0xB0), "{through:?} is not of the background");
    }

    #[test]
    fn redaction_and_blur_hide_the_original() {
        // Black and white stripes, the worst case for a weak blur.
        let mut px = Pixels::new(200, 120);
        for (i, p) in px.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let v = if (i % 200) / 3 % 2 == 0 { 255 } else { 0 };
            p.copy_from_slice(&[v, v, v, 255]);
        }
        let img = Image::new(px);
        let s = Settings::default();
        let contrast = |shape: Shape| {
            let item = Item { id: 1, shape, color: Color::rgb(0x111111), width: 14.0, filled: false };
            let d = Document { image: img.clone(), cut: Cut::Rect, items: vec![item], unit: 1.0 };
            let out = flatten_with(&gfx(), &d, &s, &Finish::nothing()).unwrap();
            let row: Vec<u8> = (70..130).map(|x| out.get(x, 60).unwrap()[0]).collect();
            row.iter().max().unwrap() - row.iter().min().unwrap()
        };
        let r = rect(40.0, 20.0, 120.0, 80.0);
        assert_eq!(contrast(Shape::Redact(r)), 0);
        assert!(contrast(Shape::Blur(r)) < 12);
        assert!(contrast(Shape::Pixelate(r)) < 60);
    }

    #[test]
    fn each_effect_is_drawn_with_its_own_strength() {
        let mut px = Pixels::new(240, 60);
        for (i, p) in px.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let v = (i % 240) as u8;
            p.copy_from_slice(&[v, v, v, 255]);
        }
        let img = Image::new(px);
        // Columns of the mosaic that are different from the previous one.
        let blocks = |width: f32| {
            let shape = Shape::Pixelate(rect(0.0, 0.0, 240.0, 60.0));
            let item = Item { id: 1, shape, color: Color::BLACK, width, filled: false };
            let d = Document { image: img.clone(), cut: Cut::Rect, items: vec![item], unit: 1.0 };
            let out = flatten_with(&gfx(), &d, &Settings::default(), &Finish::nothing()).unwrap();
            1 + (1..240).filter(|x| out.get(*x, 30) != out.get(x - 1, 30)).count()
        };
        assert_eq!((blocks(8.0), blocks(24.0)), (30, 10));
    }

    /// A number in the middle of a flat picture.
    fn number(n: u32, c: Color, back: Color, unit: f32) -> Pixels {
        let byte = |v: f32| (v * 255.0).round() as u8;
        let shape = Shape::Step(pt(80.0, 80.0), n);
        let item = Item { id: 1, shape, color: c, width: 3.0, filled: false };
        let image = solid(160, 160, [byte(back.b), byte(back.g), byte(back.r), 255]);
        let d = Document { image, cut: Cut::Rect, items: vec![item], unit };
        flatten_with(&gfx(), &d, &Settings::default(), &Finish::nothing()).unwrap()
    }

    #[test]
    fn numbers_are_in_the_middle_of_their_disc() {
        for unit in [1.0, 1.25, 1.5, 2.0] {
            for n in [1, 4, 7, 10, 24, 118] {
                let px = number(n, Color::rgb(0x8B5CF6), Color::rgb(0x14141E), unit);
                let white = |x: &u32, y: &u32| px.get(*x, *y).unwrap()[..3].iter().all(|v| *v > 190);
                let (mut l, mut t, mut r, mut b) = (u32::MAX, u32::MAX, 0, 0);
                for (x, y) in (0..160).flat_map(|x| (0..160).map(move |y| (x, y))).filter(|(x, y)| white(x, y)) {
                    (l, t, r, b) = (l.min(x), t.min(y), r.max(x + 1), b.max(y + 1));
                }
                let (dx, dy) = ((l + r) as f32 / 2.0 - 80.0, (t + b) as f32 / 2.0 - 80.0);
                assert!(dx.abs() <= 1.0 && dy.abs() <= 1.0, "{n} at {unit}: {dx} {dy} from the middle");
            }
        }
    }

    #[test]
    fn a_number_is_a_flat_disc_inside_a_veil_of_its_color() {
        let (red, back) = (Color::rgb(0xEF4444), Color::rgb(0x14141E));
        let px = number(1, red, back, 1.0);
        let r = markup::step_radius(3.0);
        let seen = |d: f32| {
            let p = px.get((80.0 + d) as u32, 80).unwrap();
            Color { r: p[0] as f32 / 255.0, g: p[1] as f32 / 255.0, b: p[2] as f32 / 255.0, a: 1.0 }
        };
        let close = |a: Color, b: Color| (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs() < 0.05;
        assert!(close(seen(r * 0.88), red), "{:?}", seen(r * 0.88));
        assert!(close(seen(r * 1.15), red.with_alpha(0.24).over(back)), "{:?}", seen(r * 1.15));
        assert!(close(seen(r * 1.45), back), "{:?}", seen(r * 1.45));
    }

    #[test]
    fn a_number_is_seen_over_its_own_color() {
        for c in [Color::WHITE, Color::rgb(0x111318)] {
            let px = number(8, c, c, 1.0);
            let r = markup::step_radius(3.0);
            let other = |a: f32| {
                let (s, k) = a.to_radians().sin_cos();
                (-2..=2).any(|i| {
                    let d = r + i as f32 * 0.5;
                    let p = px.get((80.0 + d * k) as u32, (80.0 + d * s) as u32).unwrap();
                    p[0].abs_diff((c.r * 255.0) as u8) > 12
                })
            };
            let around = (0..36).filter(|i| other(*i as f32 * 10.0)).count();
            assert!(around >= 34, "{}: only {around} of 36 points of the edge can be seen", c.to_hex());
        }
    }

    #[test]
    fn watermark_only_when_enabled() {
        let mut s = Settings::default();
        assert!(watermark(&s).is_none());
        s.enable_watermark = true;
        s.company_name = "Contoso".into();
        s.watermark_template = "{company}".into();
        assert_eq!(watermark(&s).as_deref(), Some("Contoso"));
    }

    #[test]
    fn thumbnails_never_grow() {
        let g = gfx();
        let i = solid(400, 100, [0, 0, 0, 255]);
        assert_eq!(thumbnail(&g, &i, size(200.0, 200.0)).unwrap().size(), size(200.0, 50.0));
        assert_eq!(thumbnail(&g, &i, size(900.0, 900.0)).unwrap().size(), size(400.0, 100.0));
    }
}
