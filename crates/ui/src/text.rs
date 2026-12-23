//! Text shaping and measuring with DirectWrite, plus a small layout cache.

use std::collections::HashMap;
use std::rc::Rc;

use windows::Win32::Graphics::DirectWrite::*;
use windows::core::{BOOL, HSTRING, Interface, Result, w};

use crate::geom::{Point, Rect, Size, pt, rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    /// Segoe UI Variable Text (Windows 11) or Segoe UI (Windows 10).
    Ui,
    /// Segoe UI Variable Display for large titles.
    Display,
    /// Cascadia Mono or Consolas.
    Mono,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub weight: u16,
    pub face: Face,
    pub align: Align,
    /// Line height as a multiple of the font size. 0 keeps the font's natural spacing.
    pub leading: f32,
    /// Extra space between characters, in DIP.
    pub tracking: f32,
    /// 0 = as many lines as needed. 1 = one line with an ellipsis when it does not fit.
    pub max_lines: u32,
}

impl TextStyle {
    pub const fn new(size: f32, weight: u16) -> TextStyle {
        TextStyle { size, weight, face: Face::Ui, align: Align::Start, leading: 0.0, tracking: 0.0, max_lines: 0 }
    }
}

#[derive(PartialEq, Eq, Hash, Clone)]
struct Key {
    text: String,
    size: u32,
    weight: u16,
    face: Face,
    align: Align,
    leading: u32,
    tracking: u32,
    max_lines: u32,
    max_w: u32,
}

/// Shaped text ready to draw.
pub struct TextBlock {
    pub(crate) layout: IDWriteTextLayout,
    pub size: Size,
    pub lines: u32,
}

impl TextBlock {
    /// Caret rectangle (zero width) before the UTF-16 position `pos`.
    pub fn caret(&self, pos: u32) -> Rect {
        let (mut x, mut y) = (0.0, 0.0);
        let mut m = DWRITE_HIT_TEST_METRICS::default();
        unsafe {
            let _ = self.layout.HitTestTextPosition(pos, false, &mut x, &mut y, &mut m);
        }
        rect(x, y, 0.0, m.height)
    }

    /// UTF-16 position closest to a point.
    pub fn hit(&self, p: Point) -> u32 {
        let (mut trailing, mut inside) = (BOOL(0), BOOL(0));
        let mut m = DWRITE_HIT_TEST_METRICS::default();
        unsafe {
            let _ = self.layout.HitTestPoint(p.x, p.y, &mut trailing, &mut inside, &mut m);
        }
        m.textPosition + if trailing.as_bool() { m.length } else { 0 }
    }

    /// Rectangles that cover the UTF-16 range (one per line).
    pub fn range(&self, start: u32, end: u32) -> Vec<Rect> {
        if end <= start {
            return Vec::new();
        }
        let mut buf = vec![DWRITE_HIT_TEST_METRICS::default(); 16];
        let mut n = 0;
        unsafe {
            let r = self.layout.HitTestTextRange(start, end - start, 0.0, 0.0, Some(&mut buf), &mut n);
            if r.is_err() && n as usize > buf.len() {
                buf.resize(n as usize, Default::default());
                let _ = self.layout.HitTestTextRange(start, end - start, 0.0, 0.0, Some(&mut buf), &mut n);
            }
        }
        buf.truncate(n as usize);
        buf.iter().map(|m| rect(m.left, m.top, m.width, m.height)).collect()
    }

    /// Whether part of the text is missing (ends in an ellipsis) for lack of space.
    pub fn is_cut(&self) -> bool {
        let mut lines = vec![DWRITE_LINE_METRICS::default(); self.lines.max(1) as usize + 8];
        let mut n = 0;
        let read = unsafe { self.layout.GetLineMetrics(Some(&mut lines), &mut n) };
        read.is_ok() && (n > self.lines || lines[..n as usize].iter().any(|l| l.isTrimmed.as_bool()))
    }

    /// What the letters really cover, without the space that a line keeps for accents and descenders.
    pub fn ink(&self) -> Rect {
        unsafe {
            let Ok(o) = self.layout.GetOverhangMetrics() else { return rect(0.0, 0.0, self.size.w, self.size.h) };
            let (w, h) = (self.layout.GetMaxWidth(), self.layout.GetMaxHeight());
            rect(-o.left, -o.top, w + o.right + o.left, h + o.bottom + o.top)
        }
    }

    pub fn origin_for(&self, r: Rect) -> Point {
        pt(r.x, r.y + (r.h - self.size.h) / 2.0)
    }
}

pub struct TextEngine {
    dwrite: IDWriteFactory,
    families: HashMap<Face, HSTRING>,
    cache: HashMap<Key, (Rc<TextBlock>, u32)>,
    generation: u32,
}

