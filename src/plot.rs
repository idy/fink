//! The drawing machine. One chain of circles turns from the centre, one
//! circle per term of z(t) = Σ r e^{i(kt + φ)}: each turns k times per turn
//! of t and carries the next on its rim, and the last tip is the pen that
//! traces the curve. Select opens the formula sheet over the machine: the
//! series written out full screen as one sum, with the same terms the
//! circles use, following the newest term as terms are added or taken away.

use crate::fourier::{self, Bounds, Series};
use crate::gfx::*;
use crate::i18n::{fill as tfill, T};
use crate::input::Input;
use crate::share;
use crate::text::{Align, BODY, KEY, SMALL};
use crate::ui::{self, Btn, Ctx};
use std::cell::{Cell, RefCell};
use std::f32::consts::TAU;

/// Turns per second at each speed.
pub const SPEEDS: [f32; 4] = [1.0 / 16.0, 1.0 / 10.0, 1.0 / 6.0, 1.0 / 3.5];
const DEFAULT_SPEED: usize = 1;
/// Base samples before RDP simplification keeps sharp bends and drops collinear runs.
const CURVE_POINTS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

/// Where the machine draws: the whole screen between the bars.
pub const AREA: Area = Area { x0: 8.0, y0: 40.0, x1: 632.0, y1: 440.0 };
/// The formula sheet: `z(t) =` and the terms after it written as one sum
/// that wraps like text, scrolling by rows.
const SHEET: (f32, f32, f32, f32) = (8.0, 42.0, 624.0, 394.0);
const SHEET_PAD: f32 = 14.0;
const ROW_H: f32 = 34.0;
/// The space before a `+`, and after it.
const TERM_GAP: f32 = 7.0;
const SIGN_GAP: f32 = 6.0;
const PAD: f32 = 6.0;

/// Pixels per series unit and where the centre of the chain sits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub s: f32,
    pub cx: f32,
    pub cy: f32,
}

/// The largest layout that keeps the curve and every circle in `a`.
pub fn layout(b: &Bounds, a: Area) -> Layout {
    let w = a.x1 - a.x0 - 2.0 * PAD;
    let h = a.y1 - a.y0 - 2.0 * PAD;
    let s = (w / (b.x1 - b.x0)).min(h / (b.y1 - b.y0));
    let cx = (a.x0 + a.x1) / 2.0 - (b.x0 + b.x1) / 2.0 * s;
    let cy = (a.y0 + a.y1) / 2.0 + (b.y0 + b.y1) / 2.0 * s;
    Layout { s, cx, cy }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Preset(usize),
    Drawing(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Back,
    Share,
}

/// One term of the formula sheet: its sign, the coefficient on the
/// baseline, then the exponent of e set above it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub sign: &'static str,
    pub coef: String,
    pub exp: String,
    /// The term's place in the series, 0 when the series is empty.
    pub index: usize,
}

pub struct Plot {
    pub source: Source,
    pub name: String,
    pub series: Series,
    /// The original outline in series units, y up.
    pub outline: Vec<(f32, f32)>,
    pub n: usize,
    pub t: f32,
    /// Whether the pen has gone round once, so the whole curve shows.
    pub looped: bool,
    pub paused: bool,
    pub speed: usize,
    pub show_outline: bool,
    /// Whether the formula sheet is open.
    pub formula: bool,
    /// The formula sheet's first visible row as the buttons left it, or
    /// `None` to keep the newest term in view.
    pub scroll: Option<usize>,
    /// The sheet's rows and first visible row when it was last drawn; the
    /// rows depend on the fonts, which only drawing has.
    sheet: Cell<(usize, usize)>,
    /// RDP-simplified curve points paired with their parametric fraction in `[0, 1)`.
    curve: Vec<((f32, f32), f32)>,
    rings: RefCell<Option<RingRenderer>>,
    target: Layout,
    view: Layout,
    pub time: f32,
}

impl Plot {
    pub fn new(source: Source, name: String, series: Series, outline: Vec<(f32, f32)>, n: usize) -> Plot {
        let n = n.clamp(1, series.len().max(1));
        let target = layout(&fourier::bounds(&series, n), AREA);
        let outline = simplify_closed(&outline, 0.16);
        let mut p = Plot {
            source,
            name,
            series,
            outline,
            n,
            t: 0.0,
            looped: false,
            paused: false,
            speed: DEFAULT_SPEED,
            show_outline: false,
            formula: false,
            scroll: Some(0),
            sheet: Cell::new((0, 0)),
            curve: Vec::new(),
            rings: RefCell::new(None),
            target,
            view: target,
            time: 0.0,
        };
        p.set_terms(n);
        p
    }

