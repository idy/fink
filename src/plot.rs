//! The drawing machine. One chain of circles turns from the centre, one
//! circle per term of z(t) = Σ r e^{i(kt + φ)}: each turns k times per turn
//! of t and carries the next on its rim, and the last tip is the pen that
//! traces the curve. The panel on the right spells out the series with the
//! same terms the circles use.

use crate::fourier::{self, Bounds, Series};
use crate::gfx::*;
use crate::i18n::{fill as tfill, T};
use crate::input::Input;
use crate::share;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx};
use raylib_sys::Color;
use std::f32::consts::TAU;

/// Turns per second at each speed.
pub const SPEEDS: [f32; 4] = [1.0 / 16.0, 1.0 / 10.0, 1.0 / 6.0, 1.0 / 3.5];
const DEFAULT_SPEED: usize = 1;
/// Points the curve is drawn with.
const CURVE_POINTS: usize = 360;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

/// Where the machine draws, left of the formula panel.
pub const AREA: Area = Area { x0: 8.0, y0: 40.0, x1: 458.0, y1: 444.0 };
const PANEL: (f32, f32, f32, f32) = (464.0, 42.0, 168.0, 400.0);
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

/// One line of the formula panel: the text on the baseline, then the
/// exponent set above it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub lead: String,
    pub exp: String,
    pub color: Color,
    /// The term's place in the series, 0 for the heading.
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
    /// The formula panel's first visible line.
    pub scroll: usize,
    curve: Vec<(f32, f32)>,
    target: Layout,
    view: Layout,
    pub time: f32,
}

