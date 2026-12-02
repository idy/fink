//! Pieces every screen shares: button badges that follow the Launcher's A/B
//! swap, the hint bar along the bottom, a top bar with a title and captions
//! set over the drawing.

use crate::gfx::*;
use crate::i18n::{tr, Lang, T};
use crate::text::{Align, Fonts, BODY, SMALL};
use raylib_sys::Color;

pub struct Ctx<'a> {
    pub fonts: &'a Fonts,
    pub lang: Lang,
    pub swap_ab: bool,
}

impl Ctx<'_> {
    pub fn tr(&self, t: T) -> &'static str {
        tr(self.lang, t)
    }
}

/// A control as the player sees it. `A` is confirm and `B` back, drawn with
/// the physical letter after the A/B swap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Btn {
    A,
    B,
    X,
    Y,
    L,
    R,
    /// L and R together, for switching tabs.
    LR,
    Start,
    Select,
    LeftRight,
    UpDown,
    Dpad,
    Stick,
}

fn face_letter(b: Btn, swap: bool) -> &'static str {
    match (b, swap) {
        (Btn::A, false) | (Btn::B, true) => "A",
        (Btn::B, false) | (Btn::A, true) => "B",
        (Btn::X, _) => "X",
        _ => "Y",
    }
}

/// A D-pad `s` across centred on (`cx`, `cy`): the cross in a pale ink, the
/// arms that do something in ink with an arrowhead each. `lit` is up, down,
/// left, right.
fn dpad(cx: f32, cy: f32, s: f32, lit: [bool; 4]) {
    let arm = (s * 0.38).round();
    let half = s / 2.0;
    let vertical = rect(cx - arm / 2.0, cy - half, arm, s);
    let horizontal = rect(cx - half, cy - arm / 2.0, s, arm);
    let pale = mix(CARD, INK, 0.22);
    rounded(vertical, 2.5, if lit[0] || lit[1] { INK } else { pale });
    rounded(horizontal, 2.5, if lit[2] || lit[3] { INK } else { pale });
    if lit[0] || lit[1] {
        fill(rect(cx - arm / 2.0, cy - arm / 2.0, arm, arm), INK);
    }
    let tip = half - 2.0;
    let base = tip - 3.5;
    let wing = arm * 0.32;
    for (on, (dx, dy)) in lit.into_iter().zip([(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)]) {
        if on {
            triangle(
                v(cx + dx * tip, cy + dy * tip),
                v(cx + dx * base - dy * wing, cy + dy * base + dx * wing),
                v(cx + dx * base + dy * wing, cy + dy * base - dx * wing),
                CARD,
            );
        }
    }
}

/// A shoulder button seen from the front: its outer top corner rounded
/// like the shell, the others nearly square.
fn shoulder(x: f32, cy: f32, left: bool) {
    const BIG: f32 = SHOULDER_H / 2.0;
    const SMALL_R: f32 = 3.0;
    let top = cy - SHOULDER_H / 2.0;
    let corner = if left { x + BIG } else { x + SHOULDER - BIG };
    circle(corner, top + BIG, BIG, INK);
    rounded(rect(x, top + BIG, SHOULDER, SHOULDER_H - BIG), SMALL_R, INK);
    rounded(rect(if left { x + BIG } else { x }, top, SHOULDER - BIG, SHOULDER_H), SMALL_R, INK);
}

/// The height of the hint bar along the bottom.
pub const HINT_H: f32 = 36.0;
/// The diameter of a face-button badge, and the size of the D-pad and stick.
const DOT: f32 = 22.0;
/// The width and height of a shoulder-button badge.
const SHOULDER: f32 = 25.0;
const SHOULDER_H: f32 = 19.0;
/// The gap between the L and R badges.
const PAIR_GAP: f32 = 4.0;

/// Draws a badge with its left edge at `x`, centred on `cy`; returns its width.
pub fn badge(ctx: &Ctx, b: Btn, x: f32, cy: f32) -> f32 {
    let fonts = ctx.fonts;
    let r = DOT / 2.0;
    match b {
        Btn::A | Btn::B | Btn::X | Btn::Y => {
            circle(x + r, cy, r, INK);
            fonts.draw(face_letter(b, ctx.swap_ab), x + r, cy, SMALL, PAPER, Align::Center);
        }
        Btn::L | Btn::R => {
            shoulder(x, cy, b == Btn::L);
            let nudge = if b == Btn::L { 0.5 } else { -0.5 };
            fonts.draw(
                if b == Btn::L { "L" } else { "R" },
                x + SHOULDER / 2.0 + nudge,
                cy + 1.0,
                SMALL,
                PAPER,
                Align::Center,
            );
        }
        Btn::LR => {
            badge(ctx, Btn::L, x, cy);
            badge(ctx, Btn::R, x + SHOULDER + PAIR_GAP, cy);
        }
        Btn::Start | Btn::Select => {
            let w = badge_width(ctx, b);
            rounded(rect(x, cy - 10.0, w, 20.0), 10.0, INK);
            fonts.draw(pill_label(b), x + w / 2.0, cy, SMALL, PAPER, Align::Center);
        }
        Btn::LeftRight => dpad(x + r, cy, DOT, [false, false, true, true]),
        Btn::UpDown => dpad(x + r, cy, DOT, [true, true, false, false]),
        Btn::Dpad => dpad(x + r, cy, DOT, [true; 4]),
        Btn::Stick => {
            ring(x + r, cy, r - 1.0, 2.0, INK);
            circle(x + r, cy, 5.0, INK);
        }
    }
    badge_width(ctx, b)
}