    pub fn set_terms(&mut self, n: usize) {
        self.n = n.clamp(1, self.series.len().max(1));
        self.target = layout(&fourier::bounds(&self.series, self.n), AREA);
        let raw = self.series.samples(self.n, CURVE_POINTS);
        let eps = (0.20 / self.target.s.max(0.5)).max(0.12);
        self.curve =
            simplify_closed_indices(&raw, eps).into_iter().map(|i| (raw[i], i as f32 / CURVE_POINTS as f32)).collect();
    }

    /// Moves the pen without drawing, for captures.
    pub fn settle(&mut self) {
        self.view = self.target;
    }

    pub fn update(&mut self, i: &Input, dt: f32) -> Action {
        self.time += dt;
        if i.b {
            if !self.formula {
                return Action::Back;
            }
            self.formula = false;
        } else if i.select {
            self.formula = !self.formula;
        }
        if i.y {
            return Action::Share;
        }
        let terms = self.n;
        if i.right && self.n < self.series.len() {
            self.set_terms(self.n + 1);
        }
        if i.left && self.n > 1 {
            self.set_terms(self.n - 1);
        }
        if self.n != terms {
            self.scroll = None;
        }
        if self.formula {
            if i.down || i.up {
                let (rows, top) = self.sheet.get();
                let last = rows.saturating_sub(visible_rows());
                self.scroll = Some(if i.down { (top + 2).min(last) } else { top.saturating_sub(2) });
            }
        } else {
            if i.a {
                self.paused = !self.paused;
            }
            if i.x {
                self.show_outline = !self.show_outline;
            }
            if i.r && self.speed + 1 < SPEEDS.len() {
                self.speed += 1;
            }
            if i.l && self.speed > 0 {
                self.speed -= 1;
            }
        }
        if !self.paused {
            self.t += TAU * SPEEDS[self.speed] * dt;
            if self.t >= TAU {
                self.t -= TAU;
                self.looped = true;
            }
        }
        let a = |cur: f32, to: f32| approach(cur, to, 9.0, dt);
        let (v, t) = (self.view, self.target);
        self.view = Layout { s: a(v.s, t.s), cx: a(v.cx, t.cx), cy: a(v.cy, t.cy) };
        Action::None
    }

    /// The formula sheet's terms, below its `z(t) =` heading. Exponents are
    /// set without spaces, as in a typeset superscript.
    pub fn lines(&self) -> Vec<Line> {
        let body = share::terms_text(&self.series.terms[..self.n.min(self.series.len())], "−");
        if body.is_empty() {
            return vec![Line { sign: "", coef: "0".into(), exp: String::new(), index: 0 }];
        }
        body.into_iter()
            .enumerate()
            .map(|(j, term)| Line {
                sign: if j == 0 { "" } else { "+" },
                coef: term.coef,
                exp: term.exp.replace(' ', ""),
                index: term.index,
            })
            .collect()
    }

    /// The first row to show of a sheet `rows` tall, remembered for the
    /// buttons: the newest term's row, which is the last, while following
    /// it, else the row asked for as far as it goes.
    fn place(&self, rows: usize) -> usize {
        let last = rows.saturating_sub(visible_rows());
        let top = self.scroll.map_or(last, |s| s.min(last));
        self.sheet.set((rows, top));
        top
    }

