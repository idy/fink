//! A closed outline as one complex Fourier series, the point (x, y) read as
//! x + iy:
//!
//! z(t) = Σ r e^{i(k t + φ)}
//!
//! Each term is a circle of radius r turning k times per turn of t (backwards
//! when k < 0); chained tip to tail, the last tip draws the outline. Terms are
//! kept largest first, so the first n of them are the best n circles.
//!
//! The outline is resampled at constant speed, centred on its mean (so there
//! is no k = 0 term), turned y-up as in a maths textbook and scaled so its
//! farthest point is 100 from the centre. Each term is rounded to the
//! precision it is shown and shared with: r to tenths and φ to hundredths of
//! a radian, so the device, the formula and the web page draw the same curve.

use std::f32::consts::TAU;

/// The most terms a series keeps.
pub const MAX_TERMS: usize = 60;
/// The highest frequency |k| considered.
pub const MAX_FREQ: i32 = 40;
/// Points the outline is resampled to before the transform.
const SAMPLES: usize = 512;
/// Distance of the farthest point from the centre after scaling.
pub const EXTENT: f32 = 100.0;

/// One term `r e^{i(k t + φ)}`: `k` non-zero, `r` in tenths, `phase` in
/// hundredths of a radian, within -314..=314.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Term {
    pub k: i32,
    pub r: i32,
    pub phase: i32,
}

impl Term {
    pub fn new(k: i32, r: i32, phase: i32) -> Term {
        if r <= 0 {
            return Term { k, r: 0, phase: 0 };
        }
        Term { k, r, phase: phase.clamp(-314, 314) }
    }

    fn quantize(k: i32, amp: f32, phi: f32) -> Term {
        Term::new(k, (amp * 10.0).round() as i32, (phi * 100.0).round() as i32)
    }

    pub fn amp(self) -> f32 {
        self.r as f32 / 10.0
    }

    pub fn phi(self) -> f32 {
        self.phase as f32 / 100.0
    }

    /// The arm this term adds at `t`, y up.
    pub fn arm(self, t: f32) -> (f32, f32) {
        let a = self.k as f32 * t + self.phi();
        (self.amp() * a.cos(), self.amp() * a.sin())
    }
}

/// The terms, largest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Series {
    pub terms: Vec<Term>,
}

/// The closed polyline `points` resampled to `count` points evenly spaced
/// along its length, the closing edge included. None when it has no length.
fn resample(points: &[(f32, f32)], count: usize) -> Option<Vec<(f32, f32)>> {
    if points.len() < 3 {
        return None;
    }
    let edge = |i: usize| {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        (a, b, (b.0 - a.0).hypot(b.1 - a.1))
    };
    let total: f32 = (0..points.len()).map(|i| edge(i).2).sum();
    if total.is_nan() || total <= 1e-3 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    let (mut i, mut start) = (0, 0.0);
    for j in 0..count {
        let s = total * j as f32 / count as f32;
        while i < points.len() - 1 && start + edge(i).2 < s {
            start += edge(i).2;
            i += 1;
        }
        let (a, b, len) = edge(i);
        let f = if len > 0.0 { ((s - start) / len).clamp(0.0, 1.0) } else { 0.0 };
        out.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f));
    }
    Some(out)
}

/// Every non-zero term up to `MAX_FREQ`, largest first; ties go to the lower
/// frequency, then to the forward turn.
fn transform(points: &[(f32, f32)]) -> Vec<Term> {
    let m = points.len() as f64;
    let mut terms: Vec<Term> = (1..=MAX_FREQ)
        .flat_map(|k| [k, -k])
        .map(|k| {
            // c_k = (1/m) Σ z_j e^{-i k 2π j / m}
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (j, p) in points.iter().enumerate() {
                let a = -(TAU as f64) * (k as f64) * j as f64 / m;
                let (x, y) = (p.0 as f64, p.1 as f64);
                re += x * a.cos() - y * a.sin();
                im += x * a.sin() + y * a.cos();
            }
            let (re, im) = ((re / m) as f32, (im / m) as f32);
            Term::quantize(k, re.hypot(im), im.atan2(re))
        })
        .filter(|t| t.r > 0)
        .collect();
    terms.sort_by_key(|t| (-t.r, t.k.abs(), -t.k));
    terms.truncate(MAX_TERMS);
    terms
}

