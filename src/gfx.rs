//! The palette and small drawing helpers every screen shares. Everything is
//! drawn on a 640×480 canvas that `main` scales to the screen: ink on rice
//! paper, with the x chain in indigo, the y chain in jade and the traced
//! curve in vermilion.

use raylib_sys::{self as ffi, Color, Rectangle, Vector2};

pub const W: f32 = 640.0;
pub const H: f32 = 480.0;

pub const fn rgb(hex: u32) -> Color {
    Color { r: (hex >> 16) as u8, g: (hex >> 8) as u8, b: hex as u8, a: 255 }
}

pub fn fade(c: Color, alpha: f32) -> Color {
    Color { a: (c.a as f32 * alpha.clamp(0.0, 1.0)) as u8, ..c }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color { r: l(a.r, b.r), g: l(a.g, b.g), b: l(a.b, b.b), a: l(a.a, b.a) }
}

pub const PAPER: Color = rgb(0xF4EDE0);
pub const CARD: Color = rgb(0xFBF7EF);
pub const GRID: Color = rgb(0xE6DCCB);
pub const INK: Color = rgb(0x23201C);
/// Secondary text: dark enough for 5.5:1 on `CARD`, which a small handheld
/// panel seen off-axis needs.
pub const INK_SOFT: Color = rgb(0x6B6358);
pub const VERMILION: Color = rgb(0xC7402D);
pub const INDIGO: Color = rgb(0x2D5B8A);
pub const GOLD: Color = rgb(0xB8892F);
pub const WHITE: Color = rgb(0xFFFFFF);

/// Corner radii: dialogs over the screen, then cards and panels.
pub const ROUND_DIALOG: f32 = 22.0;
pub const ROUND_CARD: f32 = 16.0;

pub fn v(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rectangle {
    Rectangle { x, y, width: w, height: h }
}

fn roundness(r: &Rectangle, radius: f32) -> f32 {
    let m = r.width.min(r.height);
    if m <= 0.0 {
        0.0
    } else {
        (2.0 * radius / m).min(1.0)
    }
}

pub fn fill(r: Rectangle, c: Color) {
    unsafe { ffi::DrawRectangleRec(r, c) };
}

/// Segments per corner, enough that a corner stays round on a 2× window.
fn corner_segments(radius: f32) -> i32 {
    (radius * 0.75).ceil().clamp(6.0, 16.0) as i32
}

pub fn rounded(r: Rectangle, radius: f32, c: Color) {
    unsafe { ffi::DrawRectangleRounded(r, roundness(&r, radius), corner_segments(radius), c) };
}

pub fn rounded_outline(r: Rectangle, radius: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawRectangleRoundedLinesEx(r, roundness(&r, radius), corner_segments(radius), thick, c) };
}

/// A card with a soft shadow under it.
pub fn panel(r: Rectangle, radius: f32, c: Color) {
    rounded(rect(r.x, r.y + 3.0, r.width, r.height), radius, fade(INK, 0.10));
    rounded(r, radius, c);
}

fn segments(r: f32) -> i32 {
    (r * 1.2).clamp(28.0, 128.0) as i32
}

pub fn circle(x: f32, y: f32, r: f32, c: Color) {
    unsafe { ffi::DrawCircleSector(v(x, y), r, 0.0, 360.0, segments(r), c) };
}

/// A filled triangle; the corners may come in either order.
pub fn triangle(a: Vector2, b: Vector2, c: Vector2, color: Color) {
    let turn = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let (b, c) = if turn > 0.0 { (c, b) } else { (b, c) };
    unsafe { ffi::DrawTriangle(a, b, c, color) };
}

pub fn ring(x: f32, y: f32, r: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawRing(v(x, y), (r - thick / 2.0).max(0.0), r + thick / 2.0, 0.0, 360.0, segments(r), c) };
}

pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawLineEx(v(x1, y1), v(x2, y2), thick, c) };
}

pub fn dashed(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, dash: f32, c: Color) {
    let len = (x2 - x1).hypot(y2 - y1);
    if len <= 0.0 {
        return;
    }
    let (dx, dy) = ((x2 - x1) / len, (y2 - y1) / len);
    let mut t = 0.0;
    while t < len {
        let e = (t + dash).min(len);
        line(x1 + dx * t, y1 + dy * t, x1 + dx * e, y1 + dy * e, thick, c);
        t += dash * 2.0;
    }
}

/// A thick open polyline with joined corners.
pub fn polyline(points: &[Vector2], thick: f32, c: Color) {
    if points.len() >= 2 {
        unsafe { ffi::DrawSplineLinear(points.as_ptr(), points.len() as i32, thick, c) };
    }
}

/// A thick closed polyline.
pub fn polygon(points: &[Vector2], thick: f32, c: Color) {
    if points.len() < 2 {
        return;
    }
    let mut closed = points.to_vec();
    closed.push(points[0]);
    polyline(&closed, thick, c);
}

/// Faint squared paper over `r`, the lines `step` apart.
pub fn graph_paper(r: Rectangle, step: f32, c: Color) {
    let mut x = r.x + (r.width % step) / 2.0;
    while x <= r.x + r.width {
        line(x, r.y, x, r.y + r.height, 1.0, c);
        x += step;
    }
    let mut y = r.y + (r.height % step) / 2.0;
    while y <= r.y + r.height {
        line(r.x, y, r.x + r.width, y, 1.0, c);
        y += step;
    }
}

/// Moves `cur` towards `target` with exponential smoothing.
pub fn approach(cur: f32, target: f32, speed: f32, dt: f32) -> f32 {
    cur + (target - cur) * (1.0 - (-speed * dt).exp())
}

/// A colour for the k-th of `n` circles in a chain: the axis colour, paling
/// as the circles get smaller.
pub fn chain_color(base: Color, k: usize, n: usize) -> Color {
    let f = if n <= 1 { 0.0 } else { (k - 1) as f32 / (n - 1) as f32 };
    fade(base, 0.85 - 0.55 * f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_and_fading_interpolate_channels() {
        let c = mix(rgb(0x000000), rgb(0xFF8040), 0.5);
        assert_eq!((c.r, c.g, c.b), (128, 64, 32));
        assert_eq!(fade(WHITE, 0.5).a, 127);
        assert!(chain_color(INDIGO, 1, 10).a > chain_color(INDIGO, 10, 10).a);
    }
}
