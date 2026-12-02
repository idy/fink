//! Naming a new drawing with an on-screen keyboard. The field starts with a
//! default name, selected, so the first key typed replaces it and Done
//! keeps it.

use crate::gfx::*;
use crate::i18n::T;
use crate::input::Input;
use crate::share::NAME_MAX;
use crate::text::{Align, BODY, KEY, SMALL};
use crate::ui::{self, Btn, Ctx};

const ROWS: [&str; 4] = ["1234567890", "QWERTYUIOP", "ASDFGHJKL-", "ZXCVBNM.'!"];
const SPECIAL: [T; 4] = [T::Shift, T::Space, T::Erase, T::Done];
const KEY_W: f32 = 52.0;
const KEY_H: f32 = 38.0;
const KEY_GAP: f32 = 6.0;
const KEYS_Y: f32 = 214.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    None,
    Done(String),
}

pub struct Namer {
    pub text: String,
    default: String,
    /// The default is still selected and the next key replaces it.
    fresh: bool,
    pub row: usize,
    pub col: usize,
    lower: bool,
    /// The outline in series units, for the preview.
    pub preview: Vec<(f32, f32)>,
    time: f32,
}

impl Namer {
    pub fn new(default: String, preview: Vec<(f32, f32)>) -> Namer {
        Namer { text: default.clone(), default, fresh: true, row: 1, col: 0, lower: false, preview, time: 0.0 }
    }

    fn width(row: usize) -> usize {
        if row < ROWS.len() {
            10
        } else {
            SPECIAL.len()
        }
    }

    fn key(&self, row: usize, col: usize) -> Option<char> {
        let c = ROWS.get(row)?.chars().nth(col)?;
        Some(if self.lower { c.to_ascii_lowercase() } else { c })
    }

    fn take_fresh(&mut self) {
        if self.fresh {
            self.text.clear();
            self.fresh = false;
        }
    }

    fn type_char(&mut self, c: char) {
        self.take_fresh();
        if self.text.chars().count() < NAME_MAX {
            self.text.push(c);
        }
    }

    fn erase(&mut self) {
        if self.fresh {
            self.take_fresh();
        } else {
            self.text.pop();
        }
    }

    fn done(&self) -> Action {
        let name = self.text.trim();
        Action::Done(if name.is_empty() { self.default.clone() } else { name.to_string() })
    }

    /// The key column under `col` of `from` when moving to row `to`.
    fn column(from: usize, to: usize, col: usize) -> usize {
        let (wf, wt) = (Self::width(from), Self::width(to));
        if wf == wt {
            col
        } else {
            ((col as f32 + 0.5) * wt as f32 / wf as f32) as usize
        }
    }

    pub fn update(&mut self, i: &Input, dt: f32) -> Action {
        self.time += dt;
        let rows = ROWS.len() + 1;
        if i.up || i.down {
            let to = if i.up { (self.row + rows - 1) % rows } else { (self.row + 1) % rows };
            self.col = Self::column(self.row, to, self.col).min(Self::width(to) - 1);
            self.row = to;
        }
        let w = Self::width(self.row);
        if i.left {
            self.col = (self.col + w - 1) % w;
        }
        if i.right {
            self.col = (self.col + 1) % w;
        }
        if i.b {
            self.erase();
        }
        if i.start {
            return self.done();
        }
        if i.a {
            if let Some(c) = self.key(self.row, self.col) {
                self.type_char(c);
            } else {
                match SPECIAL[self.col] {
                    T::Shift => self.lower = !self.lower,
                    T::Space => self.type_char(' '),
                    T::Erase => self.erase(),
                    _ => return self.done(),
                }
            }
        }
        Action::None
    }