/// A closed outline in screen coordinates (y down) resampled at constant
/// speed, centred, turned y-up and scaled as its series is.
pub fn normalize(points: &[(f32, f32)]) -> Option<Vec<(f32, f32)>> {
    let pts = resample(points, SAMPLES)?;
    let n = pts.len() as f32;
    let cx = pts.iter().map(|p| p.0).sum::<f32>() / n;
    let cy = pts.iter().map(|p| p.1).sum::<f32>() / n;
    let far = pts.iter().map(|p| (p.0 - cx).abs().max((p.1 - cy).abs())).fold(0.0, f32::max);
    if far < 1e-3 {
        return None;
    }
    let k = EXTENT / far;
    Some(pts.iter().map(|p| ((p.0 - cx) * k, (cy - p.1) * k)).collect())
}

impl Series {
    /// The series of a closed outline given in screen coordinates (y down).
    pub fn from_outline(points: &[(f32, f32)]) -> Option<Series> {
        let terms = transform(&normalize(points)?);
        (!terms.is_empty()).then_some(Series { terms })
    }

    pub fn len(&self) -> usize {
        self.terms.len()
    }

    /// The chain's joints at `t` with the first `n` terms, y up: the centre,
    /// then each tip. The last is the point on the curve.
    pub fn joints(&self, n: usize, t: f32) -> Vec<(f32, f32)> {
        let mut p = (0.0, 0.0);
        let mut out = vec![p];
        for term in self.terms.iter().take(n) {
            let (dx, dy) = term.arm(t);
            p = (p.0 + dx, p.1 + dy);
            out.push(p);
        }
        out
    }

    /// The point at `t` with the first `n` terms, y up.
    pub fn point(&self, n: usize, t: f32) -> (f32, f32) {
        self.terms.iter().take(n).fold((0.0, 0.0), |p, term| {
            let (dx, dy) = term.arm(t);
            (p.0 + dx, p.1 + dy)
        })
    }

    /// `count` points evenly spaced in t over one turn, y up.
    pub fn samples(&self, n: usize, count: usize) -> Vec<(f32, f32)> {
        (0..count).map(|i| self.point(n, TAU * i as f32 / count as f32)).collect()
    }

    /// The series cut to its first `n` terms.
    pub fn truncated(&self, n: usize) -> Series {
        Series { terms: self.terms.iter().take(n).copied().collect() }
    }
}

/// The box the curve and its circles cover over one turn, in series units,
/// y up, for laying them out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Bounds {
    fn grow(&mut self, x: f32, y: f32, r: f32) {
        self.x0 = self.x0.min(x - r);
        self.x1 = self.x1.max(x + r);
        self.y0 = self.y0.min(y - r);
        self.y1 = self.y1.max(y + r);
    }
}

