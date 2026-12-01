//! Drawing an outline in one stroke. Confirm puts the pen down at the
//! cursor; the left stick draws, faster the further it leans, and the D-pad
//! nudges a pixel at a time (gliding slowly when held). Confirm again lifts
//! the pen, and the outline closes back to where it started. On a desktop
//! the mouse moves the pen too and a click acts as confirm.

use crate::gfx::*;
use crate::i18n::T;
use crate::input::Input;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx};

/// The drawing board on the canvas.
pub const BOARD: (f32, f32, f32, f32) = (12.0, 42.0, 616.0, 400.0);
/// Fastest pen speed with the stick fully over, in canvas pixels a second.
const STICK_SPEED: f32 = 230.0;
/// D-pad glide once held past `GLIDE_AFTER` seconds.
const GLIDE_SPEED: f32 = 45.0;
const GLIDE_AFTER: f32 = 0.3;
/// Points closer than this to the last one are not recorded.
const STEP: f32 = 1.5;
/// The shortest stroke that makes a drawing: its length and its extent.
const MIN_LENGTH: f32 = 80.0;
const MIN_EXTENT: f32 = 24.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    None,
    Back,
    Finish(Vec<(f32, f32)>),
}

pub struct Pen {
    pub cursor: (f32, f32),
    pub stroke: Vec<(f32, f32)>,
    pub down: bool,
    held: [f32; 4],
    /// Seconds left showing the "too short" note.
    warn: f32,
    time: f32,
}

impl Default for Pen {
    fn default() -> Pen {
        Pen {
            cursor: (BOARD.0 + BOARD.2 / 2.0, BOARD.1 + BOARD.3 / 2.0),
            stroke: Vec::new(),
            down: false,
            held: [0.0; 4],
            warn: 0.0,
            time: 0.0,
        }
    }
}

fn length(points: &[(f32, f32)]) -> f32 {
    points.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}

/// Whether a stroke is long and wide enough to become a drawing.
pub fn usable(points: &[(f32, f32)]) -> bool {
    if points.len() < 8 || length(points) < MIN_LENGTH {
        return false;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in points {
        (x0, y0, x1, y1) = (x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1));
    }
    (x1 - x0).max(y1 - y0) >= MIN_EXTENT && crate::fourier::Series::from_outline(points).is_some()
}

impl Pen {
    /// Moves the pen to `to`, recording the way when it is down.
    pub fn move_to(&mut self, to: (f32, f32)) {
        let (x, y, w, h) = BOARD;
        self.cursor = (to.0.clamp(x + 2.0, x + w - 2.0), to.1.clamp(y + 2.0, y + h - 2.0));
        if self.down {
            let last = *self.stroke.last().unwrap_or(&self.cursor);
            if (self.cursor.0 - last.0).hypot(self.cursor.1 - last.1) >= STEP || self.stroke.is_empty() {
                self.stroke.push(self.cursor);
            }
        }
    }