pub fn badge_width(ctx: &Ctx, b: Btn) -> f32 {
    match b {
        Btn::L | Btn::R => SHOULDER,
        Btn::LR => 2.0 * SHOULDER + PAIR_GAP,
        Btn::Start | Btn::Select => ctx.fonts.width(pill_label(b), SMALL) + 18.0,
        _ => DOT,
    }
}

fn pill_label(b: Btn) -> &'static str {
    if b == Btn::Start {
        "START"
    } else {
        "SELECT"
    }
}

/// The hint bar: badges and their actions in a row across the bottom. The
/// gaps close up first when a row is long, and the labels drop to `SMALL`
/// only when it still would not fit.
pub fn hints(ctx: &Ctx, items: &[(Btn, &str)]) {
    const LABEL_GAP: f32 = 6.0;
    const MIN_GAP: f32 = 10.0;
    const GAP: f32 = 18.0;
    let top = H - HINT_H;
    let cy = top + HINT_H / 2.0;
    fill(rect(0.0, top, W, HINT_H), fade(CARD, 0.92));
    line(0.0, top, W, top, 1.0, GRID);
    let room = W - 24.0;
    let gaps = items.len().saturating_sub(1) as f32;
    let measure = |size: f32| -> Vec<f32> {
        items.iter().map(|(b, s)| badge_width(ctx, *b) + LABEL_GAP + ctx.fonts.width(s, size)).collect()
    };
    let mut size = BODY;
    let mut widths = measure(size);
    if widths.iter().sum::<f32>() + gaps * MIN_GAP > room {
        size = SMALL;
        widths = measure(size);
    }
    let content: f32 = widths.iter().sum();
    let gap = if gaps > 0.0 { ((room - content) / gaps).clamp(MIN_GAP, GAP) } else { 0.0 };
    let mut x = ((W - content - gap * gaps) / 2.0).max(12.0);
    for ((b, s), w) in items.iter().zip(widths) {
        let bw = badge(ctx, *b, x, cy);
        ctx.fonts.draw(s, x + bw + LABEL_GAP, cy, size, INK, Align::Left);
        x += w + gap;
    }
}

/// The top bar: a title on the left and an optional note on the right.
pub fn top_bar(ctx: &Ctx, title: &str, note: &str) {
    fill(rect(0.0, 0.0, W, 34.0), fade(CARD, 0.92));
    line(0.0, 34.0, W, 34.0, 1.0, GRID);
    ctx.fonts.brush(title, 16.0, 17.0, 22.0, INK, Align::Left);
    if !note.is_empty() {
        ctx.fonts.draw(note, W - 16.0, 17.0, BODY, INK_SOFT, Align::Right);
    }
}

/// Text that has to stay readable over the paper and the drawing: wrapped
/// to `max`, centred on `cx` and set on a pale pill whose bottom edge is at
/// `bottom`. The pill fades with `color`.
pub fn caption(ctx: &Ctx, text: &str, cx: f32, bottom: f32, max: f32, color: Color) {
    const PAD_X: f32 = 12.0;
    const PAD_Y: f32 = 5.0;
    let lead = Fonts::lead(BODY);
    let lines = ctx.fonts.lines(text, BODY, max - 2.0 * PAD_X);
    let w = lines.iter().map(|l| ctx.fonts.width(l, BODY)).fold(0.0, f32::max) + 2.0 * PAD_X;
    let h = lines.len() as f32 * lead + 2.0 * PAD_Y;
    let r = rect(cx - w / 2.0, bottom - h, w, h);
    let alpha = color.a as f32 / 255.0;
    rounded(r, (lead + 2.0 * PAD_Y) / 2.0, fade(CARD, 0.95 * alpha));
    rounded_outline(r, (lead + 2.0 * PAD_Y) / 2.0, 1.0, fade(GRID, alpha));
    for (i, l) in lines.iter().enumerate() {
        ctx.fonts.draw(l, cx, r.y + PAD_Y + (i as f32 + 0.5) * lead, BODY, color, Align::Center);
    }
}

/// A centred card over a dimmed screen; returns its rectangle.
pub fn modal(w: f32, h: f32) -> raylib_sys::Rectangle {
    fill(rect(0.0, 0.0, W, H), fade(INK, 0.45));
    let r = rect((W - w) / 2.0, (H - h) / 2.0, w, h);
    panel(r, ROUND_DIALOG, CARD);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swapping_a_and_b_swaps_their_letters() {
        assert_eq!(face_letter(Btn::A, false), "A");
        assert_eq!(face_letter(Btn::A, true), "B");
        assert_eq!(face_letter(Btn::B, true), "A");
        assert_eq!(face_letter(Btn::Y, true), "Y");
    }
}
