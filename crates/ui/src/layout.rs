//! Box layout: constraints go down the tree, sizes come back up.

use std::rc::Rc;

use crate::geom::*;
use crate::node::*;
use crate::text::{TextBlock, TextEngine};

/// Result of the layout of one node. `pos` is relative to the parent.
#[derive(Default)]
pub struct Laid {
    pub pos: Point,
    pub size: Size,
    pub kids: Vec<Laid>,
    pub block: Option<Rc<TextBlock>>,
    /// Height of the children, which may be larger than the node when it scrolls.
    pub content_h: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub min_w: f32,
    pub max_w: f32,
    pub min_h: f32,
    pub max_h: f32,
}

impl Limits {
    pub fn tight(s: Size) -> Limits {
        Limits { min_w: s.w, max_w: s.w, min_h: s.h, max_h: s.h }
    }

    pub fn loose(s: Size) -> Limits {
        Limits { min_w: 0.0, max_w: s.w, min_h: 0.0, max_h: s.h }
    }
}

fn axis(len: Len, style_min: f32, style_max: f32, lo: f32, hi: f32) -> (f32, f32) {
    let hi = hi.min(style_max);
    match len {
        Len::Px(v) => {
            let v = v.clamp(style_min.min(style_max), style_max).min(hi);
            (v, v)
        }
        Len::Fill(_) if hi.is_finite() => (hi, hi),
        _ => (lo.max(style_min).min(hi), hi),
    }
}

pub fn layout<M>(n: &Node<M>, lim: Limits, text: &mut TextEngine) -> Laid {
    let s = &n.style;
    let (min_w, max_w) = axis(s.w, s.min_w, s.max_w, lim.min_w, lim.max_w);
    let (min_h, max_h) = axis(s.h, s.min_h, s.max_h, lim.min_h, lim.max_h);
    let inner = Limits {
        min_w: (min_w - s.pad.w()).max(0.0),
        max_w: (max_w - s.pad.w()).max(0.0),
        min_h: (min_h - s.pad.h()).max(0.0),
        max_h: (max_h - s.pad.h()).max(0.0),
    };

    let mut out = Laid::default();
    let content = match &n.kind {
        Kind::Text { text: t, style, .. } => {
            let b = text.block(t, style, inner.max_w);
            let sz = b.size;
            out.block = Some(b);
            sz
        }
        Kind::Icon { size, .. } => Size { w: *size, h: *size },
        Kind::Picture { image, .. } => {
            let i = image.size();
            let k = (inner.max_w / i.w.max(1.0)).min(inner.max_h / i.h.max(1.0)).min(1.0);
            Size { w: i.w * k, h: i.h * k }
        }
        Kind::Canvas { .. } => Size { w: inner.min_w, h: inner.min_h },
        Kind::Toggle { .. } => Size { w: 40.0, h: 22.0 },
        Kind::Slider { .. } => Size { w: 160.0f32.min(inner.max_w), h: 22.0 },
        Kind::Field(f) => Size { w: 180.0f32.min(inner.max_w), h: (f.style.size * 1.5 + 14.0).round() },
        Kind::Hotkey { .. } => Size { w: 190.0f32.min(inner.max_w), h: 34.0 },
        Kind::Select { options, .. } if n.kids.is_empty() => {
            let st = crate::text::TextStyle::new(13.5, 400);
            let widest = options.iter().map(|(l, _)| text.block(l, &st, f32::INFINITY).size.w).fold(0.0, f32::max);
            Size { w: (widest + 46.0).min(inner.max_w), h: 34.0 }
        }
        Kind::Space => Size::default(),
        Kind::Box | Kind::Segments { .. } | Kind::Select { .. } => {
            let (kids, size, content_h) = container(n, inner, text);
            out.kids = kids;
            out.content_h = content_h;
            size
        }
    };
    out.size =
        Size { w: (content.w + s.pad.w()).max(min_w).min(max_w), h: (content.h + s.pad.h()).max(min_h).min(max_h) };
    for k in &mut out.kids {
        k.pos = k.pos.offset(s.pad.l, s.pad.t);
    }
    out
}

fn container<M>(n: &Node<M>, inner: Limits, text: &mut TextEngine) -> (Vec<Laid>, Size, f32) {
    let s = &n.style;
    if n.kids.is_empty() {
        return (Vec::new(), Size { w: inner.min_w, h: inner.min_h }, 0.0);
    }
    if let Some(min_col) = s.grid {
        return grid(n, min_col, inner, text);
    }
    if s.dir == Dir::Stack {
        return stacked(n, inner, text);
    }
    if let Some(line_gap) = s.wrap
        && let Some(r) = wrapped(n, line_gap, inner, text)
    {
        return r;
    }
    let lim = if s.scroll { Limits { max_h: f32::INFINITY, min_h: 0.0, ..inner } } else { inner };
    let (kids, size) = flex(n, lim, s.dir == Dir::Row, text);
    let content_h = size.h;
    let size = if s.scroll { Size { w: size.w, h: size.h.max(inner.min_h).min(inner.max_h) } } else { size };
    (kids, size, content_h)
}