    pub fn draw(&self, ctx: &Ctx) {
        fill(rect(0.0, 0.0, W, H), PAPER);
        let speed = format!("{} ×{}", ctx.tr(T::Speed), self.speed + 1);
        let note = format!("{}  ·  {speed}", tfill(ctx.lang, T::TermsShort, self.n));
        if self.formula {
            self.draw_sheet(ctx);
            ui::top_bar(ctx, &self.name, &note);
            let mut hints = vec![(Btn::LeftRight, ctx.tr(T::Terms))];
            if self.sheet.get().0 > visible_rows() {
                hints.push((Btn::UpDown, ctx.tr(T::Scroll)));
            }
            hints.extend([(Btn::Y, ctx.tr(T::Share)), (Btn::B, ctx.tr(T::Back))]);
            ui::hints(ctx, &hints);
            return;
        }
        let pen = self.draw_machine();
        let label = "z(t)";
        let w = ctx.fonts.width(label, SMALL) + 12.0;
        let x = (pen.0 + 16.0 + w / 2.0).min(AREA.x1 - w / 2.0);
        let y = (pen.1 - 18.0).max(AREA.y0 + 10.0);
        rounded(rect(x - w / 2.0, y - 10.0, w, 20.0), 10.0, fade(CARD, 0.92));
        ctx.fonts.draw(label, x, y, SMALL, VERMILION, Align::Center);
        if self.time < 4.0 {
            let a = (4.0 - self.time).min(1.0);
            let cx = (AREA.x0 + AREA.x1) / 2.0;
            ui::caption(ctx, ctx.tr(T::Chain), cx, AREA.y1 - 4.0, AREA.x1 - AREA.x0 - 24.0, fade(INDIGO, a));
        }
        ui::top_bar(ctx, &self.name, &note);
        let play = if self.paused { T::Play } else { T::Pause };
        let outline = ctx.tr(T::Outline);
        ui::hints(
            ctx,
            &[
                (Btn::LeftRight, ctx.tr(T::Terms)),
                (Btn::Select, ctx.tr(T::Formula)),
                (Btn::A, ctx.tr(play)),
                (Btn::LR, ctx.tr(T::Speed)),
                (Btn::X, outline),
                (Btn::Y, ctx.tr(T::Share)),
                (Btn::B, ctx.tr(T::Back)),
            ],
        );
    }

