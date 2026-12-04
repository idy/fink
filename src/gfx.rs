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

/// Segments per corner: keeps corners smooth on both 1024×768 and 2× windows.
fn corner_segments(radius: f32) -> i32 {
    (radius * 0.45).ceil().clamp(4.0, 8.0) as i32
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

/// A pre-baked antialiased rounded rectangle texture drawn as one quad per
/// rectangle (8 vertices for shadow + fill instead of ~100-260 from
/// `DrawRectangleRounded`).
pub struct RoundedMask {
    tex: ffi::Texture2D,
}

const MASK_SCALE: usize = 2;
const MASK_PAD: usize = 1;

fn rounded_mask_pixels(width: f32, height: f32, radius: f32) -> (i32, i32, Vec<Color>) {
    let w_px = (width * MASK_SCALE as f32).round().max(1.0) as usize;
    let h_px = (height * MASK_SCALE as f32).round().max(1.0) as usize;
    let r_px = (radius * MASK_SCALE as f32).min(w_px.min(h_px) as f32 * 0.5);
    let tw = w_px + MASK_PAD * 2;
    let th = h_px + MASK_PAD * 2;
    let hx = w_px as f32 * 0.5;
    let hy = h_px as f32 * 0.5;
    let cx = MASK_PAD as f32 + hx;
    let cy = MASK_PAD as f32 + hy;
    let ix = hx - r_px;
    let iy = hy - r_px;
    let mut pixels = vec![Color { r: 255, g: 255, b: 255, a: 0 }; tw * th];
    for py in 0..th {
        let qy = (py as f32 + 0.5 - cy).abs() - iy;
        let row = py * tw;
        for px in 0..tw {
            let qx = (px as f32 + 0.5 - cx).abs() - ix;
            let dist = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r_px;
            let cov = (0.5 - dist).clamp(0.0, 1.0);
            pixels[row + px].a = (cov * 255.0).round() as u8;
        }
    }
    (tw as i32, th as i32, pixels)
}

impl RoundedMask {
    pub fn new(width: f32, height: f32, radius: f32) -> Self {
        let (tw, th, mut pixels) = rounded_mask_pixels(width, height, radius);
        let image = ffi::Image {
            data: pixels.as_mut_ptr().cast(),
            width: tw,
            height: th,
            mipmaps: 1,
            format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
        };
        let tex = unsafe {
            let tex = ffi::LoadTextureFromImage(image);
            if tex.id != 0 {
                ffi::SetTextureFilter(tex, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            }
            tex
        };
        Self { tex }
    }

    pub fn draw(&self, r: Rectangle, c: Color) {
        if self.tex.id == 0 {
            return;
        }
        let pad = MASK_PAD as f32 / MASK_SCALE as f32;
        let src = Rectangle { x: 0.0, y: 0.0, width: self.tex.width as f32, height: self.tex.height as f32 };
        let dst = Rectangle { x: r.x - pad, y: r.y - pad, width: r.width + 2.0 * pad, height: r.height + 2.0 * pad };
        unsafe { ffi::DrawTexturePro(self.tex, src, dst, v(0.0, 0.0), 0.0, c) };
    }

    pub fn panel(&self, r: Rectangle, c: Color) {
        self.draw(rect(r.x, r.y + 3.0, r.width, r.height), fade(INK, 0.10));
        self.draw(r, c);
    }
}

impl Drop for RoundedMask {
    fn drop(&mut self) {
        if self.tex.id != 0 {
            unsafe { ffi::UnloadTexture(self.tex) };
        }
    }
}

/// A QR code rasterized once into a point-filtered texture so drawing it takes
/// one quad (4 vertices) instead of one rectangle per dark module (~1,500+ quads).
pub struct QrTexture {
    tex: ffi::Texture2D,
}

impl QrTexture {
    pub fn new(size: i32, module: impl Fn(i32, i32) -> bool) -> Self {
        let side = size.max(1) as usize;
        let mut pixels = vec![Color { r: 0, g: 0, b: 0, a: 0 }; side * side];
        for y in 0..size {
            let row = y as usize * side;
            for x in 0..size {
                if module(x, y) {
                    pixels[row + x as usize] = INK;
                }
            }
        }
        let image = ffi::Image {
            data: pixels.as_mut_ptr().cast(),
            width: size,
            height: size,
            mipmaps: 1,
            format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
        };
        let tex = unsafe {
            let tex = ffi::LoadTextureFromImage(image);
            if tex.id != 0 {
                ffi::SetTextureFilter(tex, ffi::TextureFilter::TEXTURE_FILTER_POINT as i32);
            }
            tex
        };
        Self { tex }
    }

    pub fn draw(&self, r: Rectangle) {
        if self.tex.id == 0 {
            return;
        }
        let src = Rectangle { x: 0.0, y: 0.0, width: self.tex.width as f32, height: self.tex.height as f32 };
        unsafe { ffi::DrawTexturePro(self.tex, src, r, v(0.0, 0.0), 0.0, WHITE) };
    }
}

impl Drop for QrTexture {
    fn drop(&mut self) {
        if self.tex.id != 0 {
            unsafe { ffi::UnloadTexture(self.tex) };
        }
    }
}

/// Batched antialiased SDF ring renderer: draws any number of rings of one
/// stroke width in a single draw call (4 vertices per ring instead of dozens
/// of segments from `DrawRing`), with automatic fallback to `ring()` on older
/// OpenGL versions.
pub struct RingRenderer {
    shader: Option<(ffi::Shader, i32)>,
}

const RING_FS_330: &std::ffi::CStr = c"#version 330
in vec2 fragTexCoord;
in vec4 fragColor;
uniform float halfWidthPx;
out vec4 finalColor;
void main() {
    float invR = length(vec2(dFdx(fragTexCoord.x), dFdy(fragTexCoord.x)));
    float rPx = 1.0 / max(invR, 1e-6);
    float distPx = abs(length(fragTexCoord) - 1.0) * rPx;
    float cov = clamp(halfWidthPx + 0.5 - distPx, 0.0, 1.0);
    if (cov <= 0.0) discard;
    finalColor = vec4(fragColor.rgb, fragColor.a * cov);
}
";

const RING_FS_ES300: &std::ffi::CStr = c"#version 300 es
precision highp float;
in vec2 fragTexCoord;
in vec4 fragColor;
uniform float halfWidthPx;
out vec4 finalColor;
void main() {
    float invR = length(vec2(dFdx(fragTexCoord.x), dFdy(fragTexCoord.x)));
    float rPx = 1.0 / max(invR, 1e-6);
    float distPx = abs(length(fragTexCoord) - 1.0) * rPx;
    float cov = clamp(halfWidthPx + 0.5 - distPx, 0.0, 1.0);
    if (cov <= 0.0) discard;
    finalColor = vec4(fragColor.rgb, fragColor.a * cov);
}
";

impl RingRenderer {
    pub fn new() -> Self {
        let fs = match unsafe { ffi::rlGetVersion() } as u32 {
            v if v == ffi::rlGlVersion::RL_OPENGL_33 as u32 || v == ffi::rlGlVersion::RL_OPENGL_43 as u32 => {
                Some(RING_FS_330)
            }
            v if v == ffi::rlGlVersion::RL_OPENGL_ES_30 as u32 => Some(RING_FS_ES300),
            _ => None,
        };
        let shader = fs.and_then(|src| unsafe {
            let s = ffi::LoadShaderFromMemory(std::ptr::null(), src.as_ptr());
            let default_id = ffi::rlGetShaderIdDefault();
            if s.id == 0 || s.id == default_id {
                return None;
            }
            let loc = ffi::GetShaderLocation(s, c"halfWidthPx".as_ptr());
            if loc < 0 {
                ffi::UnloadShader(s);
                return None;
            }
            Some((s, loc))
        });
        Self { shader }
    }

    /// Draws `(x, y, radius, color)` rings with stroke width `thick`.
    pub fn draw(&self, rings: &[(f32, f32, f32, Color)], thick: f32) {
        if rings.is_empty() || thick <= 0.0 {
            return;
        }
        let Some((shader, loc)) = self.shader else {
            for &(x, y, r, c) in rings {
                ring(x, y, r, thick, c);
            }
            return;
        };
        let zoom = unsafe { (ffi::GetRenderWidth() as f32 / W).min(ffi::GetRenderHeight() as f32 / H) }.max(0.25);
        let half_px = 0.5 * thick * zoom;
        let pad = thick * 0.5 + (1.5 / zoom).max(1.5);
        unsafe {
            ffi::BeginShaderMode(shader);
            ffi::SetShaderValue(
                shader,
                loc,
                (&half_px as *const f32).cast(),
                ffi::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
            );
            ffi::rlSetTexture(ffi::rlGetTextureIdDefault());
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlNormal3f(0.0, 0.0, 1.0);
            for &(x, y, r, c) in rings {
                if r <= 0.0 || c.a == 0 {
                    continue;
                }
                let e = r + pad;
                let u = e / r;
                ffi::rlColor4ub(c.r, c.g, c.b, c.a);
                ffi::rlTexCoord2f(-u, -u);
                ffi::rlVertex2f(x - e, y - e);
                ffi::rlTexCoord2f(-u, u);
                ffi::rlVertex2f(x - e, y + e);
                ffi::rlTexCoord2f(u, u);
                ffi::rlVertex2f(x + e, y + e);
                ffi::rlTexCoord2f(u, -u);
                ffi::rlVertex2f(x + e, y - e);
            }
            ffi::rlEnd();
            ffi::rlSetTexture(0);
            ffi::EndShaderMode();
        }
    }
}

impl Drop for RingRenderer {
    fn drop(&mut self) {
        if let Some((shader, _)) = self.shader {
            unsafe { ffi::UnloadShader(shader) };
        }
    }
}

fn circle_segments(r: f32) -> i32 {
    (r * 0.7).clamp(16.0, 32.0) as i32
}

fn ring_segments(r: f32) -> i32 {
    (r * 0.85).clamp(24.0, 72.0) as i32
}

pub fn circle(x: f32, y: f32, r: f32, c: Color) {
    unsafe { ffi::DrawCircleSector(v(x, y), r, 0.0, 360.0, circle_segments(r), c) };
}

/// A filled triangle; the corners may come in either order.
pub fn triangle(a: Vector2, b: Vector2, c: Vector2, color: Color) {
    let turn = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let (b, c) = if turn > 0.0 { (c, b) } else { (b, c) };
    unsafe { ffi::DrawTriangle(a, b, c, color) };
}

pub fn ring(x: f32, y: f32, r: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawRing(v(x, y), (r - thick / 2.0).max(0.0), r + thick / 2.0, 0.0, 360.0, ring_segments(r), c) };
}

pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, c: Color) {
    let (dx, dy) = (x2 - x1, y2 - y1);
    let len = dx.hypot(dy);
    if len <= 1e-4 || thick <= 0.0 || c.a == 0 {
        return;
    }
    let scale = thick * 0.5 / len;
    let (nx, ny) = (-dy * scale, dx * scale);
    unsafe {
        ffi::rlSetTexture(ffi::rlGetTextureIdDefault());
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(0.0, 0.0);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        ffi::rlVertex2f(x1 - nx, y1 - ny);
        ffi::rlVertex2f(x1 + nx, y1 + ny);
        ffi::rlVertex2f(x2 + nx, y2 + ny);
        ffi::rlVertex2f(x2 - nx, y2 - ny);
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    }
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

fn seg_normal(a: Vector2, b: Vector2) -> Option<(f32, f32)> {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = dx.hypot(dy);
    (len > 1e-4).then(|| (-dy / len, dx / len))
}

fn miter_offset(n0: (f32, f32), n1: (f32, f32), half: f32) -> (f32, f32) {
    let mx = n0.0 + n1.0;
    let my = n0.1 + n1.1;
    let len = mx.hypot(my);
    if len > 1e-4 {
        let (ux, uy) = (mx / len, my / len);
        let cos = (ux * n1.0 + uy * n1.1).max(0.4);
        let scale = half / cos;
        (ux * scale, uy * scale)
    } else {
        (n1.0 * half, n1.1 * half)
    }
}

/// Emits a mitered polyline directly into rlgl's `RL_QUADS` batch (4 vertices
/// per segment instead of `DrawSplineLinear`'s 6 `RL_TRIANGLES` vertices, with
/// clamped miters and no mode switch from other quad primitives).
fn stroke_quads(points: &[Vector2], thick: f32, c: Color, closed: bool) {
    if points.len() < 2 || thick <= 0.0 || c.a == 0 {
        return;
    }
    let mut clean: Vec<Vector2> = Vec::with_capacity(points.len());
    for &p in points {
        if clean.last().is_none_or(|prev| (p.x - prev.x).hypot(p.y - prev.y) > 1e-4) {
            clean.push(p);
        }
    }
    if closed
        && clean.len() > 2
        && (clean[0].x - clean[clean.len() - 1].x).hypot(clean[0].y - clean[clean.len() - 1].y) <= 1e-4
    {
        clean.pop();
    }
    let n = clean.len();
    if n < 2 {
        return;
    }
    let segs = if closed { n } else { n - 1 };
    let half = thick * 0.5;
    let first_n = seg_normal(clean[0], clean[1]).unwrap_or((0.0, 1.0));
    let mut prev_n = first_n;
    let mut prev_r = if closed {
        let last_n = seg_normal(clean[n - 1], clean[0]).unwrap_or(first_n);
        miter_offset(last_n, first_n, half)
    } else {
        (first_n.0 * half, first_n.1 * half)
    };
    unsafe {
        ffi::rlSetTexture(ffi::rlGetTextureIdDefault());
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(0.0, 0.0);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        for i in 0..segs {
            let a = clean[i];
            let b = clean[(i + 1) % n];
            let next_n = if i + 1 < segs {
                seg_normal(b, clean[(i + 2) % n]).unwrap_or(prev_n)
            } else if closed {
                first_n
            } else {
                prev_n
            };
            let next_r = if i + 1 < segs || closed {
                miter_offset(prev_n, next_n, half)
            } else {
                (prev_n.0 * half, prev_n.1 * half)
            };
            ffi::rlCheckRenderBatchLimit(4);
            ffi::rlVertex2f(a.x - prev_r.0, a.y - prev_r.1);
            ffi::rlVertex2f(a.x + prev_r.0, a.y + prev_r.1);
            ffi::rlVertex2f(b.x + next_r.0, b.y + next_r.1);
            ffi::rlVertex2f(b.x - next_r.0, b.y - next_r.1);
            prev_n = next_n;
            prev_r = next_r;
        }
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    }
}

/// A thick open polyline with joined corners.
pub fn polyline(points: &[Vector2], thick: f32, c: Color) {
    stroke_quads(points, thick, c, false);
}

/// A thick closed polyline.
pub fn polygon(points: &[Vector2], thick: f32, c: Color) {
    stroke_quads(points, thick, c, true);
}

/// Faint squared paper over `r`, the lines `step` apart.
pub fn graph_paper(r: Rectangle, step: f32, c: Color) {
    if step <= 0.0 || c.a == 0 {
        return;
    }
    unsafe {
        ffi::rlSetTexture(ffi::rlGetTextureIdDefault());
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(0.0, 0.0);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        let mut x = r.x + (r.width % step) / 2.0;
        let (y0, y1) = (r.y, r.y + r.height);
        while x <= r.x + r.width {
            ffi::rlVertex2f(x - 0.5, y0);
            ffi::rlVertex2f(x - 0.5, y1);
            ffi::rlVertex2f(x + 0.5, y1);
            ffi::rlVertex2f(x + 0.5, y0);
            x += step;
        }
        let mut y = r.y + (r.height % step) / 2.0;
        let (x0, x1) = (r.x, r.x + r.width);
        while y <= r.y + r.height {
            ffi::rlVertex2f(x0, y - 0.5);
            ffi::rlVertex2f(x0, y + 0.5);
            ffi::rlVertex2f(x1, y + 0.5);
            ffi::rlVertex2f(x1, y - 0.5);
            y += step;
        }
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    }
}

fn point_segment_dist_sq(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-12 {
        return (p.0 - a.0).powi(2) + (p.1 - a.1).powi(2);
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len_sq).clamp(0.0, 1.0);
    let (qx, qy) = (a.0 + dx * t, a.1 + dy * t);
    (p.0 - qx).powi(2) + (p.1 - qy).powi(2)
}

fn rdp_chain(points: &[(f32, f32)], chain: &[usize], eps_sq: f32, keep: &mut [bool]) {
    if chain.len() <= 2 {
        return;
    }
    let mut stack = vec![(0usize, chain.len() - 1)];
    while let Some((lo, hi)) = stack.pop() {
        if hi <= lo + 1 {
            continue;
        }
        let a = points[chain[lo]];
        let b = points[chain[hi]];
        let (mut best, mut best_d) = (lo, -1.0f32);
        for (k, &idx) in chain.iter().enumerate().take(hi).skip(lo + 1) {
            let d = point_segment_dist_sq(points[idx], a, b);
            if d > best_d {
                best_d = d;
                best = k;
            }
        }
        if best_d > eps_sq {
            keep[chain[best]] = true;
            stack.push((lo, best));
            stack.push((best, hi));
        }
    }
}

/// Ramer-Douglas-Peucker simplification of a closed polyline, returning
/// strictly ascending kept indices starting at `0`. Preserves corners within
/// `eps` in the input's coordinate units while dropping near-collinear runs.
pub fn simplify_closed_indices(points: &[(f32, f32)], eps: f32) -> Vec<usize> {
    let n = points.len();
    if n <= 4 || eps <= 0.0 {
        return (0..n).collect();
    }
    let p0 = points[0];
    let split = (1..n)
        .max_by(|&i, &j| {
            let di = (points[i].0 - p0.0).powi(2) + (points[i].1 - p0.1).powi(2);
            let dj = (points[j].0 - p0.0).powi(2) + (points[j].1 - p0.1).powi(2);
            di.total_cmp(&dj)
        })
        .unwrap_or(n / 2);
    let mut keep = vec![false; n];
    keep[0] = true;
    keep[split] = true;
    let eps_sq = eps * eps;
    let first: Vec<usize> = (0..=split).collect();
    let mut second: Vec<usize> = (split..n).collect();
    second.push(0);
    rdp_chain(points, &first, eps_sq, &mut keep);
    rdp_chain(points, &second, eps_sq, &mut keep);
    let out: Vec<usize> = (0..n).filter(|&i| keep[i]).collect();
    if out.len() < 3 {
        return (0..n).collect();
    }
    out
}

pub fn simplify_closed(points: &[(f32, f32)], eps: f32) -> Vec<(f32, f32)> {
    simplify_closed_indices(points, eps).into_iter().map(|i| points[i]).collect()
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

    #[test]
    fn rounded_mask_has_transparent_corners_and_opaque_center() {
        let (tw, th, pixels) = rounded_mask_pixels(52.0, 38.0, 9.0);
        assert_eq!(pixels[0].a, 0);
        let center = (th as usize / 2) * tw as usize + tw as usize / 2;
        assert_eq!(pixels[center].a, 255);
    }

    #[test]
    fn miter_offset_clamps_sharp_bends() {
        let m = miter_offset((0.0, 1.0), (0.05, -0.9987), 2.0);
        let len = m.0.hypot(m.1);
        assert!(len <= 5.01, "miter length {len} should be clamped");
    }

    #[test]
    fn simplify_closed_reduces_collinear_edges_and_keeps_corners() {
        // A square sampled with 10 points per side (40 total) collapses back to its 4 corners.
        let mut sq = Vec::new();
        for i in 0..10 {
            sq.push((i as f32 * 10.0, 0.0));
        }
        for i in 0..10 {
            sq.push((100.0, i as f32 * 10.0));
        }
        for i in 0..10 {
            sq.push((100.0 - i as f32 * 10.0, 100.0));
        }
        for i in 0..10 {
            sq.push((0.0, 100.0 - i as f32 * 10.0));
        }
        let idx = simplify_closed_indices(&sq, 0.1);
        assert_eq!(idx, vec![0, 10, 20, 30]);
    }
}