fn stacked<M>(n: &Node<M>, inner: Limits, text: &mut TextEngine) -> (Vec<Laid>, Size, f32) {
    let lim = Limits { min_w: 0.0, min_h: 0.0, ..inner };
    let mut kids: Vec<Laid> = n.kids.iter().map(|k| layout(k, lim, text)).collect();
    let w = kids.iter().map(|k| k.size.w).fold(inner.min_w, f32::max);
    let h = kids.iter().map(|k| k.size.h).fold(inner.min_h, f32::max);
    for (k, src) in kids.iter_mut().zip(&n.kids) {
        let st = &src.style;
        k.pos = pt((w - k.size.w) * st.place.x + st.offset.x, (h - k.size.h) * st.place.y + st.offset.y);
    }
    (kids, Size { w, h }, h)
}

fn grid<M>(n: &Node<M>, min_col: f32, inner: Limits, text: &mut TextEngine) -> (Vec<Laid>, Size, f32) {
    let gap = n.style.gap;
    let width = if inner.max_w.is_finite() { inner.max_w } else { (min_col + gap) * n.kids.len() as f32 - gap };
    let cols = (((width + gap) / (min_col + gap)).floor() as usize).max(1);
    let col_w = (width - gap * (cols - 1) as f32) / cols as f32;
    let mut out = Vec::with_capacity(n.kids.len());
    let mut y = 0.0;
    for (r, chunk) in n.kids.chunks(cols).enumerate() {
        if r > 0 {
            y += gap;
        }
        let lim = Limits { min_w: col_w, max_w: col_w, min_h: 0.0, max_h: f32::INFINITY };
        let mut line: Vec<Laid> = chunk.iter().map(|k| layout(k, lim, text)).collect();
        let row_h = line.iter().map(|k| k.size.h).fold(0.0, f32::max);
        for (c, (k, src)) in line.iter_mut().zip(chunk).enumerate() {
            if k.size.h < row_h - 0.5 {
                *k = layout(src, Limits { min_h: row_h, max_h: row_h, ..lim }, text);
            }
            k.pos = pt(c as f32 * (col_w + gap), y);
        }
        out.extend(line);
        y += row_h;
    }
    (out, Size { w: width, h: y }, y)
}

/// Children in more than one line, or nothing when they fit in a single one.
fn wrapped<M>(n: &Node<M>, line_gap: f32, inner: Limits, text: &mut TextEngine) -> Option<(Vec<Laid>, Size, f32)> {
    let gap = n.style.gap;
    let free = Limits { min_w: 0.0, max_w: f32::INFINITY, min_h: 0.0, max_h: f32::INFINITY };
    let mut kids: Vec<Laid> = n.kids.iter().map(|k| layout(k, free, text)).collect();
    let real: Vec<usize> = (0..kids.len()).filter(|i| !matches!(n.kids[*i].kind, Kind::Space)).collect();
    let need = real.iter().map(|i| kids[*i].size.w + gap).sum::<f32>() - gap;
    if need <= inner.max_w {
        return None;
    }
    let (mut at, mut line): (Point, Vec<usize>) = (pt(0.0, 0.0), Vec::new());
    let mut width = 0.0f32;
    let close = |kids: &mut Vec<Laid>, line: &mut Vec<usize>, at: &mut Point| {
        let h = line.iter().map(|i| kids[*i].size.h).fold(0.0, f32::max);
        for i in line.drain(..) {
            kids[i].pos.y = at.y + h - kids[i].size.h;
        }
        *at = pt(0.0, at.y + h + line_gap);
    };
    for i in real {
        if kids[i].size.w > inner.max_w {
            kids[i] = layout(&n.kids[i], Limits { max_w: inner.max_w, ..free }, text);
        }
        if at.x > 0.0 && at.x + kids[i].size.w > inner.max_w {
            close(&mut kids, &mut line, &mut at);
        }
        kids[i].pos = pt(at.x, 0.0);
        at.x += kids[i].size.w + gap;
        width = width.max(at.x - gap);
        line.push(i);
    }
    close(&mut kids, &mut line, &mut at);
    let h = at.y - line_gap;
    Some((kids, Size { w: width.max(inner.min_w), h }, h))
}