    /// The paper, curve, chain and pen; returns where the pen is.
    pub fn draw_machine(&self) -> (f32, f32) {
        let l = self.view;
        let to = |p: (f32, f32)| v(l.cx + p.0 * l.s, l.cy - p.1 * l.s);
        let curve: Vec<_> = self.curve.iter().map(|&(p, _)| to(p)).collect();
        let (mut x0, mut y0, mut x1, mut y1) = (l.cx, l.cy, l.cx, l.cy);
        for p in &curve {
            (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
        }
        let paper = rect(x0 - 10.0, y0 - 10.0, x1 - x0 + 20.0, y1 - y0 + 20.0);
        rounded(paper, 12.0, fade(CARD, 0.9));
        graph_paper(rect(paper.x + 4.0, paper.y + 4.0, paper.width - 8.0, paper.height - 8.0), 16.0, fade(GRID, 0.7));
        line(paper.x, l.cy, paper.x + paper.width, l.cy, 1.0, GRID);
        line(l.cx, paper.y, l.cx, paper.y + paper.height, 1.0, GRID);

        if self.show_outline && self.outline.len() > 2 {
            let pts: Vec<_> = self.outline.iter().map(|p| to(*p)).collect();
            polygon(&pts, 1.5, fade(INK, 0.35));
        }
        if !self.looped {
            polygon(&curve, 1.5, fade(VERMILION, 0.18));
        }

        let n = self.n.min(self.series.len());
        let joints: Vec<_> = self.series.joints(n, self.t).into_iter().map(to).collect();
        let mut ring_list = Vec::with_capacity(n);
        for (i, term) in self.series.terms[..n].iter().enumerate() {
            let r = term.amp() * l.s;
            if r >= 1.5 {
                ring_list.push((joints[i].x, joints[i].y, r, chain_color(INDIGO, i + 1, n)));
            }
        }
        {
            let mut renderer = self.rings.borrow_mut();
            let renderer = renderer.get_or_insert_with(RingRenderer::new);
            renderer.draw(&ring_list, 1.0);
        }

        let pen = joints[n];
        if self.looped {
            polygon(&curve, 2.6, VERMILION);
        } else {
            let frac = self.t / TAU;
            let mut done: Vec<_> =
                self.curve.iter().zip(&curve).take_while(|&(&(_, f), _)| f <= frac).map(|(_, &p)| p).collect();
            if done.is_empty() && !curve.is_empty() {
                done.push(curve[0]);
            }
            done.push(pen);
            polyline(&done, 2.6, VERMILION);
        }

        for (i, term) in self.series.terms[..n].iter().enumerate() {
            if term.amp() * l.s >= 0.8 {
                line(joints[i].x, joints[i].y, joints[i + 1].x, joints[i + 1].y, 1.6, fade(INDIGO, 0.9));
            }
        }
        circle(l.cx, l.cy, 2.5, INDIGO);
        ring(pen.x, pen.y, 6.0, 2.0, fade(VERMILION, 0.5));
        circle(pen.x, pen.y, 3.5, VERMILION);
        (pen.x, pen.y)
    }

    fn draw_sheet(&self, ctx: &Ctx) {
        let (x, y, w, h) = SHEET;
        panel(rect(x, y, w, h), ROUND_CARD, CARD);
        let fonts = ctx.fonts;
        let lines = self.lines();
        let left = x + 20.0;
        let head = "z(t) =";
        let indent = fonts.width(head, KEY) + TERM_GAP;
        let sign_w = fonts.width("+", KEY) + SIGN_GAP;
        let e_w = fonts.width("e", KEY);
        let term_w = |l: &Line| {
            let exp = if l.exp.is_empty() { 0.0 } else { e_w + 1.0 + fonts.width(&l.exp, BODY) };
            fonts.width(&l.coef, KEY) + exp
        };
        let widths: Vec<f32> = lines.iter().map(|l| if l.sign.is_empty() { 0.0 } else { sign_w } + term_w(l)).collect();
        let starts = wrap_terms(&widths, TERM_GAP, w - 40.0 - indent);
        let rows = starts.len();
        let shown = visible_rows();
        let top = self.place(rows);
        let row_y = |row: usize| y + SHEET_PAD + ((row - top) as f32 + 0.5) * ROW_H;
        if top == 0 {
            fonts.draw(head, left, row_y(0), KEY, INDIGO, Align::Left);
        }
        for (row, &start) in starts.iter().enumerate().skip(top).take(shown) {
            let end = starts.get(row + 1).copied().unwrap_or(lines.len());
            let cy = row_y(row);
            let mut at = left + indent;
            for (j, line) in lines.iter().enumerate().take(end).skip(start) {
                if j > start {
                    at += TERM_GAP;
                }
                let mut pen = at;
                if !line.sign.is_empty() {
                    fonts.draw(line.sign, pen, cy, KEY, INK_SOFT, Align::Left);
                    pen += sign_w;
                }
                if line.index == self.n {
                    let r = rect(pen - 5.0, cy - ROW_H / 2.0 + 2.0, term_w(line) + 10.0, ROW_H - 4.0);
                    rounded(r, 8.0, fade(VERMILION, 0.12));
                }
                fonts.draw(&line.coef, pen, cy, KEY, INK, Align::Left);
                pen += fonts.width(&line.coef, KEY);
                if !line.exp.is_empty() {
                    fonts.draw("e", pen, cy, KEY, INK, Align::Left);
                    fonts.draw(&line.exp, pen + e_w + 1.0, cy - KEY * 0.36, BODY, INDIGO, Align::Left);
                }
                at += widths[j];
            }
        }
        if rows > shown {
            let track = h - 2.0 * SHEET_PAD;
            let thumb = (track * shown as f32 / rows as f32).max(18.0);
            let span = (rows - shown) as f32;
            let at = y + SHEET_PAD + (track - thumb) * (top as f32 / span).min(1.0);
            rounded(rect(x + w - 9.0, at, 3.0, thumb), 1.5, fade(INK_SOFT, 0.5));
        }
    }
}

/// Breaks terms of these widths into rows no wider than `room`, the way a
/// long sum wraps: terms sit `gap` apart and one that would run past the
/// edge starts the next row. Returns the first term of each row.
fn wrap_terms(widths: &[f32], gap: f32, room: f32) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut x = 0.0;
    for (j, &w) in widths.iter().enumerate() {
        if starts.is_empty() || x + gap + w > room {
            starts.push(j);
            x = w;
        } else {
            x += gap + w;
        }
    }
    starts
}