    pub fn draw(&self, ctx: &Ctx) {
        fill(rect(0.0, 0.0, W, H), PAPER);
        ui::top_bar(ctx, ctx.tr(T::NameTitle), "");
        let card = rect(24.0, 48.0, 592.0, 150.0);
        panel(card, ROUND_CARD, CARD);
        let (px, py) = (card.x + 76.0, card.y + 75.0);
        let pts: Vec<_> = self.preview.iter().map(|p| v(px + p.0 * 0.6, py - p.1 * 0.6)).collect();
        polygon(&pts, 2.0, VERMILION);
        let field = rect(card.x + 160.0, card.y + 45.0, 410.0, 60.0);
        rounded(field, 12.0, PAPER);
        rounded_outline(field, 12.0, 2.0, if self.fresh { GOLD } else { INK });
        let shown = if self.text.is_empty() { " " } else { self.text.as_str() };
        let tw = ctx.fonts.brush_width(shown, 30.0);
        let (tx, ty) = (field.x + 16.0, field.y + field.height / 2.0);
        if self.fresh && !self.text.is_empty() {
            rounded(rect(tx - 4.0, ty - 18.0, tw + 8.0, 36.0), 4.0, fade(GOLD, 0.25));
        }
        ctx.fonts.brush(&self.text, tx, ty, 30.0, INK, Align::Left);
        if !self.fresh && (self.time * 2.0) as i32 % 2 == 0 {
            let cx = tx + if self.text.is_empty() { 0.0 } else { tw } + 2.0;
            line(cx, ty - 16.0, cx, ty + 16.0, 2.0, VERMILION);
        }
        let count = format!("{}/{NAME_MAX}", self.text.chars().count());
        ctx.fonts.draw(
            &count,
            field.x + field.width - 10.0,
            field.y + field.height + 16.0,
            SMALL,
            INK_SOFT,
            Align::Right,
        );

        let x0 = (W - (10.0 * KEY_W + 9.0 * KEY_GAP)) / 2.0;
        for row in 0..=ROWS.len() {
            let y = KEYS_Y + row as f32 * (KEY_H + KEY_GAP);
            let n = Self::width(row);
            let kw = (10.0 * KEY_W + 9.0 * KEY_GAP - (n - 1) as f32 * KEY_GAP) / n as f32;
            for col in 0..n {
                let r = rect(x0 + col as f32 * (kw + KEY_GAP), y, kw, KEY_H);
                let on = row == self.row && col == self.col;
                let special = row == ROWS.len();
                let bg = if on {
                    INK
                } else if special {
                    mix(CARD, GRID, 0.6)
                } else {
                    CARD
                };
                panel(r, 9.0, bg);
                let fg = if on { PAPER } else { INK };
                let (cx, cy) = (r.x + r.width / 2.0, r.y + r.height / 2.0);
                if let Some(c) = self.key(row, col) {
                    ctx.fonts.draw(&c.to_string(), cx, cy, KEY, fg, Align::Center);
                } else if let Some(&special_key) = SPECIAL.get(col) {
                    let mut label = ctx.tr(special_key).to_string();
                    if special_key == T::Shift {
                        label = format!("{label} {}", if self.lower { "a" } else { "A" });
                    }
                    ctx.fonts.draw(&label, cx, cy, BODY, fg, Align::Center);
                }
            }
        }
        ui::hints(
            ctx,
            &[
                (Btn::Dpad, ctx.tr(T::Choose)),
                (Btn::A, ctx.tr(T::Type)),
                (Btn::B, ctx.tr(T::Erase)),
                (Btn::Start, ctx.tr(T::Done)),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tap(n: &mut Namer, f: impl Fn(&mut Input)) -> Action {
        let mut i = Input::default();
        f(&mut i);
        n.update(&i, 0.016)
    }

    #[test]
    fn the_default_name_is_replaced_by_typing_and_kept_by_done() {
        let mut n = Namer::new("Sketch 3".into(), Vec::new());
        assert_eq!(tap(&mut n, |i| i.start = true), Action::Done("Sketch 3".into()));
        // Row 1 is QWERTY: type "Q", then "W" in lower case.
        tap(&mut n, |i| i.a = true);
        assert_eq!(n.text, "Q");
        for _ in 0..3 {
            tap(&mut n, |i| i.down = true);
        }
        assert_eq!((n.row, n.col), (4, 0), "down to the special row lands on Shift");
        tap(&mut n, |i| i.a = true);
        tap(&mut n, |i| i.up = true);
        tap(&mut n, |i| i.up = true);
        tap(&mut n, |i| i.up = true);
        tap(&mut n, |i| i.a = true);
        assert_eq!(n.text, "Qw");
        tap(&mut n, |i| i.b = true);
        assert_eq!(tap(&mut n, |i| i.start = true), Action::Done("Q".into()));
    }

    #[test]
    fn names_stop_at_the_limit_and_blank_names_fall_back() {
        let mut n = Namer::new("Sketch 1".into(), Vec::new());
        for _ in 0..30 {
            tap(&mut n, |i| i.a = true);
        }
        assert_eq!(n.text.chars().count(), NAME_MAX);
        for _ in 0..30 {
            tap(&mut n, |i| i.b = true);
        }
        assert_eq!(tap(&mut n, |i| i.start = true), Action::Done("Sketch 1".into()));
    }
}