fn flex<M>(n: &Node<M>, lim: Limits, horizontal: bool, text: &mut TextEngine) -> (Vec<Laid>, Size) {
    let s = &n.style;
    let (main_min, main_max, cross_min, cross_max) = if horizontal {
        (lim.min_w, lim.max_w, lim.min_h, lim.max_h)
    } else {
        (lim.min_h, lim.max_h, lim.min_w, lim.max_w)
    };
    let default_cross = s.cross.unwrap_or(if horizontal { Cross::Center } else { Cross::Stretch });
    let cross_of = |k: &Node<M>| k.style.align_self.unwrap_or(default_cross);
    let main_len = |k: &Node<M>| if horizontal { k.style.w } else { k.style.h };
    let cross_len = |k: &Node<M>| if horizontal { k.style.h } else { k.style.w };
    let limits = |mlo: f32, mhi: f32, clo: f32, chi: f32| {
        if horizontal {
            Limits { min_w: mlo, max_w: mhi, min_h: clo, max_h: chi }
        } else {
            Limits { min_w: clo, max_w: chi, min_h: mlo, max_h: mhi }
        }
    };
    let main_of = |l: &Laid| if horizontal { l.size.w } else { l.size.h };
    let cross_size_of = |l: &Laid| if horizontal { l.size.h } else { l.size.w };
    let tight_cross = cross_min >= cross_max - 0.01 && cross_max.is_finite();

    let gaps = s.gap * (n.kids.len() - 1) as f32;
    let mut out: Vec<Option<Laid>> = Vec::with_capacity(n.kids.len());
    let (mut used, mut weights) = (0.0, 0.0);
    for k in &n.kids {
        if let Len::Fill(w) = main_len(k)
            && main_max.is_finite()
        {
            weights += w;
            out.push(None);
            continue;
        }
        let clo = if tight_cross && cross_of(k) == Cross::Stretch { cross_max } else { 0.0 };
        let l = layout(k, limits(0.0, (main_max - used - gaps).max(0.0), clo, cross_max), text);
        used += main_of(&l);
        out.push(Some(l));
    }
    let free = (main_max - used - gaps).max(0.0);
    for (slot, k) in out.iter_mut().zip(&n.kids) {
        if slot.is_none() {
            let Len::Fill(w) = main_len(k) else { unreachable!() };
            let share = free * w / weights.max(0.0001);
            if matches!(k.kind, Kind::Space) {
                let size = if horizontal { Size { w: share, h: 0.0 } } else { Size { w: 0.0, h: share } };
                *slot = Some(Laid { size, ..Laid::default() });
                continue;
            }
            let clo = if tight_cross && cross_of(k) == Cross::Stretch { cross_max } else { 0.0 };
            *slot = Some(layout(k, limits(share, share, clo, cross_max), text));
        }
    }
    let mut kids: Vec<Laid> = out.into_iter().map(Option::unwrap).collect();

    let cross = kids.iter().map(&cross_size_of).fold(cross_min, f32::max).min(cross_max);
    for (l, k) in kids.iter_mut().zip(&n.kids) {
        if matches!(k.kind, Kind::Space) {
            continue;
        }
        if cross_of(k) == Cross::Stretch && !matches!(cross_len(k), Len::Px(_)) && cross_size_of(l) < cross - 0.01 {
            let m = main_of(l);
            // Wrapped text may get shorter when it becomes wider, so the main size is recomputed for columns.
            let relaxed = if horizontal { limits(m, m, cross, cross) } else { limits(0.0, main_max, cross, cross) };
            let fixed = matches!(main_len(k), Len::Fill(_)) && main_max.is_finite();
            *l = layout(k, if fixed { limits(m, m, cross, cross) } else { relaxed }, text);
        }
    }

    let total: f32 = kids.iter().map(&main_of).sum::<f32>() + gaps;
    let main = if weights > 0.0 { main_max } else { total.max(main_min) };
    let spare = (main - total).max(0.0);
    let (mut at, extra) = match s.main {
        Main::Start => (0.0, 0.0),
        Main::Center => (spare / 2.0, 0.0),
        Main::End => (spare, 0.0),
        Main::Between => (0.0, if kids.len() > 1 { spare / (kids.len() - 1) as f32 } else { 0.0 }),
    };
    for (l, k) in kids.iter_mut().zip(&n.kids) {
        let slack = cross - cross_size_of(l);
        let c = match cross_of(k) {
            Cross::Start | Cross::Stretch => 0.0,
            Cross::Center => slack / 2.0,
            Cross::End => slack,
        };
        let o = k.style.offset;
        l.pos = if horizontal { pt(at + o.x, c + o.y) } else { pt(c + o.x, at + o.y) };
        at += main_of(l) + s.gap + extra;
    }
    (kids, if horizontal { Size { w: main, h: cross } } else { Size { w: cross, h: main } })
}