fn visible_rows() -> usize {
    ((SHEET.3 - 2.0 * SHEET_PAD) / ROW_H) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::PRESETS;

    #[test]
    fn every_preset_fits_the_area_at_every_term_count() {
        for p in PRESETS {
            let s = Series::from_outline(&(p.outline)()).unwrap();
            for n in [1, 2, 5, 10, 20, 40, 60] {
                let n = n.min(s.len());
                let b = fourier::bounds(&s, n);
                let l = layout(&b, AREA);
                let id = p.id;
                assert!(l.s > 1.0, "{id} at {n}: scale {}", l.s);
                assert!(l.cx + b.x0 * l.s >= AREA.x0 - 0.5 && l.cx + b.x1 * l.s <= AREA.x1 + 0.5, "{id} {n} {l:?}");
                assert!(l.cy - b.y1 * l.s >= AREA.y0 - 0.5 && l.cy - b.y0 * l.s <= AREA.y1 + 0.5, "{id} {n} {l:?}");
            }
        }
    }

    #[test]
    fn changing_terms_updates_the_formula_and_buttons_change_terms() {
        let s = Series::from_outline(&(PRESETS[2].outline)()).unwrap();
        let mut p = Plot::new(Source::Preset(2), "Cat".into(), s, Vec::new(), 3);
        let count = |p: &Plot| p.lines().iter().filter(|l| l.index > 0).count();
        assert_eq!(count(&p), 3);
        assert_eq!(p.lines().last().unwrap().index, 3, "the newest term is last");
        let right = Input { right: true, ..Input::default() };
        for _ in 0..80 {
            p.update(&right, 0.016);
        }
        assert_eq!(p.n, p.series.len());
        assert!(count(&p) > 40, "{}", count(&p));
        assert_eq!(p.update(&Input { y: true, ..Input::default() }, 0.016), Action::Share);
        let left = Input { left: true, ..Input::default() };
        for _ in 0..80 {
            p.update(&left, 0.016);
        }
        assert_eq!(p.n, 1);
    }

    #[test]
    fn the_formula_sheet_follows_the_newest_term() {
        let s = Series::from_outline(&(PRESETS[2].outline)()).unwrap();
        let mut p = Plot::new(Source::Preset(2), "Cat".into(), s, Vec::new(), 4);
        p.update(&Input { select: true, ..Input::default() }, 0.016);
        assert_eq!(p.place(2), 0, "opens at the top");
        let rows = visible_rows() + 6;
        p.update(&Input { right: true, ..Input::default() }, 0.016);
        assert_eq!(p.place(rows), 6, "the newest term's row comes into view");
        p.update(&Input { up: true, ..Input::default() }, 0.016);
        assert_eq!(p.place(rows), 4, "scrolls back up from where it shows");
        p.update(&Input { down: true, ..Input::default() }, 0.016);
        assert_eq!(p.place(rows), 6);
        p.update(&Input { down: true, ..Input::default() }, 0.016);
        assert_eq!(p.place(rows), 6, "stops at the last row");
        p.update(&Input { left: true, ..Input::default() }, 0.016);
        assert_eq!(p.place(rows - 1), 5, "follows again after taking a term away");
        assert!(p.lines().iter().all(|l| !l.exp.contains(' ')), "exponents are set tight");
    }

    #[test]
    fn the_sum_wraps_where_a_term_would_run_past_the_edge() {
        assert_eq!(wrap_terms(&[50.0, 40.0, 40.0, 40.0, 60.0], 10.0, 100.0), vec![0, 2, 4]);
        assert_eq!(wrap_terms(&[200.0, 10.0], 10.0, 100.0), vec![0, 1], "a wide term gets a row of its own");
        assert!(wrap_terms(&[], 10.0, 100.0).is_empty());
    }

    #[test]
    fn select_opens_the_formula_sheet_and_b_or_select_closes_it() {
        let s = Series::from_outline(&(PRESETS[2].outline)()).unwrap();
        let mut p = Plot::new(Source::Preset(2), "Cat".into(), s, Vec::new(), 40);
        let select = Input { select: true, ..Input::default() };
        let b = Input { b: true, ..Input::default() };
        p.update(&Input { down: true, ..Input::default() }, 0.016);
        assert_eq!(p.scroll, Some(0), "up and down do nothing over the machine");
        p.update(&select, 0.016);
        assert!(p.formula);
        p.place(visible_rows() + 4);
        p.update(&Input { down: true, ..Input::default() }, 0.016);
        assert_eq!(p.scroll, Some(2), "scrolls the sheet");
        p.update(&Input { a: true, x: true, ..Input::default() }, 0.016);
        assert!(!p.paused && !p.show_outline, "the machine's buttons wait under the sheet");
        assert_eq!(p.update(&b, 0.016), Action::None, "B closes the sheet");
        assert!(!p.formula);
        p.update(&select, 0.016);
        p.update(&select, 0.016);
        assert!(!p.formula, "Select closes it too");
        assert_eq!(p.update(&b, 0.016), Action::Back);
    }

    #[test]
    fn the_pen_goes_round_and_then_shows_the_whole_curve() {
        let s = Series::from_outline(&(PRESETS[0].outline)()).unwrap();
        let mut p = Plot::new(Source::Preset(0), "Heart".into(), s, Vec::new(), 6);
        for _ in 0..(11.0 * 60.0) as usize {
            p.update(&Input::default(), 1.0 / 60.0);
        }
        assert!(p.looped);
        p.update(&Input { a: true, ..Input::default() }, 0.016);
        let t = p.t;
        p.update(&Input::default(), 0.5);
        assert_eq!(p.t, t, "paused");
    }
}
