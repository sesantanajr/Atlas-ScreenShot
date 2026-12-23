//! The logo, drawn as vectors so that it is sharp at any size and scale.

use atlas_ui::*;

/// Draws the application mark: viewfinder corners around a lens, with the golden dot of the numbered steps.
pub fn paint(p: &mut Painter<'_>, r: Rect) {
    let k = r.w.min(r.h) / 64.0;
    let at = |x: f32, y: f32| pt(r.x + x * k, r.y + y * k);
    let q = |x: f32, y: f32, w: f32, h: f32| rect(r.x + x * k, r.y + y * k, w * k, h * k);
    let body = q(0.0, 0.0, 64.0, 64.0);
    p.fill_round(
        body,
        17.0 * k,
        Fill::Linear(
            pt(0.1, 0.0),
            pt(0.9, 1.0),
            vec![(0.0, Color::rgb(0x5B8CFF)), (0.52, Color::rgb(0x4F6BF6)), (1.0, Color::rgb(0x6D3FF0))],
        ),
    );
    p.fill_round(
        body,
        17.0 * k,
        Fill::Radial(pt(0.24, 0.1), 0.75, vec![(0.0, Color::rgba(0xFFFFFF, 0.3)), (1.0, Color::rgba(0xFFFFFF, 0.0))]),
    );
    let w = 4.6 * k;
    let white = Color::WHITE;
    for (x, y, sx, sy) in
        [(15.0, 15.0, 1.0, 1.0), (49.0, 15.0, -1.0, 1.0), (15.0, 49.0, 1.0, -1.0), (49.0, 49.0, -1.0, -1.0)]
    {
        if (sx, sy) == (-1.0, 1.0) {
            continue; // the dot takes this corner
        }
        p.curve(&corner(x, y, sx, sy, &at), w, white, false);
    }
    p.stroke_ellipse(q(23.0, 23.0, 18.0, 18.0), 4.4 * k, white);
    p.fill_ellipse(q(42.4, 10.4, 11.2, 11.2), Color::rgb(0xFFC857));
}

fn corner(x: f32, y: f32, sx: f32, sy: f32, at: &dyn Fn(f32, f32) -> Point) -> Vec<Point> {
    let mut v = vec![at(x, y + 10.0 * sy), at(x, y + 7.0 * sy)];
    for i in 1..6 {
        let a = i as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
        v.push(at(x + 6.0 * sx * (1.0 - a.cos()), y + 6.0 * sy * (1.0 - a.sin())));
    }
    v.extend([at(x + 7.0 * sx, y), at(x + 10.0 * sx, y)]);
    v
}

pub fn mark<M>(size: f32) -> Node<M> {
    canvas(|p, r, _| paint(p, r)).size(size, size)
}
