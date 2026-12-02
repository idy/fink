//! Scenes set up for screenshots and Store art: `FINK_SCENE` names one and
//! the app plays scripted presses into it before the frame is saved.

use crate::app::{App, Overlay, Screen};
use crate::fourier::{self, Series};
use crate::gfx::*;
use crate::i18n::{tr, Lang, T};
use crate::input::Input;
use crate::name::Namer;
use crate::pen::Pen;
use crate::plot::{Plot, Source};
use crate::shapes::PRESETS;
use crate::text::{Align, Fonts, BODY, KEY, SMALL};
use std::f32::consts::TAU;

pub const SCENES: &[&str] = &[
    "library",
    "mine",
    "draw",
    "name",
    "plot",
    "plot-few",
    "outline",
    "formula",
    "share",
    "delete",
    "type-sample",
    "cover",
    "icon",
];

pub fn draw_type_sample(fonts: &Fonts) {
    fill(rect(0.0, 0.0, W, H), PAPER);
    let left = 48.0;
    let name = format!("{} · {}", tr(Lang::Zh, T::Cat), tr(Lang::En, T::Cat));
    let note = format!("{} ×2 · {}", tr(Lang::Zh, T::Speed), crate::i18n::fill(Lang::En, T::TermsShort, 30));
    fonts.brush(&name, left, 92.0, 30.0, INK, Align::Left);
    fonts.draw(&note, left, 144.0, BODY, INK_SOFT, Align::Left);
    let middle = 224.0;
    let mut pen = left;
    for (base, upper, lower) in [("z(t) = Σ", "N", "k=1"), (" r", "", "k"), (" e", "i(kt − φ)", "")] {
        fonts.draw(base, pen, middle, KEY, INK, Align::Left);
        pen += fonts.width(base, KEY) + 1.0;
        fonts.draw(upper, pen, middle - KEY * 0.4, SMALL, INDIGO, Align::Left);
        fonts.draw(lower, pen, middle + KEY * 0.4, SMALL, INDIGO, Align::Left);
        pen += fonts.width(upper, SMALL).max(fonts.width(lower, SMALL));
    }
}

fn idle(app: &mut App, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        app.update(&Input::default(), 1.0 / 60.0);
    }
}

fn press(app: &mut App, f: impl Fn(&mut Input)) {
    let mut i = Input::default();
    f(&mut i);
    app.update(&i, 1.0 / 60.0);
}

/// A hand-drawn-looking leaf: a wobbly closed stroke on the board.
pub fn leaf_stroke(progress: f32) -> Vec<(f32, f32)> {
    let count = (300.0 * progress) as usize;
    (0..count)
        .map(|i| {
            let t = TAU * i as f32 / 300.0;
            let r = 120.0 * (0.62 + 0.38 * (t * 2.0).cos().abs().powf(0.6)) + 6.0 * (t * 9.0).sin();
            let (s, c) = (t - 0.6).sin_cos();
            (320.0 + r * c * 1.25 + 30.0 * (t * 3.0).sin(), 242.0 + r * s * 0.82)
        })
        .collect()
}

fn samples(app: &mut App) {
    for (name, p, n) in [("Leaf", None, 18), ("Kite", Some(1), 9), ("Wave", Some(3), 26)] {
        let stroke = match p {
            None => leaf_stroke(1.0),
            Some(i) => (PRESETS[i].outline)().iter().map(|q| (170.0 + q.0 * 3.0, 92.0 + q.1 * 3.0)).collect(),
        };
        let series = Series::from_outline(&stroke).unwrap_or_default();
        app.store.add(name.into(), stroke, series, n);
    }
    app.refresh();
}

fn open_preset(app: &mut App, i: usize, n: usize, t: f32) {
    app.open_preset(i);
    if let Screen::Plot(p) = &mut app.screen {
        p.set_terms(n);
        p.settle();
        p.looped = true;
        p.t = t;
        p.time = 10.0;
    }
}

pub fn setup(app: &mut App, scene: &str) {
    if !SCENES.contains(&scene) {
        eprintln!("fink: unknown scene {scene}; one of {}", SCENES.join(", "));
    }
    match scene {
        "library" => {
            app.sel[0] = 2;
            idle(app, 0.2);
        }
        "mine" | "delete" => {
            samples(app);
            press(app, |i| i.r = true);
            app.sel[1] = 1;
            press(app, |i| i.right = true);
            if scene == "delete" {
                press(app, |i| i.x = true);
            }
        }
        "draw" => {
            let mut pen = Pen::default();
            pen.down = true;
            pen.stroke = leaf_stroke(0.72);
            pen.cursor = *pen.stroke.last().unwrap_or(&(320.0, 240.0));
            app.screen = Screen::Draw(pen);
        }
        "name" => {
            let stroke = leaf_stroke(1.0);
            let preview = fourier::normalize(&stroke).unwrap_or_default();
            let mut namer = Namer::new("Sketch 4".into(), preview);
            for f in [|i: &mut Input| i.a = true, |i: &mut Input| i.right = true] {
                let mut i = Input::default();
                f(&mut i);
                namer.update(&i, 0.016);
            }
            namer.update(&Input { down: true, ..Input::default() }, 0.016);
            namer.update(&Input { a: true, ..Input::default() }, 0.6);
            app.screen = Screen::Name(namer, stroke);
        }
        "plot" => open_preset(app, 2, 16, 2.2),
        "plot-few" => open_preset(app, 5, 4, 4.1),
        "outline" => {
            open_preset(app, 4, 9, 1.0);
            if let Screen::Plot(p) = &mut app.screen {
                p.show_outline = true;
            }
        }
        "formula" => {
            open_preset(app, 2, 30, 2.2);
            if let Screen::Plot(p) = &mut app.screen {
                p.formula = true;
            }
        }
        "share" => {
            open_preset(app, 2, 16, 2.2);
            press(app, |i| i.y = true);
        }
        _ => idle(app, 0.2),
    }
    if scene != "delete" && scene != "share" {
        app.overlay = Overlay::None;
    }
}