impl Plot {
    pub fn new(source: Source, name: String, series: Series, outline: Vec<(f32, f32)>, n: usize) -> Plot {
        let n = n.clamp(1, series.len().max(1));
        let target = layout(&fourier::bounds(&series, n), AREA);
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
            scroll: 0,
            curve: Vec::new(),
            target,
            view: target,
            time: 0.0,
        };
        p.set_terms(n);
        p
    }

    pub fn set_terms(&mut self, n: usize) {
        self.n = n.clamp(1, self.series.len().max(1));
        self.curve = self.series.samples(self.n, CURVE_POINTS);
        self.target = layout(&fourier::bounds(&self.series, self.n), AREA);
    }

    /// Moves the pen without drawing, for captures.
    pub fn settle(&mut self) {
        self.view = self.target;
    }

    pub fn update(&mut self, i: &Input, dt: f32) -> Action {
        self.time += dt;
        if i.b {
            return Action::Back;
        }
        if i.y {
            return Action::Share;
        }
        if i.right && self.n < self.series.len() {
            self.set_terms(self.n + 1);
        }
        if i.left && self.n > 1 {
            self.set_terms(self.n - 1);
        }
        let max_scroll = self.lines().len().saturating_sub(visible_lines());
        if i.down {
            self.scroll = (self.scroll + 2).min(max_scroll);
        }
        if i.up {
            self.scroll = self.scroll.saturating_sub(2);
        }
        self.scroll = self.scroll.min(max_scroll);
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

    /// The formula panel's lines.
    pub fn lines(&self) -> Vec<Line> {
        let line = |lead: String, exp: String, color: Color, index: usize| Line { lead, exp, color, index };
        let mut out = vec![line("z(t) =".into(), String::new(), INDIGO, 0)];
        let body = share::terms_text(&self.series.terms[..self.n.min(self.series.len())], "−");
        if body.is_empty() {
            out.push(line("  0".into(), String::new(), INK, 0));
        }
        for (j, term) in body.into_iter().enumerate() {
            let lead = format!("{} {}e", if j == 0 { " " } else { "+" }, term.coef);
            out.push(line(lead, term.exp, INK, term.index));
        }
        out
    }

    pub fn draw(&self, ctx: &Ctx) {
        fill(rect(0.0, 0.0, W, H), PAPER);
        let pen = self.draw_machine();
        let label = "z(t)";
        let w = ctx.fonts.width(label, 12.0) + 10.0;
        let x = (pen.0 + 14.0 + w / 2.0).min(AREA.x1 - w / 2.0);
        let y = (pen.1 - 16.0).max(AREA.y0 + 8.0);
        rounded(rect(x - w / 2.0, y - 8.0, w, 16.0), 8.0, fade(CARD, 0.92));
        ctx.fonts.draw(label, x, y, 12.0, VERMILION, Align::Center);
        if self.time < 4.0 {
            let a = (4.0 - self.time).min(1.0);
            ctx.fonts.draw(ctx.tr(T::Chain), AREA.x0 + 4.0, AREA.y1 - 6.0, 12.0, fade(INDIGO, a), Align::Left);
        }

        self.draw_panel(ctx);
        let speed = format!("{} ×{}", ctx.tr(T::Speed), self.speed + 1);
        let note = format!("{}  ·  {speed}", tfill(ctx.lang, T::TermsShort, self.n));
        ui::top_bar(ctx, &self.name, &note);
        let play = if self.paused { T::Play } else { T::Pause };
        let outline = ctx.tr(T::Outline);
        ui::hints(
            ctx,
            &[
                (Btn::LeftRight, ctx.tr(T::Terms)),
                (Btn::UpDown, ctx.tr(T::Scroll)),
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
        let curve: Vec<_> = self.curve.iter().map(|p| to(*p)).collect();
        let (mut x0, mut y0, mut x1, mut y1) = (l.cx, l.cy, l.cx, l.cy);
        for p in &curve {
            (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
        }
        let paper = rect(x0 - 10.0, y0 - 10.0, x1 - x0 + 20.0, y1 - y0 + 20.0);
        rounded(paper, 8.0, fade(CARD, 0.9));
        graph_paper(paper, 16.0, fade(GRID, 0.7));
        line(paper.x, l.cy, paper.x + paper.width, l.cy, 1.0, GRID);
        line(l.cx, paper.y, l.cx, paper.y + paper.height, 1.0, GRID);

        if self.show_outline && self.outline.len() > 2 {
            let pts: Vec<_> = self.outline.iter().map(|p| to(*p)).collect();
            polygon(&pts, 1.5, fade(INK, 0.35));
        }
        polygon(&curve, 1.5, fade(VERMILION, 0.18));

        let n = self.n.min(self.series.len());
        let joints: Vec<_> = self.series.joints(n, self.t).into_iter().map(to).collect();
        for (i, term) in self.series.terms[..n].iter().enumerate() {
            let r = term.amp() * l.s;
            if r >= 0.8 {
                ring(joints[i].x, joints[i].y, r, 1.0, chain_color(INDIGO, i + 1, n));
            }
        }

        let pen = joints[n];
        if self.looped {
            polygon(&curve, 2.6, VERMILION);
        } else {
            let upto = ((self.t / TAU) * CURVE_POINTS as f32) as usize + 1;
            let mut done: Vec<_> = curve[..upto.min(curve.len())].to_vec();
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

    fn draw_panel(&self, ctx: &Ctx) {
        let (x, y, w, h) = PANEL;
        panel(rect(x, y, w, h), 10.0, CARD);
        let lines = self.lines();
        let shown = visible_lines();
        for (row, line) in lines.iter().skip(self.scroll).take(shown).enumerate() {
            let cy = y + 16.0 + row as f32 * LINE_H;
            if line.index == self.n {
                rounded(rect(x + 5.0, cy - 8.0, w - 10.0, 16.0), 5.0, fade(VERMILION, 0.12));
            }
            let size = if line.index == 0 { 13.0 } else { 12.0 };
            ctx.fonts.draw(&line.lead, x + 9.0, cy, size, line.color, Align::Left);
            if !line.exp.is_empty() {
                let at = x + 9.0 + ctx.fonts.width(&line.lead, size) + 0.5;
                ctx.fonts.draw(&line.exp, at, cy - 4.0, 10.0, line.color, Align::Left);
            }
        }
        if lines.len() > shown {
            let track = h - 16.0;
            let thumb = (track * shown as f32 / lines.len() as f32).max(16.0);
            let span = (lines.len() - shown) as f32;
            let top = y + 8.0 + (track - thumb) * (self.scroll as f32 / span).min(1.0);
            rounded(rect(x + w - 6.0, top, 3.0, thumb), 1.5, fade(INK_SOFT, 0.5));
        }
    }
}

const LINE_H: f32 = 16.0;

fn visible_lines() -> usize {
    ((PANEL.3 - 16.0) / LINE_H) as usize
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
