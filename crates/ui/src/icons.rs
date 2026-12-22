//! Icon geometry cache. The path data comes from the generated `icons_data.rs`.

use std::collections::HashMap;

use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::core::Result;
use windows_numerics::Vector2;

pub use crate::icons_data::Icon;

#[derive(Default)]
pub struct IconCache {
    map: HashMap<Icon, ID2D1PathGeometry1>,
}

impl IconCache {
    pub fn get(&mut self, factory: &ID2D1Factory1, icon: Icon) -> Result<ID2D1PathGeometry1> {
        if let Some(g) = self.map.get(&icon) {
            return Ok(g.clone());
        }
        let g = path_geometry(factory, icon.path())?;
        self.map.insert(icon, g.clone());
        Ok(g)
    }
}

/// Builds a geometry from absolute M/L/C/Z commands (the only ones the icon generator writes).
pub fn path_geometry(factory: &ID2D1Factory1, d: &str) -> Result<ID2D1PathGeometry1> {
    unsafe {
        let g = factory.CreatePathGeometry()?;
        let sink = g.Open()?;
        let mut open = false;
        for (cmd, a) in parse(d) {
            match cmd {
                'M' => {
                    if open {
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                    sink.BeginFigure(Vector2 { x: a[0], y: a[1] }, D2D1_FIGURE_BEGIN_FILLED);
                    open = true;
                }
                'L' => sink.AddLine(Vector2 { x: a[0], y: a[1] }),
                'C' => sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: Vector2 { x: a[0], y: a[1] },
                    point2: Vector2 { x: a[2], y: a[3] },
                    point3: Vector2 { x: a[4], y: a[5] },
                }),
                _ => {
                    if open {
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        open = false;
                    }
                }
            }
        }
        if open {
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        sink.Close()?;
        Ok(g)
    }
}

fn parse(d: &str) -> Vec<(char, [f32; 6])> {
    let mut out = Vec::new();
    let mut rest = d;
    while let Some(cmd) = rest.chars().next() {
        rest = &rest[1..];
        let end = rest.find(|c: char| c.is_ascii_uppercase()).unwrap_or(rest.len());
        let mut a = [0.0f32; 6];
        for (slot, n) in a.iter_mut().zip(rest[..end].split_ascii_whitespace()) {
            *slot = n.parse().unwrap_or(0.0);
        }
        out.push((cmd, a));
        rest = &rest[end..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_valid_path_data() {
        for icon in Icon::ALL {
            let p = parse(icon.path());
            assert_eq!(p.first().map(|c| c.0), Some('M'), "{icon:?} must start with a move");
            assert!(p.len() >= 2, "{icon:?} is empty");
            for (cmd, a) in p {
                assert!("MLCZ".contains(cmd), "{icon:?}: unexpected command {cmd}");
                assert!(a.iter().all(|v| (-1.0..=25.0).contains(v)), "{icon:?}: point outside the box");
            }
        }
    }
}