/// The Store cover on a `w`×480 canvas: the machine drawing the cat, with
/// the name beside it.
pub fn draw_cover(fonts: &Fonts, w: f32) {
    fill(rect(0.0, 0.0, w, H), PAPER);
    graph_paper(rect(0.0, 0.0, w, H), 24.0, fade(GRID, 0.6));
    let series = Series::from_outline(&(PRESETS[2].outline)()).unwrap_or_default();
    let mut plot = Plot::new(Source::Preset(2), String::new(), series, Vec::new(), 16);
    plot.looped = true;
    plot.t = 3.6;
    plot.settle();
    with_transform(w - 458.0 * 1.05 - 24.0, -30.0, 1.05, || {
        plot.draw_machine();
    });
    fonts.brush("fInk", 70.0, 196.0, 96.0, INK, Align::Left);
    fonts.brush(tr(Lang::Zh, T::AppName), 74.0, 292.0, 48.0, VERMILION, Align::Left);
}

fn with_transform(dx: f32, dy: f32, scale: f32, draw: impl FnOnce()) {
    unsafe {
        raylib_sys::rlPushMatrix();
        raylib_sys::rlTranslatef(dx, dy, 0.0);
        raylib_sys::rlScalef(scale, scale, 1.0);
    }
    draw();
    unsafe { raylib_sys::rlPopMatrix() };
}

/// A thick line with round joins, smooth at any zoom, for the icon.
fn smooth(points: &[(f32, f32)], thick: f32, c: raylib_sys::Color) {
    let dot = |p: (f32, f32)| unsafe { raylib_sys::DrawCircleSector(v(p.0, p.1), thick / 2.0, 0.0, 360.0, 36, c) };
    for w in points.windows(2) {
        line(w[0].0, w[0].1, w[1].0, w[1].1, thick, c);
        dot(w[1]);
    }
    if let Some(p) = points.first() {
        dot(*p);
    }
}

fn round_ring(x: f32, y: f32, r: f32, thick: f32, c: raylib_sys::Color) {
    unsafe { raylib_sys::DrawRing(v(x, y), r - thick / 2.0, r + thick / 2.0, 0.0, 360.0, 96, c) };
}

/// The Store icon on a 240×240 canvas: a vermilion heart drawn by the tip of
/// a short indigo chain of circles.
pub fn draw_icon() {
    fill(rect(0.0, 0.0, 240.0, 240.0), PAPER);
    graph_paper(rect(0.0, 0.0, 240.0, 240.0), 24.0, fade(GRID, 0.7));
    let series = Series::from_outline(&(PRESETS[0].outline)()).unwrap_or_default();
    let (cx, cy, s) = (120.0, 124.0, 0.86);
    let mut pts: Vec<(f32, f32)> = series.samples(8, 480).iter().map(|p| (cx + p.0 * s, cy - p.1 * s)).collect();
    let close = pts[0];
    pts.push(close);
    smooth(&pts, 11.0, VERMILION);
    let t = 0.55;
    let joints: Vec<(f32, f32)> = series.joints(3, t).iter().map(|p| (cx + p.0 * s, cy - p.1 * s)).collect();
    let tail = series.point(8, t);
    let pen = (cx + tail.0 * s, cy - tail.1 * s);
    for (i, term) in series.terms.iter().take(3).enumerate() {
        round_ring(joints[i].0, joints[i].1, term.amp() * s, 4.0, fade(INDIGO, 0.9 - 0.2 * i as f32));
    }
    smooth(&joints, 5.0, INDIGO);
    smooth(&[joints[3], pen], 5.0, INDIGO);
    unsafe {
        raylib_sys::DrawCircleSector(v(pen.0, pen.1), 13.0, 0.0, 360.0, 48, PAPER);
        raylib_sys::DrawCircleSector(v(pen.0, pen.1), 9.0, 0.0, 360.0, 48, VERMILION);
    }
    for p in &joints[..3] {
        unsafe { raylib_sys::DrawCircleSector(v(p.0, p.1), 4.5, 0.0, 360.0, 24, INK) };
    }
}