impl TextEngine {
    pub fn new(dwrite: &IDWriteFactory) -> Result<TextEngine> {
        let mut fonts = None;
        unsafe { dwrite.GetSystemFontCollection(&mut fonts, false)? };
        let fonts = fonts.unwrap();
        let pick = |names: &[&str]| -> HSTRING {
            for n in names {
                let (mut index, mut exists) = (0, BOOL(0));
                let name = HSTRING::from(*n);
                if unsafe { fonts.FindFamilyName(&name, &mut index, &mut exists) }.is_ok() && exists.as_bool() {
                    return name;
                }
            }
            HSTRING::from("Segoe UI")
        };
        let families = HashMap::from([
            (Face::Ui, pick(&["Segoe UI Variable Text", "Segoe UI"])),
            (Face::Display, pick(&["Segoe UI Variable Display", "Segoe UI"])),
            (Face::Mono, pick(&["Cascadia Mono", "Cascadia Code", "Consolas"])),
        ]);
        Ok(TextEngine { dwrite: dwrite.clone(), families, cache: HashMap::new(), generation: 0 })
    }

    /// Call once per frame: drops layouts that were not used for a while.
    pub fn next_frame(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        if self.generation.is_multiple_of(256) {
            let g = self.generation;
            self.cache.retain(|_, (_, used)| g.wrapping_sub(*used) < 256);
        }
    }

    /// Shapes `text`. `max_w` limits the line width (`f32::INFINITY` = never wrap).
    pub fn block(&mut self, text: &str, s: &TextStyle, max_w: f32) -> Rc<TextBlock> {
        let key = Key {
            text: text.to_owned(),
            size: s.size.to_bits(),
            weight: s.weight,
            face: s.face,
            align: s.align,
            leading: s.leading.to_bits(),
            tracking: s.tracking.to_bits(),
            max_lines: s.max_lines,
            max_w: if max_w.is_finite() { (max_w.max(0.0) * 8.0).round() as u32 } else { u32::MAX },
        };
        let g = self.generation;
        if let Some((b, used)) = self.cache.get_mut(&key) {
            *used = g;
            return b.clone();
        }
        let b = Rc::new(self.shape(text, s, max_w).unwrap_or_else(|_| self.shape("", s, 0.0).expect("DirectWrite")));
        self.cache.insert(key, (b.clone(), g));
        b
    }

    fn shape(&self, text: &str, s: &TextStyle, max_w: f32) -> Result<TextBlock> {
        unsafe {
            let f = self.dwrite.CreateTextFormat(
                &self.families[&s.face],
                None,
                DWRITE_FONT_WEIGHT(s.weight as i32),
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                s.size,
                w!("pt-BR"),
            )?;
            let utf16: Vec<u16> = text.encode_utf16().collect();
            let bound = if max_w.is_finite() { max_w.max(0.0) } else { 100_000.0 };
            let layout = self.dwrite.CreateTextLayout(&utf16, &f, bound, 100_000.0)?;
            layout.SetTextAlignment(match s.align {
                Align::Start => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                Align::End => DWRITE_TEXT_ALIGNMENT_TRAILING,
            })?;
            if s.leading > 0.0 {
                let h = s.size * s.leading;
                layout.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, h, h * 0.5 + s.size * 0.36)?;
            }
            if s.tracking != 0.0
                && let Ok(l1) = layout.cast::<IDWriteTextLayout1>()
            {
                l1.SetCharacterSpacing(0.0, s.tracking, 0.0, DWRITE_TEXT_RANGE { startPosition: 0, length: u32::MAX })?;
            }
            if s.max_lines == 1 || !max_w.is_finite() {
                layout.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            } else {
                // Long words (paths, links) break instead of overflowing the column.
                let _ = layout.SetWordWrapping(DWRITE_WORD_WRAPPING_EMERGENCY_BREAK);
            }
            if s.max_lines > 0 && max_w.is_finite() {
                let sign = self.dwrite.CreateEllipsisTrimmingSign(&layout)?;
                let trim = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                layout.SetTrimming(&trim, &sign)?;
            }
            let mut m = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut m)?;
            if s.max_lines > 1 && m.lineCount > s.max_lines {
                let line = m.height / m.lineCount as f32;
                layout.SetMaxHeight(line * s.max_lines as f32 + 0.5)?;
                m.height = line * s.max_lines as f32;
                m.lineCount = s.max_lines;
            }
            let natural = m.widthIncludingTrailingWhitespace;
            // Aligned text needs the whole box; otherwise the block is as wide as its longest line.
            let w = if max_w.is_finite() && (s.align != Align::Start || m.lineCount > 1) {
                bound.min(natural.max(m.width)).max(if s.align == Align::Start { 0.0 } else { bound })
            } else {
                natural.min(bound)
            };
            Ok(TextBlock { layout, size: Size { w: w.ceil(), h: m.height.ceil() }, lines: m.lineCount })
        }
    }
}
