//! Drawing surface: a thin, safe layer over a Direct2D device context.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use windows::Win32::Foundation::D2DERR_RENDER_TARGET_HAS_LAYER_OR_CLIPRECT;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::core::{Interface, Result};
use windows_numerics::{Matrix3x2, Vector2};

use crate::geom::{Color, Point, Rect, pt, rect};
use crate::gfx::{Gfx, Image, Pixels, bitmap_props, upload};
use crate::icons::Icon;
use crate::text::{TextBlock, TextStyle};

/// How a shape is filled.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Fill {
    #[default]
    None,
    Solid(Color),
    /// Linear gradient. The two points are fractions of the shape (0..1).
    Linear(Point, Point, Vec<(f32, Color)>),
    /// Radial gradient: center and radius are fractions of the shape.
    Radial(Point, f32, Vec<(f32, Color)>),
}

impl Fill {
    /// Diagonal two-color gradient.
    pub fn diagonal(a: Color, b: Color) -> Fill {
        Fill::Linear(pt(0.0, 0.0), pt(1.0, 1.0), vec![(0.0, a), (1.0, b)])
    }

    pub fn vertical(a: Color, b: Color) -> Fill {
        Fill::Linear(pt(0.0, 0.0), pt(0.0, 1.0), vec![(0.0, a), (1.0, b)])
    }

    pub fn fade(&self, f: f32) -> Fill {
        if f >= 0.999 {
            return self.clone();
        }
        let stops = |s: &Vec<(f32, Color)>| s.iter().map(|(o, c)| (*o, c.fade(f))).collect();
        match self {
            Fill::None => Fill::None,
            Fill::Solid(c) => Fill::Solid(c.fade(f)),
            Fill::Linear(a, b, s) => Fill::Linear(*a, *b, stops(s)),
            Fill::Radial(c, r, s) => Fill::Radial(*c, *r, stops(s)),
        }
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Fill::None)
    }
}

impl From<Color> for Fill {
    fn from(c: Color) -> Fill {
        Fill::Solid(c)
    }
}

/// Soft shadow under a rounded rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub blur: f32,
    pub dy: f32,
    pub color: Color,
}

struct Bitmap {
    bmp: ID2D1Bitmap1,
    used: u32,
}

/// Blur or pixelate already made.
struct Made {
    bmp: ID2D1Bitmap1,
    /// Where it goes, in pixels from the corner of its region.
    to: Rect,
    used: u32,
}

/// Per-target drawing resources. Survives between frames.
pub struct Canvas {
    pub gfx: Rc<Gfx>,
    pub(crate) dc: ID2D1DeviceContext,
    brush: ID2D1SolidColorBrush,
    stops: HashMap<Vec<u32>, ID2D1GradientStopCollection>,
    bitmaps: HashMap<u64, Bitmap>,
    effects: HashMap<u64, Made>,
    /// Draws apart from the target.
    side: Option<ID2D1DeviceContext>,
    /// How many effects were made until now.
    made: u32,
    frame: u32,
}

impl Canvas {
    pub fn new(gfx: &Rc<Gfx>) -> Result<Canvas> {
        let dc = gfx.context()?;
        let brush = unsafe { dc.CreateSolidColorBrush(&d2d_color(Color::BLACK), None)? };
        Ok(Canvas {
            gfx: gfx.clone(),
            dc,
            brush,
            stops: HashMap::new(),
            bitmaps: HashMap::new(),
            effects: HashMap::new(),
            side: None,
            made: 0,
            frame: 0,
        })
    }

    /// Runs `draw` against `target`, in DIP units for the given scale.
    pub(crate) fn draw(
        &mut self,
        target: &ID2D1Bitmap1,
        scale: f32,
        clear: Color,
        draw: impl FnOnce(&mut Painter<'_>),
    ) -> Result<()> {
        self.frame = self.frame.wrapping_add(1);
        self.gfx.text.borrow_mut().next_frame();
        unsafe {
            self.dc.SetTarget(target);
            self.dc.SetDpi(96.0 * scale, 96.0 * scale);
            self.dc.BeginDraw();
            self.dc.SetTransform(&Matrix3x2::identity());
            self.dc.Clear(Some(&d2d_premultiplied(clear)));
        }
        draw(&mut Painter { c: self, scale, again: false, opacity: 1.0, limits: Vec::new() });
        let r = unsafe { self.dc.EndDraw(None, None) };
        unsafe { self.dc.SetTarget(None) };
        let f = self.frame;
        self.bitmaps.retain(|_, b| f.wrapping_sub(b.used) < 120);
        self.effects.retain(|_, e| f.wrapping_sub(e.used) < 2);
        if r.is_err() {
            self.gfx.mark_lost();
        }
        r
    }

    /// Draws off-screen and reads the pixels back.
    pub fn render(
        &mut self,
        w: u32,
        h: u32,
        scale: f32,
        clear: Color,
        draw: impl FnOnce(&mut Painter<'_>),
    ) -> Result<Pixels> {
        self.render_on(D2D1_ALPHA_MODE_PREMULTIPLIED, w, h, scale, clear, draw)
    }

    /// [`Canvas::render`] on a surface without transparency, like the one of an opaque window.
    pub(crate) fn render_opaque(
        &mut self,
        w: u32,
        h: u32,
        scale: f32,
        clear: Color,
        draw: impl FnOnce(&mut Painter<'_>),
    ) -> Result<Pixels> {
        self.render_on(D2D1_ALPHA_MODE_IGNORE, w, h, scale, clear, draw)
    }

    fn render_on(
        &mut self,
        alpha: D2D1_ALPHA_MODE,
        w: u32,
        h: u32,
        scale: f32,
        clear: Color,
        draw: impl FnOnce(&mut Painter<'_>),
    ) -> Result<Pixels> {
        unsafe {
            let size = D2D_SIZE_U { width: w.max(1), height: h.max(1) };
            let target = self.dc.CreateBitmap(size, None, 0, &bitmap_props(D2D1_BITMAP_OPTIONS_TARGET, alpha))?;
            self.draw(&target, scale, clear, draw)?;
            read_back(&self.dc, &target)
        }
    }
}

pub(crate) fn d2d_color(c: Color) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a: c.a }
}

fn d2d_premultiplied(c: Color) -> D2D1_COLOR_F {
    // Clear() takes a straight color for premultiplied targets.
    d2d_color(c)
}

pub(crate) fn d2d_rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F { left: r.x, top: r.y, right: r.right(), bottom: r.bottom() }
}

pub(crate) fn v2(p: Point) -> Vector2 {
    Vector2 { x: p.x, y: p.y }
}

fn rounded(r: Rect, radius: f32) -> D2D1_ROUNDED_RECT {
    let radius = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
    D2D1_ROUNDED_RECT { rect: d2d_rect(r), radiusX: radius, radiusY: radius }
}

/// One frame being drawn.
pub struct Painter<'a> {
    pub c: &'a mut Canvas,
    pub scale: f32,
    /// Set by a drawing that is still moving: it wants to be painted again in the next frame.
    pub again: bool,
    opacity: f32,
    /// What limits the drawing now, from the outside in.
    limits: Vec<Limit>,
}

