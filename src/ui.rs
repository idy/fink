//! Pieces every screen shares: button badges that follow the Launcher's A/B
//! swap, the hint bar along the bottom and a top bar with a title.

use crate::gfx::*;
use crate::i18n::{tr, Lang, T};
use crate::text::{Align, Fonts};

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

fn dpad(x: f32, cy: f32, s: f32, lit: [bool; 4]) {
    let arm = s * 0.34;
    let c = |on: bool| if on { INK } else { fade(INK, 0.3) };
    rounded(rect(x - arm / 2.0, cy - s / 2.0, arm, s / 2.0), 1.5, c(lit[0]));
    rounded(rect(x - arm / 2.0, cy, arm, s / 2.0), 1.5, c(lit[1]));
    rounded(rect(x - s / 2.0, cy - arm / 2.0, s / 2.0, arm), 1.5, c(lit[2]));
    rounded(rect(x, cy - arm / 2.0, s / 2.0, arm), 1.5, c(lit[3]));
}

/// Draws a badge with its left edge at `x`, centred on `cy`; returns its width.
pub fn badge(ctx: &Ctx, b: Btn, x: f32, cy: f32) -> f32 {
    let fonts = ctx.fonts;
    match b {
        Btn::A | Btn::B | Btn::X | Btn::Y => {
            circle(x + 9.0, cy, 9.0, INK);
            fonts.draw(face_letter(b, ctx.swap_ab), x + 9.0, cy, 12.0, PAPER, Align::Center);
            18.0
        }
        Btn::L | Btn::R => {
            rounded(rect(x, cy - 8.0, 22.0, 16.0), 5.0, INK);
            fonts.draw(if b == Btn::L { "L" } else { "R" }, x + 11.0, cy, 12.0, PAPER, Align::Center);
            22.0
        }
        Btn::LR => {
            badge(ctx, Btn::L, x, cy);
            badge(ctx, Btn::R, x + 25.0, cy);
            47.0
        }
        Btn::Start => {
            let w = fonts.width("START", 10.0) + 12.0;
            rounded(rect(x, cy - 7.0, w, 14.0), 7.0, INK);
            fonts.draw("START", x + w / 2.0, cy, 10.0, PAPER, Align::Center);
            w
        }
        Btn::LeftRight => {
            dpad(x + 9.0, cy, 18.0, [false, false, true, true]);
            18.0
        }
        Btn::UpDown => {
            dpad(x + 9.0, cy, 18.0, [true, true, false, false]);
            18.0
        }
        Btn::Dpad => {
            dpad(x + 9.0, cy, 18.0, [true; 4]);
            18.0
        }
        Btn::Stick => {
            ring(x + 9.0, cy, 8.0, 2.0, INK);
            circle(x + 9.0, cy, 4.0, INK);
            18.0
        }
    }
}

pub fn badge_width(ctx: &Ctx, b: Btn) -> f32 {
    match b {
        Btn::L | Btn::R => 22.0,
        Btn::LR => 47.0,
        Btn::Start => ctx.fonts.width("START", 10.0) + 12.0,
        _ => 18.0,
    }
}

/// The hint bar: badges and their actions in a row across the bottom.
pub fn hints(ctx: &Ctx, items: &[(Btn, &str)]) {
    let cy = H - 15.0;
    fill(rect(0.0, H - 30.0, W, 30.0), fade(CARD, 0.92));
    line(0.0, H - 30.0, W, H - 30.0, 1.0, GRID);
    let size = 13.0;
    let widths: Vec<f32> = items.iter().map(|(b, s)| badge_width(ctx, *b) + 5.0 + ctx.fonts.width(s, size)).collect();
    let total: f32 = widths.iter().sum::<f32>() + 16.0 * (items.len().saturating_sub(1)) as f32;
    let mut x = ((W - total) / 2.0).max(10.0);
    for ((b, s), w) in items.iter().zip(widths) {
        let bw = badge(ctx, *b, x, cy);
        ctx.fonts.draw(s, x + bw + 5.0, cy, size, INK, Align::Left);
        x += w + 16.0;
    }
}

/// The top bar: a title on the left and an optional note on the right.
pub fn top_bar(ctx: &Ctx, title: &str, note: &str) {
    fill(rect(0.0, 0.0, W, 34.0), fade(CARD, 0.92));
    line(0.0, 34.0, W, 34.0, 1.0, GRID);
    ctx.fonts.brush(title, 16.0, 17.0, 22.0, INK, Align::Left);
    if !note.is_empty() {
        ctx.fonts.draw(note, W - 16.0, 17.0, 13.0, INK_SOFT, Align::Right);
    }
}

/// A centred card over a dimmed screen; returns its rectangle.
pub fn modal(w: f32, h: f32) -> raylib_sys::Rectangle {
    fill(rect(0.0, 0.0, W, H), fade(INK, 0.45));
    let r = rect((W - w) / 2.0, (H - h) / 2.0, w, h);
    panel(r, 14.0, CARD);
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