    pub fn update(&mut self, i: &Input, dt: f32) -> Action {
        self.time += dt;
        self.warn = (self.warn - dt).max(0.0);
        if i.b {
            if self.down {
                self.down = false;
                self.stroke.clear();
                return Action::None;
            }
            return Action::Back;
        }
        let (mut x, mut y) = self.cursor;
        let (sx, sy) = i.stick;
        let m = sx.hypot(sy);
        if m > 0.0 {
            let speed = STICK_SPEED * m.powf(1.6) * dt / m;
            x += sx * speed;
            y += sy * speed;
        }
        const STEPS: [(f32, f32); 4] = [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)];
        for (d, (dx, dy)) in STEPS.iter().enumerate() {
            if i.nudge[d] {
                x += dx;
                y += dy;
            }
            self.held[d] = if i.dpad[d] { self.held[d] + dt } else { 0.0 };
            if self.held[d] > GLIDE_AFTER {
                x += dx * GLIDE_SPEED * dt;
                y += dy * GLIDE_SPEED * dt;
            }
        }
        if let Some(p) = i.pointer {
            (x, y) = p;
        }
        self.move_to((x, y));
        if i.a || i.click {
            if !self.down {
                self.down = true;
                self.stroke = vec![self.cursor];
            } else if usable(&self.stroke) {
                self.down = false;
                return Action::Finish(std::mem::take(&mut self.stroke));
            } else {
                self.warn = 2.0;
            }
        }
        Action::None
    }

    pub fn draw(&self, ctx: &Ctx) {
        fill(rect(0.0, 0.0, W, H), PAPER);
        let (bx, by, bw, bh) = BOARD;
        let board = rect(bx, by, bw, bh);
        panel(board, 10.0, CARD);
        graph_paper(rect(bx + 4.0, by + 4.0, bw - 8.0, bh - 8.0), 20.0, fade(GRID, 0.8));
        let pts: Vec<_> = self.stroke.iter().map(|p| v(p.0, p.1)).collect();
        if let (Some(first), Some(last)) = (pts.first(), pts.last()) {
            if self.down {
                dashed(last.x, last.y, first.x, first.y, 1.5, 5.0, fade(VERMILION, 0.55));
                circle(first.x, first.y, 4.0, fade(VERMILION, 0.7));
            }
        }
        polyline(&pts, 3.0, INK);
        let (cx, cy) = self.cursor;
        let c = if self.down { INK } else { VERMILION };
        line(cx - 12.0, cy, cx - 5.0, cy, 1.5, c);
        line(cx + 5.0, cy, cx + 12.0, cy, 1.5, c);
        line(cx, cy - 12.0, cx, cy - 5.0, 1.5, c);
        line(cx, cy + 5.0, cx, cy + 12.0, 1.5, c);
        if self.down {
            circle(cx, cy, 3.5, INK);
        } else {
            ring(cx, cy, 5.0, 1.5, c);
        }
        let (note, color) = if self.warn > 0.0 {
            (T::TooShort, VERMILION)
        } else if self.down {
            (T::Drawing, INK_SOFT)
        } else {
            (T::DrawIntro, INK_SOFT)
        };
        ctx.fonts.draw(ctx.tr(note), W / 2.0, by + bh - 14.0, 13.0, color, Align::Center);
        ui::top_bar(ctx, ctx.tr(T::NewDrawing), "");
        let a = if self.down { T::PenUp } else { T::PenDown };
        let b = if self.down { T::Discard } else { T::Back };
        ui::hints(
            ctx,
            &[(Btn::A, ctx.tr(a)), (Btn::Stick, ctx.tr(T::Stick)), (Btn::Dpad, ctx.tr(T::Nudge)), (Btn::B, ctx.tr(b))],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(pen: &mut Pen, f: impl Fn(&mut Input)) -> Action {
        let mut i = Input::default();
        f(&mut i);
        pen.update(&i, 1.0 / 60.0)
    }

    #[test]
    fn a_stick_loop_becomes_a_closed_drawing() {
        let mut pen = Pen::default();
        assert_eq!(press(&mut pen, |i| i.a = true), Action::None);
        assert!(pen.down);
        assert_eq!(press(&mut pen, |i| i.a = true), Action::None, "a dot is too short");
        for step in 0..240 {
            let a = std::f32::consts::TAU * step as f32 / 240.0;
            press(&mut pen, |i| i.stick = (a.cos(), a.sin()));
        }
        match press(&mut pen, |i| i.a = true) {
            Action::Finish(stroke) => assert!(stroke.len() > 100 && usable(&stroke)),
            other => panic!("{other:?}"),
        }
        assert!(!pen.down && pen.stroke.is_empty());
    }

    #[test]
    fn the_dpad_nudges_one_pixel_and_b_discards_then_leaves() {
        let mut pen = Pen::default();
        let start = pen.cursor;
        press(&mut pen, |i| {
            i.nudge[3] = true;
            i.dpad[3] = true;
        });
        assert_eq!(pen.cursor, (start.0 + 1.0, start.1));
        press(&mut pen, |i| i.a = true);
        press(&mut pen, |i| i.stick = (1.0, 0.0));
        assert_eq!(press(&mut pen, |i| i.b = true), Action::None);
        assert!(!pen.down && pen.stroke.is_empty());
        assert_eq!(press(&mut pen, |i| i.b = true), Action::Back);
    }

    #[test]
    fn the_pen_stays_on_the_board() {
        let mut pen = Pen::default();
        pen.move_to((-50.0, 900.0));
        assert_eq!(pen.cursor, (BOARD.0 + 2.0, BOARD.1 + BOARD.3 - 2.0));
    }
}