enum Limit {
    /// A clip and the transform it was made with.
    Clip(D2D_RECT_F, Matrix3x2),
    Layer,
}

impl Painter<'_> {
    pub fn dc(&self) -> &ID2D1DeviceContext {
        &self.c.dc
    }

    pub fn gfx(&self) -> &Gfx {
        &self.c.gfx
    }

    fn solid(&self, c: Color) -> &ID2D1SolidColorBrush {
        unsafe { self.c.brush.SetColor(&d2d_color(c.fade(self.opacity))) };
        &self.c.brush
    }

    fn brush(&mut self, fill: &Fill, r: Rect) -> Option<ID2D1Brush> {
        match fill {
            Fill::None => None,
            Fill::Solid(c) => {
                if c.a <= 0.0 {
                    return None;
                }
                self.solid(*c).cast().ok()
            }
            Fill::Linear(a, b, stops) => {
                let coll = self.stops(stops)?;
                let p = |q: &Point| Vector2 { x: r.x + q.x * r.w, y: r.y + q.y * r.h };
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: p(a), endPoint: p(b) };
                unsafe { self.c.dc.CreateLinearGradientBrush(&props, None, &coll).ok()?.cast().ok() }
            }
            Fill::Radial(center, radius, stops) => {
                let coll = self.stops(stops)?;
                let radius = radius * r.w.max(r.h);
                let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                    center: Vector2 { x: r.x + center.x * r.w, y: r.y + center.y * r.h },
                    gradientOriginOffset: Vector2 { x: 0.0, y: 0.0 },
                    radiusX: radius,
                    radiusY: radius,
                };
                unsafe { self.c.dc.CreateRadialGradientBrush(&props, None, &coll).ok()?.cast().ok() }
            }
        }
    }

    fn stops(&mut self, stops: &[(f32, Color)]) -> Option<ID2D1GradientStopCollection> {
        let list: Vec<D2D1_GRADIENT_STOP> = stops
            .iter()
            .map(|(o, c)| D2D1_GRADIENT_STOP { position: *o, color: d2d_color(c.fade(self.opacity)) })
            .collect();
        let key: Vec<u32> = list
            .iter()
            .flat_map(|s| [s.position, s.color.r, s.color.g, s.color.b, s.color.a].map(f32::to_bits))
            .collect();
        if let Some(c) = self.c.stops.get(&key) {
            return Some(c.clone());
        }
        if self.c.stops.len() > 64 {
            self.c.stops.clear();
        }
        let rt: ID2D1RenderTarget = self.c.dc.cast().ok()?;
        let c = unsafe { rt.CreateGradientStopCollection(&list, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).ok()? };
        self.c.stops.insert(key, c.clone());
        Some(c)
    }

    pub fn fill_rect(&mut self, r: Rect, fill: impl Into<Fill>) {
        if let Some(b) = self.brush(&fill.into(), r) {
            unsafe { self.c.dc.FillRectangle(&d2d_rect(r), &b) };
        }
    }

    pub fn fill_round(&mut self, r: Rect, radius: f32, fill: impl Into<Fill>) {
        if radius <= 0.0 {
            return self.fill_rect(r, fill);
        }
        if let Some(b) = self.brush(&fill.into(), r) {
            unsafe { self.c.dc.FillRoundedRectangle(&rounded(r, radius), &b) };
        }
    }

    /// Border drawn inside the rectangle, so neighbours do not overlap.
    pub fn stroke_round(&mut self, r: Rect, radius: f32, width: f32, color: impl Into<Fill>) {
        if width <= 0.0 {
            return;
        }
        let inner = r.inflate(-width / 2.0);
        if let Some(b) = self.brush(&color.into(), r) {
            unsafe {
                self.c.dc.DrawRoundedRectangle(
                    &rounded(inner, (radius - width / 2.0).max(0.0)),
                    &b,
                    width,
                    None::<&ID2D1StrokeStyle>,
                )
            };
        }
    }

    pub fn fill_ellipse(&mut self, r: Rect, fill: impl Into<Fill>) {
        if let Some(b) = self.brush(&fill.into(), r) {
            unsafe { self.c.dc.FillEllipse(&ellipse(r), &b) };
        }
    }

    pub fn stroke_ellipse(&mut self, r: Rect, width: f32, color: impl Into<Fill>) {
        if let Some(b) = self.brush(&color.into(), r) {
            unsafe { self.c.dc.DrawEllipse(&ellipse(r), &b, width, None::<&ID2D1StrokeStyle>) };
        }
    }

    pub fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        let round = self.c.gfx.round_stroke.clone();
        unsafe { self.c.dc.DrawLine(v2(a), v2(b), self.solid(color), width, &round) };
    }

    /// Line with square ends: rulers, guides and separators.
    pub fn hairline(&mut self, a: Point, b: Point, width: f32, color: Color) {
        let flat = self.c.gfx.flat_stroke.clone();
        unsafe { self.c.dc.DrawLine(v2(a), v2(b), self.solid(color), width, &flat) };
    }

    /// Polyline or polygon.
    pub fn polyline(&mut self, points: &[Point], closed: bool, width: f32, color: Color) {
        if let Some(g) = self.polygon_geometry(points, closed) {
            let round = self.c.gfx.round_stroke.clone();
            unsafe { self.c.dc.DrawGeometry(&g, self.solid(color), width, &round) };
        }
    }

    pub fn fill_polygon(&mut self, points: &[Point], color: Color) {
        if let Some(g) = self.polygon_geometry(points, true) {
            unsafe { self.c.dc.FillGeometry(&g, self.solid(color), None::<&ID2D1Brush>) };
        }
    }

    /// Smooth curve through the points (quadratic mid-point smoothing), used by the pen and the highlighter.
    pub fn curve(&mut self, points: &[Point], width: f32, color: Color, flat: bool) {
        if points.len() < 3 {
            return self.polyline(points, false, width, color);
        }
        let Ok(g) = (unsafe { self.c.gfx.d2d_factory.CreatePathGeometry() }) else { return };
        unsafe {
            let Ok(sink) = g.Open() else { return };
            sink.BeginFigure(v2(points[0]), D2D1_FIGURE_BEGIN_HOLLOW);
            for w in points.windows(2).skip(1) {
                let mid = pt((w[0].x + w[1].x) / 2.0, (w[0].y + w[1].y) / 2.0);
                sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: v2(w[0]), point2: v2(mid) });
            }
            sink.AddLine(v2(*points.last().unwrap()));
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            if sink.Close().is_err() {
                return;
            }
        }
        let style = if flat { self.c.gfx.flat_stroke.clone() } else { self.c.gfx.round_stroke.clone() };
        unsafe { self.c.dc.DrawGeometry(&g, self.solid(color), width, &style) };
    }

    pub(crate) fn polygon_geometry(&self, points: &[Point], closed: bool) -> Option<ID2D1PathGeometry1> {
        if points.is_empty() {
            return None;
        }
        unsafe {
            let g = self.c.gfx.d2d_factory.CreatePathGeometry().ok()?;
            let sink = g.Open().ok()?;
            sink.SetFillMode(D2D1_FILL_MODE_WINDING);
            sink.BeginFigure(v2(points[0]), D2D1_FIGURE_BEGIN_FILLED);
            if points.len() == 1 {
                sink.AddLine(v2(points[0].offset(0.01, 0.0)));
            }
            for p in &points[1..] {
                sink.AddLine(v2(*p));
            }
            sink.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            sink.Close().ok()?;
            Some(g)
        }
    }

    /// Soft shadow with a Gaussian-like falloff, built from stacked rounded rectangles: no off-screen pass needed.
    pub fn shadow(&mut self, r: Rect, radius: f32, s: Shadow) {
        if s.color.a <= 0.0 || s.blur <= 0.0 {
            return;
        }
        let sigma = s.blur / 2.0;
        let steps = (s.blur * 0.9).clamp(8.0, 40.0) as i32;
        let r = r.offset(0.0, s.dy);
        let reach = |i: i32| 2.4 * sigma * (1.0 - 2.0 * i as f32 / steps as f32);
        let level = |d: f32| s.color.a * 0.5 * (1.0 - erf(d / (sigma * std::f32::consts::SQRT_2)));
        let mut acc = 0.0f32;
        for i in 0..=steps {
            let d = reach(i);
            let want = level(d);
            let a = 1.0 - (1.0 - want) / (1.0 - acc).max(1e-4);
            acc = want;
            if a > 0.0005 {
                let grown = r.inflate(d);
                if !grown.is_empty() {
                    self.fill_round(grown, (radius + d).max(sigma * 0.6), s.color.with_alpha(a));
                }
            }
        }
    }

    /// Focus ring or glow around a shape.
    pub fn ring(&mut self, r: Rect, radius: f32, gap: f32, width: f32, color: Color) {
        let o = r.inflate(gap + width);
        self.stroke_round(o, radius + gap + width, width, color);
    }

    pub fn block(&self, text: &str, s: &TextStyle, max_w: f32) -> Rc<TextBlock> {
        self.c.gfx.text.borrow_mut().block(text, s, max_w)
    }

    pub fn text_block(&mut self, b: &TextBlock, at: Point, color: Color) {
        unsafe {
            self.c.dc.DrawTextLayout(v2(at), &b.layout, self.solid(color), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT)
        };
    }

    /// Text inside a box: vertically centered, horizontally according to the style.
    pub fn text(&mut self, text: &str, s: &TextStyle, r: Rect, color: Color) {
        let b = self.block(text, s, r.w);
        self.text_block(&b, b.origin_for(r), color);
    }

    /// Stroke icon fitted in a square box.
    pub fn icon(&mut self, icon: Icon, r: Rect, color: Color, weight: f32) {
        let Ok(g) = self.c.gfx.icons.borrow_mut().get(&self.c.gfx.d2d_factory, icon) else { return };
        let k = r.w.min(r.h) / 24.0;
        let (ox, oy) = (r.x + (r.w - 24.0 * k) / 2.0, r.y + (r.h - 24.0 * k) / 2.0);
        let round = self.c.gfx.round_stroke.clone();
        self.transformed(Matrix3x2 { m11: k, m12: 0.0, m21: 0.0, m22: k, m31: ox, m32: oy }, |p| unsafe {
            p.c.dc.DrawGeometry(&g, p.solid(color), weight, &round)
        });
    }

    pub(crate) fn bitmap(&mut self, img: &Image) -> Option<ID2D1Bitmap1> {
        let frame = self.c.frame;
        if let Some(b) = self.c.bitmaps.get_mut(&img.id()) {
            b.used = frame;
            return Some(b.bmp.clone());
        }
        if img.px().w == 0 || img.px().h == 0 {
            return None;
        }
        let bmp = upload(&self.c.dc, img.px()).ok()?;
        self.c.bitmaps.insert(img.id(), Bitmap { bmp: bmp.clone(), used: frame });
        Some(bmp)
    }

    /// Draws `src` (in image pixels; `None` = everything) into `dst`.
    pub fn image(&mut self, img: &Image, dst: Rect, src: Option<Rect>, smooth: bool) {
        self.image_alpha(img, dst, src, smooth, 1.0);
    }

    pub fn image_alpha(&mut self, img: &Image, dst: Rect, src: Option<Rect>, smooth: bool, alpha: f32) {
        let Some(b) = self.bitmap(img) else { return };
        let mode =
            if smooth { D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC } else { D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR };
        let src = src.map(d2d_rect);
        unsafe {
            self.c.dc.DrawBitmap(
                &b,
                Some(&d2d_rect(dst)),
                self.opacity * alpha,
                mode,
                src.as_ref().map(|r| r as *const _),
                None,
            )
        };
    }

    /// Image cropped to fill the box (like CSS `object-fit: cover`), with rounded corners.
    pub fn image_cover(&mut self, img: &Image, dst: Rect, radius: f32) {
        let s = img.size();
        if s.w <= 0.0 || s.h <= 0.0 || dst.is_empty() {
            return;
        }
        let k = (dst.w / s.w).max(dst.h / s.h);
        let (vw, vh) = (dst.w / k, dst.h / k);
        let src = rect((s.w - vw) / 2.0, (s.h - vh) / 2.0, vw, vh);
        self.clip_round(dst, radius, |p| p.image(img, dst, Some(src), true));
    }

    /// Image scaled to fit entirely inside the box. Returns the rectangle it occupies.
    pub fn image_contain(&mut self, img: &Image, dst: Rect, radius: f32) -> Rect {
        let s = img.size();
        if s.w <= 0.0 || s.h <= 0.0 || dst.is_empty() {
            return dst;
        }
        let k = (dst.w / s.w).min(dst.h / s.h).min(1.0);
        let (w, h) = (s.w * k, s.h * k);
        let r = rect(dst.x + (dst.w - w) / 2.0, dst.y + (dst.h - h) / 2.0, w, h);
        self.clip_round(r, radius, |p| p.image(img, r, None, true));
        r
    }

    pub fn clip_rect(&mut self, r: Rect, f: impl FnOnce(&mut Self)) {
        let (r, mut m) = (d2d_rect(r), Matrix3x2::default());
        unsafe {
            self.c.dc.GetTransform(&mut m);
            self.c.dc.PushAxisAlignedClip(&r, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
        self.limits.push(Limit::Clip(r, m));
        f(self);
        self.limits.pop();
        unsafe { self.c.dc.PopAxisAlignedClip() };
    }

    pub fn clip_round(&mut self, r: Rect, radius: f32, f: impl FnOnce(&mut Self)) {
        if radius <= 0.0 {
            return self.clip_rect(r, f);
        }
        match unsafe { self.c.gfx.d2d_factory.CreateRoundedRectangleGeometry(&rounded(r, radius)) } {
            Ok(g) => self.clip_geometry(&g, f),
            Err(_) => self.clip_rect(r, f),
        }
    }

    pub fn clip_ellipse(&mut self, r: Rect, f: impl FnOnce(&mut Self)) {
        match unsafe { self.c.gfx.d2d_factory.CreateEllipseGeometry(&ellipse(r)) } {
            Ok(g) => self.clip_geometry(&g, f),
            Err(_) => self.clip_rect(r, f),
        }
    }

    pub fn clip_polygon(&mut self, points: &[Point], f: impl FnOnce(&mut Self)) {
        if let Some(g) = self.polygon_geometry(points, true) {
            self.clip_geometry(&g, f);
        }
    }

    /// Clips to everything outside the given shapes, within `area`.
    pub fn clip_outside(&mut self, area: Rect, holes: &[Hole], f: impl FnOnce(&mut Self)) {
        if let Ok(g) = self.outside(area, holes) {
            self.clip_geometry(&g, f);
        }
    }

    /// Makes transparent everything outside the given shapes, within `area`. The edges are smooth.
    pub fn erase_outside(&mut self, area: Rect, holes: &[Hole]) {
        let Ok(g) = self.outside(area, holes) else { return };
        unsafe {
            self.c.dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
            self.c.dc.FillGeometry(&g, self.solid(Color::TRANSPARENT), None::<&ID2D1Brush>);
            self.c.dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
        }
    }

    fn outside(&self, area: Rect, holes: &[Hole]) -> Result<ID2D1Geometry> {
        {
            unsafe {
                let fac = &self.c.gfx.d2d_factory;
                let mut acc: ID2D1Geometry = fac.CreateRectangleGeometry(&d2d_rect(area))?.cast()?;
                for h in holes {
                    let g: ID2D1Geometry = match h {
                        Hole::Rect(r, radius) => fac.CreateRoundedRectangleGeometry(&rounded(*r, *radius))?.cast()?,
                        Hole::Ellipse(r) => fac.CreateEllipseGeometry(&ellipse(*r))?.cast()?,
                        Hole::Polygon(p) => match self.polygon_geometry(p, true) {
                            Some(g) => g.cast()?,
                            None => continue,
                        },
                    };
                    let out = fac.CreatePathGeometry()?;
                    let sink = out.Open()?;
                    acc.CombineWithGeometry(&g, D2D1_COMBINE_MODE_EXCLUDE, None, 0.1, &sink)?;
                    sink.Close()?;
                    acc = out.cast()?;
                }
                Ok(acc)
            }
        }
    }

    pub(crate) fn clip_geometry<G>(&mut self, g: &G, f: impl FnOnce(&mut Self))
    where
        G: Interface,
    {
        let Ok(geometry) = g.cast::<ID2D1Geometry>() else { return };
        self.layer(Some(geometry), 1.0, f);
    }

    /// Draws `f` as a group with a common opacity.
    pub fn group(&mut self, opacity: f32, f: impl FnOnce(&mut Self)) {
        if opacity >= 0.999 {
            return f(self);
        }
        if opacity > 0.001 {
            self.layer(None, opacity, f);
        }
    }

    fn layer(&mut self, mask: Option<ID2D1Geometry>, opacity: f32, f: impl FnOnce(&mut Self)) {
        const EVERYTHING: D2D_RECT_F = D2D_RECT_F { left: -1e6, top: -1e6, right: 1e6, bottom: 1e6 };
        let mut params = D2D1_LAYER_PARAMETERS1 {
            contentBounds: EVERYTHING,
            geometricMask: core::mem::ManuallyDrop::new(mask),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity,
            opacityBrush: core::mem::ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        unsafe {
            self.c.dc.PushLayer(&params, None::<&ID2D1Layer>);
            self.limits.push(Limit::Layer);
            f(self);
            self.limits.pop();
            self.c.dc.PopLayer();
            core::mem::ManuallyDrop::drop(&mut params.geometricMask);
        }
    }

    /// Multiplies the opacity of everything drawn by `f` without an extra layer (shapes must not overlap).
    pub fn faded(&mut self, opacity: f32, f: impl FnOnce(&mut Self)) {
        let old = self.opacity;
        self.opacity *= opacity;
        f(self);
        self.opacity = old;
    }

    pub fn transformed(&mut self, m: Matrix3x2, f: impl FnOnce(&mut Self)) {
        unsafe {
            let mut old = Matrix3x2::default();
            self.c.dc.GetTransform(&mut old);
            self.c.dc.SetTransform(&(m * old));
            f(self);
            self.c.dc.SetTransform(&old);
        }
    }

    pub fn translated(&mut self, dx: f32, dy: f32, f: impl FnOnce(&mut Self)) {
        self.transformed(Matrix3x2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, m31: dx, m32: dy }, f);
    }

    /// Scales around the origin after moving it to `(dx, dy)`.
    pub fn scaled(&mut self, k: f32, dx: f32, dy: f32, f: impl FnOnce(&mut Self)) {
        self.transformed(Matrix3x2 { m11: k, m12: 0.0, m21: 0.0, m22: k, m31: dx, m32: dy }, f);
    }

    pub fn rotated(&mut self, degrees: f32, center: Point, f: impl FnOnce(&mut Self)) {
        let (s, c) = degrees.to_radians().sin_cos();
        let m = Matrix3x2 {
            m11: c,
            m12: s,
            m21: -s,
            m22: c,
            m31: center.x - c * center.x + s * center.y,
            m32: center.y - s * center.x - c * center.y,
        };
        self.transformed(m, f);
    }

    /// Applies an effect to what is already drawn inside `r` and puts the result back in place. Used by blur and pixelate,
    /// which must also cover the annotations underneath. The effect grows with the zoom, so that it looks the same on screen
    /// and in the exported file.
    pub fn filter(&mut self, r: Rect, filter: Filter, radius: f32, under: Under) {
        let dc = self.c.dc.clone();
        let (mut dpi, mut m) = ((0.0, 0.0), Matrix3x2::default());
        let size = unsafe {
            dc.GetDpi(&mut dpi.0, &mut dpi.1);
            dc.GetTransform(&mut m);
            dc.GetPixelSize()
        };
        let (k, at) = (m.m11 * self.scale, pt(m.m31 * self.scale, m.m32 * self.scale));
        // From here on, everything is in pixels of the target.
        let px = |r: Rect| in_pixels(r, &m, self.scale);
        let filter = match filter {
            Filter::Blur(sigma) => Filter::Blur((sigma * k).max(0.5)),
            Filter::Pixelate(block) => Filter::Pixelate((block * k).round().max(2.0)),
        };
        let region = px(r);
        let mut picture = px(under.area).intersect(rect(0.0, 0.0, size.width as f32, size.height as f32));
        for l in &self.limits {
            // Out of a clip there is something else, that would come in with the neighbours.
            if let Limit::Clip(r, of) = l {
                let r = rect(r.left, r.top, r.right - r.left, r.bottom - r.top);
                picture = picture.intersect(in_pixels(r, of, self.scale));
            }
        }
        let seen = region.intersect(picture);
        if seen.w < 1.0 || seen.h < 1.0 {
            return;
        }
        // Blur needs real neighbours, or the border of the region would fade out.
        let from = match filter {
            Filter::Blur(sigma) => seen.inflate((sigma * 3.0).ceil()).intersect(picture),
            Filter::Pixelate(_) => seen,
        };
        let key = {
            let (kind, strength) = match filter {
                Filter::Blur(v) => (0, v),
                Filter::Pixelate(v) => (1, v),
            };
            // A drag that moves the picture by whole pixels changes nothing.
            let part = from.offset(-region.x, -region.y);
            let numbers = [strength, k, at.x - at.x.floor(), at.y - at.y.floor()];
            let rects = [r, part, seen.offset(-region.x, -region.y)];
            let mut h = DefaultHasher::new();
            (under.id, kind, unsafe { dc.GetPixelFormat().alphaMode.0 }).hash(&mut h);
            numbers.iter().for_each(|v| v.to_bits().hash(&mut h));
            rects.iter().flat_map(|r| [r.x, r.y, r.w, r.h]).for_each(|v| v.to_bits().hash(&mut h));
            h.finish()
        };
        let frame = self.c.frame;
        let made = match self.c.effects.get_mut(&key) {
            Some(e) => {
                e.used = frame;
                Ok((e.bmp.clone(), e.to))
            }
            None => self.make_effect(from, region, seen, filter).inspect(|(bmp, to)| {
                self.c.effects.insert(key, Made { bmp: bmp.clone(), to: *to, used: frame });
            }),
        };
        unsafe {
            dc.SetDpi(96.0, 96.0);
            dc.SetTransform(&Matrix3x2::identity());
        }
        let radius = radius * k;
        self.clip_rect(seen, |p| match made {
            Ok((bmp, to)) => p.clip_round(region, radius, |p| {
                let (to, mode) = (d2d_rect(to.offset(region.x, region.y)), D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR);
                unsafe { p.c.dc.DrawBitmap(&bmp, Some(&to), 1.0, mode, None, None) }
            }),
            Err(_) => p.fill_round(region, radius, COVER),
        });
        unsafe {
            dc.SetDpi(dpi.0, dpi.1);
            dc.SetTransform(&m);
        }
    }

    /// Makes the effect with what is drawn in `from`. The answer is the picture and where it goes, from the corner of
    /// `region`. Everything is in pixels of the target.
    fn make_effect(&mut self, from: Rect, region: Rect, seen: Rect, filter: Filter) -> Result<(ID2D1Bitmap1, Rect)> {
        let copy = self.copy_of(from)?;
        self.c.made = self.c.made.wrapping_add(1);
        match filter {
            Filter::Blur(sigma) => {
                let side = match &self.c.side {
                    Some(s) => s.clone(),
                    None => self.c.side.insert(self.c.gfx.context()?).clone(),
                };
                Ok((unsafe { blurred(&side, &copy, from, seen, sigma)? }, seen.offset(-region.x, -region.y)))
            }
            Filter::Pixelate(block) => {
                // Blocks are counted from the corner of the region even when it starts outside the target, so that they
                // do not dance while the picture is dragged around.
                let gone = pt((from.x - region.x) % block, (from.y - region.y) % block);
                // The mean is made on the CPU: the filters of the video card skip pixels when shrinking this much.
                let px = unsafe { read_back(&self.c.dc, &copy)? };
                let small = average_blocks(&px, block as usize, (gone.x as usize, gone.y as usize));
                let at = pt(from.x - gone.x - region.x, from.y - gone.y - region.y);
                Ok((upload(&self.c.dc, &small)?, rect(at.x, at.y, small.w as f32 * block, small.h as f32 * block)))
            }
        }
    }

    /// Copy of a piece of what is already drawn, given in pixels of the target.
    fn copy_of(&mut self, r: Rect) -> Result<ID2D1Bitmap1> {
        let dc = &self.c.dc;
        if self.limits.iter().any(|l| matches!(l, Limit::Layer)) {
            // What is drawn inside a layer only reaches the target when the layer ends.
            return Err(D2DERR_RENDER_TARGET_HAS_LAYER_OR_CLIPRECT.into());
        }
        unsafe {
            // The copy has to be of the same kind as the target, and the one of the capture layer has no transparency.
            let props = bitmap_props(D2D1_BITMAP_OPTIONS_NONE, dc.GetPixelFormat().alphaMode);
            let copy = dc.CreateBitmap(D2D_SIZE_U { width: r.w as u32, height: r.h as u32 }, None, 0, &props)?;
            // Windows does not read a target that has a clip: they leave for a moment.
            for _ in &self.limits {
                dc.PopAxisAlignedClip();
            }
            let from =
                D2D_RECT_U { left: r.x as u32, top: r.y as u32, right: r.right() as u32, bottom: r.bottom() as u32 };
            let done = dc.Flush(None, None).and_then(|_| copy.CopyFromRenderTarget(None, dc, Some(&from)));
            let mut m = Matrix3x2::default();
            dc.GetTransform(&mut m);
            for l in &self.limits {
                if let Limit::Clip(r, of) = l {
                    dc.SetTransform(of);
                    dc.PushAxisAlignedClip(r, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                }
            }
            dc.SetTransform(&m);
            done.map(|_| copy)
        }
    }
}

/// A rectangle drawn with the transform `m`, in whole pixels of the target.
fn in_pixels(r: Rect, m: &Matrix3x2, scale: f32) -> Rect {
    let (k, at) = (m.m11 * scale, pt(m.m31 * scale, m.m32 * scale));
    rect(r.x * k + at.x, r.y * k + at.y, r.w * k, r.h * k).round()
}

/// The part `seen` of `copy`, taken from `from`, out of focus.
unsafe fn blurred(
    dc: &ID2D1DeviceContext,
    copy: &ID2D1Bitmap1,
    from: Rect,
    seen: Rect,
    sigma: f32,
) -> Result<ID2D1Bitmap1> {
    unsafe {
        let size = D2D_SIZE_U { width: seen.w as u32, height: seen.h as u32 };
        let props = bitmap_props(D2D1_BITMAP_OPTIONS_TARGET, copy.GetPixelFormat().alphaMode);
        let out = dc.CreateBitmap(size, None, 0, &props)?;
        let fx = dc.CreateEffect(&CLSID_D2D1GaussianBlur)?;
        fx.SetInput(0, copy, true);
        fx.SetValue(
            D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32,
            D2D1_PROPERTY_TYPE_FLOAT,
            &sigma.to_le_bytes(),
        )?;
        fx.SetValue(
            D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32,
            D2D1_PROPERTY_TYPE_ENUM,
            &(D2D1_BORDER_MODE_HARD.0 as u32).to_le_bytes(),
        )?;
        let img = fx.GetOutput()?;
        dc.SetTarget(&out);
        dc.SetDpi(96.0, 96.0);
        dc.BeginDraw();
        dc.DrawImage(
            &img,
            Some(&v2(pt(from.x - seen.x, from.y - seen.y))),
            None,
            D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            D2D1_COMPOSITE_MODE_SOURCE_COPY,
        );
        let done = dc.EndDraw(None, None);
        dc.SetTarget(None);
        done.map(|_| out)
    }
}

/// What covers a region when its effect cannot be made. Whoever uses it is hiding something: better a plain color than
/// the picture as it was.
const COVER: Color = Color::rgb(0x8E95A3);

unsafe fn read_back(dc: &ID2D1DeviceContext, bmp: &ID2D1Bitmap1) -> Result<Pixels> {
    unsafe {
        let size = bmp.GetPixelSize();
        let alpha = bmp.GetPixelFormat().alphaMode;
        let props = bitmap_props(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, alpha);
        let read = dc.CreateBitmap(size, None, 0, &props)?;
        read.CopyFromBitmap(None, bmp, None)?;
        let map = read.Map(D2D1_MAP_OPTIONS_READ)?;
        let mut px = Pixels::new(size.width, size.height);
        let stride = px.stride();
        for (y, row) in px.data.chunks_exact_mut(stride).enumerate() {
            std::ptr::copy_nonoverlapping(map.bits.add(y * map.pitch as usize), row.as_mut_ptr(), stride);
        }
        read.Unmap()?;
        if alpha == D2D1_ALPHA_MODE_IGNORE {
            // Whatever is there means nothing.
            px.data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
        }
        Ok(px)
    }
}

/// Mean color of each `block`×`block` square. The first column and the first row may have lost some pixels already.
fn average_blocks(px: &Pixels, block: usize, gone: (usize, usize)) -> Pixels {
    let cells = |len: u32, gone: usize| {
        let len = len as usize;
        (0..(len + gone).div_ceil(block))
            .map(move |i| (i * block).saturating_sub(gone)..((i + 1) * block - gone).min(len))
            .collect::<Vec<_>>()
    };
    let (cols, rows) = (cells(px.w, gone.0), cells(px.h, gone.1));
    let mut out = Pixels::new(cols.len() as u32, rows.len() as u32);
    let (from, mut to) = (px.stride(), out.data.as_chunks_mut::<4>().0.iter_mut());
    for ys in &rows {
        for xs in &cols {
            let mut sum = [0u32; 4];
            for y in ys.clone() {
                for p in px.data[y * from + xs.start * 4..y * from + xs.end * 4].as_chunks::<4>().0 {
                    sum.iter_mut().zip(p).for_each(|(s, v)| *s += *v as u32);
                }
            }
            let n = (xs.len() * ys.len()) as u32;
            *to.next().unwrap() = sum.map(|s| ((s + n / 2) / n) as u8);
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Filter {
    /// Gaussian blur with the given standard deviation, in pixels.
    Blur(f32),
    /// Mosaic with the given block side, in pixels.
    Pixelate(f32),
}

/// What an effect works on: the picture drawn until then.
#[derive(Clone, Copy, Debug)]
pub struct Under {
    /// Where the picture is, in the current coordinates. The effect neither reads nor covers anything outside of it.
    pub area: Rect,
    /// Has to change with anything that is drawn there: while it is the same, the effect is not made again.
    pub id: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hole {
    Rect(Rect, f32),
    Ellipse(Rect),
    Polygon(Vec<Point>),
}

fn ellipse(r: Rect) -> D2D1_ELLIPSE {
    D2D1_ELLIPSE { point: v2(r.center()), radiusX: r.w / 2.0, radiusY: r.h / 2.0 }
}

/// Abramowitz–Stegun approximation of the error function (enough for shadows).
fn erf(x: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.3275911 * x.abs());
    let y = 1.0
        - (((((1.061_405_4 * t - 1.453_152_1) * t) + 1.421_413_8) * t - 0.284_496_72) * t + 0.254_829_6)
            * t
            * (-x * x).exp();
    if x < 0.0 { -y } else { y }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Driver, init_com};
    use windows::Win32::Graphics::Direct3D11::*;
    use windows::Win32::Graphics::Dxgi::Common::*;
    use windows::Win32::Graphics::Dxgi::IDXGISurface;

    const W: u32 = 240;
    const H: u32 = 120;

    /// Black and white stripes, thinner than any block: the worst case for hiding something.
    fn stripes() -> Image {
        let mut px = Pixels::new(W, H);
        for (i, p) in px.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let v = if (i % W as usize / 3).is_multiple_of(2) { 255 } else { 0 };
            p.copy_from_slice(&[v, v, v, 255]);
        }
        Image::new(px)
    }

    /// Draws on a surface like the one of a window and reads what the person would see. The capture layer is an opaque
    /// window, whose surface has no transparency.
    fn seen(g: &Rc<Gfx>, opaque: bool, draw: impl FnOnce(&mut Painter<'_>)) -> Pixels {
        unsafe {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: W,
                Height: H,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                ..Default::default()
            };
            let mut tex = None;
            g.d3d.CreateTexture2D(&desc, None, Some(&mut tex)).unwrap();
            let tex: ID3D11Texture2D = tex.unwrap();
            let alpha = if opaque { D2D1_ALPHA_MODE_IGNORE } else { D2D1_ALPHA_MODE_PREMULTIPLIED };
            let mut c = Canvas::new(g).unwrap();
            let props = bitmap_props(D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, alpha);
            let target = c.dc.CreateBitmapFromDxgiSurface(&tex.cast::<IDXGISurface>().unwrap(), Some(&props)).unwrap();
            c.draw(&target, 1.0, if opaque { Color::BLACK } else { Color::TRANSPARENT }, draw).unwrap();

            let mut copy = None;
            let read = D3D11_TEXTURE2D_DESC {
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..desc
            };
            g.d3d.CreateTexture2D(&read, None, Some(&mut copy)).unwrap();
            let copy: ID3D11Texture2D = copy.unwrap();
            let ctx = g.d3d.GetImmediateContext().unwrap();
            ctx.CopyResource(&copy, &tex);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut map)).unwrap();
            let mut px = Pixels::new(W, H);
            let stride = px.stride();
            for (y, row) in px.data.chunks_exact_mut(stride).enumerate() {
                let from = (map.pData as *const u8).add(y * map.RowPitch as usize);
                std::ptr::copy_nonoverlapping(from, row.as_mut_ptr(), stride);
            }
            ctx.Unmap(&copy, 0);
            px
        }
    }

    /// Difference between the lightest and the darkest pixel of the middle line, away from the borders.
    fn contrast(px: &Pixels) -> u8 {
        let row: Vec<u8> = (60..180).map(|x| px.get(x, 60).unwrap()[0]).collect();
        row.iter().max().unwrap() - row.iter().min().unwrap()
    }

    /// What can be around the picture when an effect is drawn.
    #[derive(Clone, Copy, Debug)]
    enum Around {
        Nothing,
        /// The editor keeps the picture inside its board.
        Clip,
        Clips,
        /// Windows does not let anybody read what is inside a layer.
        Layer,
    }

    fn inside(p: &mut Painter<'_>, around: Around, f: impl FnOnce(&mut Painter<'_>)) {
        let r = rect(10.0, 10.0, 220.0, 100.0);
        match around {
            Around::Nothing => f(p),
            Around::Clip => p.clip_rect(r, f),
            Around::Clips => p.clip_rect(r, |p| {
                p.translated(4.0, 2.0, |p| p.clip_rect(r.inflate(-2.0), |p| p.translated(-4.0, -2.0, f)))
            }),
            Around::Layer => p.group(0.9, f),
        }
    }

    #[test]
    fn blur_and_pixelate_hide_what_is_under_them_wherever_they_are_drawn() {
        init_com();
        let img = stripes();
        let all = rect(0.0, 0.0, W as f32, H as f32);
        for driver in [Driver::Software, Driver::Auto] {
            let g = Gfx::new(driver).unwrap();
            for opaque in [false, true] {
                for around in [Around::Nothing, Around::Clip, Around::Clips, Around::Layer] {
                    let plain = seen(&g, opaque, |p| inside(p, Around::Nothing, |p| p.image(&img, all, None, false)));
                    assert_eq!(contrast(&plain), 255, "the stripes are there");
                    for filter in [Filter::Blur(14.0), Filter::Pixelate(14.0)] {
                        let px = seen(&g, opaque, |p| {
                            p.image(&img, all, None, false);
                            let under = Under { area: all, id: 1 };
                            inside(p, around, |p| p.filter(rect(30.0, 20.0, 180.0, 80.0), filter, 6.0, under));
                        });
                        let c = contrast(&px);
                        let case = format!("{filter:?}, {driver:?}, opaque: {opaque}, inside {around:?}");
                        assert!(c < 60, "{case}: contrast of {c}");
                        // The effect stays in its place, and the clips are still there after it.
                        assert_eq!(px.get(2, 60), plain.get(2, 60), "{case}: outside the region");
                        assert_eq!(px.get(237, 60), plain.get(237, 60), "{case}: outside the region");
                    }
                }
            }
        }
    }

    /// Reading the screen back takes time: with a few regions, a drag would not follow the mouse.
    #[test]
    fn an_effect_is_not_made_again_until_something_changes_under_it() {
        init_com();
        let img = stripes();
        let all = rect(0.0, 0.0, W as f32, H as f32);
        for driver in [Driver::Software, Driver::Auto] {
            let g = Gfx::new(driver).unwrap();
            for filter in [Filter::Blur(5.0), Filter::Pixelate(14.0)] {
                let draw = |c: &mut Canvas, x: f32, spot: bool| {
                    let done = c.render_opaque(W, H, 1.0, Color::BLACK, |p| {
                        p.translated(x, 0.0, |p| {
                            p.image(&img, all, None, false);
                            if spot {
                                p.fill_rect(rect(60.0, 40.0, 30.0, 20.0), Color::rgb(0xFF0000));
                            }
                            p.filter(rect(40.0, 30.0, 90.0, 50.0), filter, 6.0, Under { area: all, id: spot as u64 });
                        })
                    });
                    done.unwrap()
                };
                let fresh = |x: f32, spot: bool| draw(&mut Canvas::new(&g).unwrap(), x, spot);
                let mut c = Canvas::new(&g).unwrap();
                let case = format!("{filter:?}, {driver:?}");
                let first = draw(&mut c, 0.0, false);
                assert!(first == draw(&mut c, 0.0, false) && first == fresh(0.0, false), "{case}: the same picture");
                assert!(draw(&mut c, 20.0, false) == fresh(20.0, false), "{case}: it goes along with the picture");
                assert_eq!(c.made, 1, "{case}");
                assert!(draw(&mut c, 20.0, true) == fresh(20.0, true), "{case}: something new under it");
                assert_eq!(c.made, 2, "{case}");
                assert!(draw(&mut c, -70.0, true) == fresh(-70.0, true), "{case}: half of it is out of the window");
                draw(&mut c, 0.0, false);
                draw(&mut c, 0.0, false);
                assert_eq!(c.effects.len(), 1, "{case}: the old ones are gone");
            }
        }
    }

    #[test]
    fn an_effect_stays_inside_the_picture() {
        init_com();
        let g = Gfx::new(Driver::Software).unwrap();
        let green = Color::rgb(0x00FF00);
        let all = rect(0.0, 0.0, W as f32, H as f32);
        for filter in [Filter::Blur(8.0), Filter::Pixelate(20.0)] {
            let px = seen(&g, true, |p| {
                p.fill_rect(all, green);
                let area = rect(0.0, 0.0, 100.0, 80.0);
                p.fill_rect(area, Color::rgb(0x0000FF));
                p.filter(rect(30.0, 30.0, 190.0, 80.0), filter, 0.0, Under { area, id: 1 });
            });
            assert_eq!(px.get(99, 50).unwrap()[..3], [0, 0, 255], "{filter:?}: nothing of what is around comes in");
            assert_eq!(px.get(50, 79).unwrap()[..3], [0, 0, 255], "{filter:?}");
            assert_eq!(px.get(101, 50).unwrap()[..3], [0, 255, 0], "{filter:?}: nor is it covered");
            assert_eq!(px.get(50, 81).unwrap()[..3], [0, 255, 0], "{filter:?}");
        }
    }

    #[test]
    fn an_effect_does_not_bring_what_is_out_of_the_clip() {
        init_com();
        let g = Gfx::new(Driver::Software).unwrap();
        let all = rect(0.0, 0.0, W as f32, H as f32);
        for filter in [Filter::Blur(8.0), Filter::Pixelate(20.0)] {
            let px = seen(&g, true, |p| {
                p.fill_rect(all, Color::rgb(0x00FF00));
                p.translated(10.0, 0.0, |p| {
                    p.clip_rect(rect(50.0, 0.0, 180.0, 120.0), |p| {
                        p.fill_rect(all, Color::rgb(0x0000FF));
                        p.filter(rect(20.0, 30.0, 150.0, 60.0), filter, 0.0, Under { area: all, id: 1 });
                    });
                });
            });
            assert_eq!(px.get(61, 60).unwrap()[..3], [0, 0, 255], "{filter:?}");
            assert_eq!(px.get(58, 60).unwrap()[..3], [0, 255, 0], "{filter:?}: nor does it leave the clip");
        }
    }

    #[test]
    fn a_clip_still_holds_after_an_effect() {
        init_com();
        let g = Gfx::new(Driver::Software).unwrap();
        let img = stripes();
        let all = rect(0.0, 0.0, W as f32, H as f32);
        let px = seen(&g, true, |p| {
            p.fill_rect(all, Color::rgb(0x00FF00));
            p.clip_rect(rect(40.0, 20.0, 100.0, 60.0), |p| {
                p.image(&img, all, None, false);
                p.filter(all, Filter::Pixelate(20.0), 0.0, Under { area: all, id: 1 });
                p.fill_rect(rect(60.0, 0.0, 400.0, 400.0), Color::rgb(0x0000FF));
            });
        });
        assert_eq!(px.get(10, 50).unwrap()[..3], [0, 255, 0], "left of the clip");
        assert_eq!(px.get(180, 50).unwrap()[..3], [0, 255, 0], "right of the clip");
        assert_eq!(px.get(100, 50).unwrap()[..3], [0, 0, 255], "inside the clip, after the effect");
        assert_eq!(px.get(100, 100).unwrap()[..3], [0, 255, 0], "below the clip");
    }

    #[test]
    fn pixelate_covers_even_a_sliver_of_its_first_block() {
        init_com();
        let g = Gfx::new(Driver::Software).unwrap();
        let img = stripes();
        let px = seen(&g, false, |p| {
            let all = rect(0.0, 0.0, W as f32, H as f32);
            p.image(&img, all, None, false);
            // Only five pixels of it are on the picture, less than a block.
            let under = Under { area: all, id: 1 };
            p.filter(rect(-100.0, 20.0, 105.0, 80.0), Filter::Pixelate(14.0), 0.0, under);
        });
        let line: Vec<u8> = (0..5).map(|x| px.get(x, 60).unwrap()[0]).collect();
        assert!(line.iter().all(|v| *v == line[0]) && line[0] != 0 && line[0] != 255, "{line:?}");
        assert_eq!((px.get(6, 60).unwrap()[0], px.get(9, 60).unwrap()[0]), (255, 0), "and nothing else");
    }
}
