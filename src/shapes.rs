//! The built-in silhouettes: closed outlines in screen coordinates (y down)
//! on a 100×100 grid, each with the number of terms it opens with.

use crate::i18n::T;

pub struct Preset {
    pub id: &'static str,
    pub name: T,
    pub terms: usize,
    pub outline: fn() -> Vec<(f32, f32)>,
}

pub const PRESETS: &[Preset] = &[
    Preset { id: "heart", name: T::Heart, terms: 6, outline: heart },
    Preset { id: "star", name: T::Star, terms: 14, outline: star },
    Preset { id: "cat", name: T::Cat, terms: 16, outline: cat },
    Preset { id: "fish", name: T::Fish, terms: 16, outline: fish },
    Preset { id: "swallow", name: T::Swallow, terms: 24, outline: swallow },
    Preset { id: "rabbit", name: T::Rabbit, terms: 20, outline: rabbit },
    Preset { id: "note", name: T::Note, terms: 30, outline: note },
    Preset { id: "pi", name: T::Pi, terms: 30, outline: pi },
];

#[derive(Default)]
struct Path(Vec<(f32, f32)>);

impl Path {
    fn to(mut self, x: f32, y: f32) -> Path {
        self.0.push((x, y));
        self
    }

    fn through(mut self, pts: &[(f32, f32)]) -> Path {
        self.0.extend_from_slice(pts);
        self
    }

    /// Points along an ellipse turned by `tilt` degrees, from angle `a0` to
    /// `a1` in degrees (0 right, 90 down), ends included.
    #[allow(clippy::too_many_arguments)]
    fn arc(mut self, cx: f32, cy: f32, rx: f32, ry: f32, tilt: f32, a0: f32, a1: f32, steps: usize) -> Path {
        let (st, ct) = tilt.to_radians().sin_cos();
        for i in 0..=steps {
            let a = (a0 + (a1 - a0) * i as f32 / steps as f32).to_radians();
            let (ex, ey) = (rx * a.cos(), ry * a.sin());
            self.0.push((cx + ex * ct - ey * st, cy + ex * st + ey * ct));
        }
        self
    }

    /// Adds the mirror image across x = 50 of the points so far, in reverse,
    /// leaving out those on the axis: a symmetric outline from its right half.
    fn mirrored(mut self) -> Vec<(f32, f32)> {
        let back: Vec<(f32, f32)> =
            self.0.iter().rev().filter(|p| (p.0 - 50.0).abs() > 0.01).map(|p| (100.0 - p.0, p.1)).collect();
        self.0.extend(back);
        self.0
    }
}

fn heart() -> Vec<(f32, f32)> {
    (0..240)
        .map(|i| {
            let t = std::f32::consts::TAU * i as f32 / 240.0;
            let x = 16.0 * t.sin().powi(3);
            let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
            (50.0 + x * 2.8, 47.0 - y * 2.8)
        })
        .collect()
}

fn star() -> Vec<(f32, f32)> {
    (0..10)
        .map(|i| {
            let a = (-90.0 + 36.0 * i as f32).to_radians();
            let r = if i % 2 == 0 { 48.0 } else { 20.0 };
            (50.0 + r * a.cos(), 54.0 + r * a.sin())
        })
        .collect()
}

fn cat() -> Vec<(f32, f32)> {
    Path::default()
        .through(&[(17.0, 41.0), (21.0, 6.0), (42.0, 23.0), (46.0, 21.5), (50.0, 21.0), (54.0, 21.5), (58.0, 23.0)])
        .through(&[(79.0, 6.0), (83.0, 41.0)])
        .arc(50.0, 54.0, 35.0, 30.0, 0.0, -18.0, 40.0, 6)
        .through(&[(82.0, 76.0), (72.0, 76.0)])
        .arc(50.0, 54.0, 35.0, 30.0, 0.0, 62.0, 118.0, 6)
        .through(&[(28.0, 76.0), (18.0, 76.0)])
        .arc(50.0, 54.0, 35.0, 30.0, 0.0, 140.0, 198.0, 6)
        .0
}