/// How far the curve and the circles of the first `n` terms reach.
pub fn bounds(series: &Series, n: usize) -> Bounds {
    let mut b = Bounds { x0: -1.0, y0: -1.0, x1: 1.0, y1: 1.0 };
    const STEPS: usize = 180;
    for i in 0..STEPS {
        let t = TAU * i as f32 / STEPS as f32;
        let joints = series.joints(n, t);
        for (j, term) in series.terms.iter().take(n).enumerate() {
            let (x, y) = joints[j];
            b.grow(x, y, term.amp());
        }
        let (x, y) = joints[joints.len() - 1];
        b.grow(x, y, 0.0);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Vec<(f32, f32)> {
        vec![(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)]
    }

    #[test]
    fn resampling_is_even_and_closes_the_loop() {
        let pts = resample(&square(), 16).unwrap();
        assert_eq!(pts.len(), 16);
        assert_eq!(pts[0], (0.0, 0.0));
        assert_eq!(pts[4], (40.0, 0.0));
        assert_eq!(pts[12], (0.0, 40.0));
        assert_eq!(pts[14], (0.0, 20.0), "the closing edge is sampled too");
        assert!(resample(&[(1.0, 1.0), (1.0, 1.0), (1.0, 1.0)], 8).is_none());
    }

    #[test]
    fn a_circle_is_one_term() {
        // Counter-clockwise on screen (y down) is clockwise in maths: k = -1.
        let circle: Vec<(f32, f32)> = (0..90)
            .map(|i| {
                let a = TAU * i as f32 / 90.0;
                (200.0 + 50.0 * a.cos(), 100.0 + 50.0 * a.sin())
            })
            .collect();
        let s = Series::from_outline(&circle).unwrap();
        assert_eq!((s.terms[0].k, s.terms[0].phase), (-1, 0), "{:?}", s.terms[0]);
        assert!((s.terms[0].amp() - 100.0).abs() < 0.5, "{:?}", s.terms[0]);
        assert!(s.terms[1..].iter().all(|t| t.r <= 2), "other terms vanish");
        let (x, y) = s.point(1, 0.0);
        assert!((x - 100.0).abs() < 0.6 && y.abs() < 0.6, "starts where the stroke started: {x} {y}");
        let (_, y) = s.point(1, TAU / 4.0);
        assert!((y + 100.0).abs() < 0.6, "then moves down the screen, which is -y: {y}");
    }

    #[test]
    fn terms_come_largest_first_and_more_follow_the_outline_closer() {
        let s = Series::from_outline(&square()).unwrap();
        assert!(s.len() <= MAX_TERMS && s.terms.windows(2).all(|w| w[0].r >= w[1].r));
        assert!(s.terms.iter().all(|t| t.k != 0 && t.k.abs() <= MAX_FREQ && t.r > 0));
        let target = resample(&square(), 256).unwrap();
        let err = |n: usize| -> f32 {
            let pts = s.samples(n, 256);
            pts.iter()
                .zip(&target)
                .map(|(p, q)| {
                    let q = ((q.0 - 20.0) * 5.0, (20.0 - q.1) * 5.0);
                    (p.0 - q.0).hypot(p.1 - q.1)
                })
                .sum::<f32>()
                / 256.0
        };
        let (e1, e5, all) = (err(1), err(5), err(s.len()));
        assert!(e1 > e5 && e5 > all, "{e1} {e5} {all}");
        assert!(all < 1.5, "{all}");
    }

    #[test]
    fn terms_round_to_their_shared_precision() {
        assert_eq!(Term::quantize(2, 61.54, 1.7349), Term { k: 2, r: 615, phase: 173 });
        assert_eq!(Term::quantize(-1, 0.04, 2.0), Term { k: -1, r: 0, phase: 0 });
        assert_eq!(Term::quantize(3, 3.0, -std::f32::consts::PI), Term { k: 3, r: 30, phase: -314 });
        assert_eq!(Term::new(1, 5, 999), Term { k: 1, r: 5, phase: 314 });
    }

    #[test]
    fn the_chain_ends_on_the_curve_inside_its_bounds() {
        let s = Series::from_outline(&square()).unwrap();
        let b = bounds(&s, 12);
        for t in [0.0, 1.0, 2.5, 4.0] {
            let (x, y) = s.point(12, t);
            let tip = *s.joints(12, t).last().unwrap();
            assert!((tip.0 - x).abs() < 1e-3 && (tip.1 - y).abs() < 1e-3);
            assert!(x > b.x0 && x < b.x1 && y > b.y0 && y < b.y1);
        }
        assert!(b.x1 >= 90.0 && b.x0 <= -90.0 && b.x1 < 200.0, "{b:?}");
    }
}