fn fish() -> Vec<(f32, f32)> {
    Path::default()
        .arc(42.0, 52.0, 36.0, 22.0, 0.0, 180.0, 250.0, 8)
        .through(&[(34.0, 19.0), (45.0, 12.0), (56.0, 17.0)])
        .arc(42.0, 52.0, 36.0, 22.0, 0.0, 290.0, 340.0, 6)
        .through(&[(96.0, 27.0), (88.0, 52.0), (96.0, 77.0)])
        .arc(42.0, 52.0, 36.0, 22.0, 0.0, 20.0, 70.0, 6)
        .through(&[(58.0, 82.0), (50.0, 74.0)])
        .arc(42.0, 52.0, 36.0, 22.0, 0.0, 100.0, 180.0, 8)
        .0
}

fn swallow() -> Vec<(f32, f32)> {
    Path::default()
        .through(&[(50.0, 8.0), (54.0, 12.0), (56.0, 20.0), (57.0, 26.0), (70.0, 23.0), (86.0, 21.0)])
        .through(&[(99.0, 25.0), (86.0, 31.0), (72.0, 37.0), (60.0, 44.0), (56.0, 56.0), (63.0, 94.0)])
        .to(50.0, 70.0)
        .mirrored()
}

fn rabbit() -> Vec<(f32, f32)> {
    Path::default()
        .through(&[(50.0, 46.0), (56.0, 42.0), (57.0, 26.0), (59.0, 12.0)])
        .arc(65.0, 12.0, 6.5, 9.0, 0.0, 180.0, 360.0, 6)
        .through(&[(72.0, 28.0), (69.0, 44.0), (75.0, 52.0), (79.0, 62.0), (78.0, 72.0), (72.0, 81.0)])
        .through(&[(62.0, 87.0), (50.0, 89.0)])
        .mirrored()
}

fn note() -> Vec<(f32, f32)> {
    Path::default()
        .through(&[(47.0, 70.0), (47.0, 8.0), (53.0, 6.0), (58.0, 14.0), (66.0, 21.0), (75.0, 31.0)])
        .through(&[(80.0, 44.0), (78.0, 56.0), (71.0, 65.0), (74.0, 52.0), (72.0, 42.0), (66.0, 33.0)])
        .through(&[(58.0, 27.0), (53.0, 25.0), (53.0, 72.0)])
        .arc(38.0, 80.0, 16.0, 11.0, -25.0, 0.0, 300.0, 24)
        .0
}

fn pi() -> Vec<(f32, f32)> {
    Path::default()
        .through(&[(8.0, 31.0), (11.0, 23.0), (19.0, 19.0), (92.0, 19.0), (92.0, 31.0), (72.0, 31.0)])
        .through(&[(72.0, 72.0), (75.0, 80.0), (70.0, 85.0), (63.0, 82.0), (61.0, 74.0), (61.0, 31.0)])
        .through(&[(40.0, 31.0), (37.0, 58.0), (31.0, 76.0), (24.0, 85.0), (17.0, 84.0), (18.0, 77.0)])
        .through(&[(25.0, 65.0), (29.0, 31.0), (18.0, 31.0), (13.0, 36.0)])
        .0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fourier::Series;

    #[test]
    fn every_preset_is_a_usable_outline() {
        let mut ids = std::collections::BTreeSet::new();
        for p in PRESETS {
            assert!(ids.insert(p.id), "duplicate {}", p.id);
            let pts = (p.outline)();
            assert!(pts.len() >= 10, "{}", p.id);
            assert!(pts.iter().all(|q| (0.0..=100.0).contains(&q.0) && (0.0..=100.0).contains(&q.1)), "{}", p.id);
            let s = Series::from_outline(&pts).expect(p.id);
            assert!((1..=s.len()).contains(&p.terms), "{}", p.id);
        }
    }

    #[test]
    fn mirroring_keeps_axis_points_once() {
        let pts = Path::default().through(&[(50.0, 0.0), (60.0, 10.0)]).to(50.0, 20.0).mirrored();
        assert_eq!(pts, vec![(50.0, 0.0), (60.0, 10.0), (50.0, 20.0), (40.0, 10.0)]);
    }
}
