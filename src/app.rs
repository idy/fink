//! The screens and how they connect: the library with its two tabs, the
//! drawing board, naming, the drawing machine, and the cards that float
//! over them (share, delete).

use crate::fourier::{self, Series};
use crate::gfx::*;
use crate::i18n::{fill as tfill, tr, Lang, T};
use crate::input::Input;
use crate::name::{self, Namer};
use crate::pen::{self, Pen};
use crate::plot::{self, Plot, Source};
use crate::save::Store;
use crate::shapes::PRESETS;
use crate::share;
use crate::text::{Align, Fonts, BODY};
use crate::ui::{self, Btn, Ctx};
use qrcodegen::QrCode;
use std::cell::RefCell;

/// Terms a new hand drawing opens with.
pub const NEW_TERMS: usize = 20;
const COLS: usize = 4;
const ROWS: usize = 2;
const CARD_W: f32 = 146.0;
const CARD_H: f32 = 178.0;
const CARD_GAP: f32 = 8.0;
const GRID_Y: f32 = 76.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Presets,
    Mine,
}

pub enum Screen {
    Library,
    Draw(Pen),
    Name(Namer, Vec<(f32, f32)>),
    Plot(Box<Plot>),
}

pub enum Overlay {
    None,
    Share(Option<QrCode>),
    Delete(usize),
}

pub struct App {
    pub lang: Lang,
    pub store: Store,
    pub tab: Tab,
    /// The selected card in each tab and the first row shown.
    pub sel: [usize; 2],
    top: [usize; 2],
    pub screen: Screen,
    pub overlay: Overlay,
    toast: Option<(String, f32)>,
    presets: Vec<Series>,
    /// Thumbnail outlines of each tab's cards, in series units.
    thumbs: [Vec<Vec<(f32, f32)>>; 2],
    card_mask: RefCell<Option<RoundedMask>>,
    qr_tex: RefCell<Option<QrTexture>>,
    pub time: f32,
    pub quit: bool,
}

fn thumb(series: &Series, n: usize) -> Vec<(f32, f32)> {
    simplify_closed(&series.samples(n, 200), 0.45)
}

impl App {
    pub fn new(lang: Lang, store: Store) -> App {
        let presets = PRESETS.iter().map(|p| Series::from_outline(&(p.outline)()).unwrap_or_default()).collect();
        let mut app = App {
            lang,
            store,
            tab: Tab::Presets,
            sel: [0, 0],
            top: [0, 0],
            screen: Screen::Library,
            overlay: Overlay::None,
            toast: None,
            presets,
            thumbs: [Vec::new(), Vec::new()],
            card_mask: RefCell::new(None),
            qr_tex: RefCell::new(None),
            time: 0.0,
            quit: false,
        };
        app.refresh();
        app
    }

    fn tab_index(&self) -> usize {
        self.tab as usize
    }

    /// Cards in the current tab; My Drawings starts with "New drawing".
    fn count(&self) -> usize {
        match self.tab {
            Tab::Presets => PRESETS.len(),
            Tab::Mine => self.store.drawings.len() + 1,
        }
    }

    pub fn preset_terms(&self, i: usize) -> usize {
        self.store.preset_terms(PRESETS[i].id).unwrap_or(PRESETS[i].terms)
    }

    /// Rebuilds the thumbnails after the store or a term count changed.
    pub fn refresh(&mut self) {
        self.thumbs[0] = (0..PRESETS.len()).map(|i| thumb(&self.presets[i], self.preset_terms(i))).collect();
        self.thumbs[1] = self.store.drawings.iter().map(|d| thumb(&d.series, d.terms)).collect();
        let n = self.store.drawings.len() + 1;
        self.sel[1] = self.sel[1].min(n - 1);
        self.keep_visible();
    }

    fn keep_visible(&mut self) {
        let t = self.tab_index();
        let row = self.sel[t] / COLS;
        if row < self.top[t] {
            self.top[t] = row;
        } else if row >= self.top[t] + ROWS {
            self.top[t] = row + 1 - ROWS;
        }
    }

    pub fn toast(&mut self, text: String) {
        self.toast = Some((text, 2.0));
    }

    pub fn open_preset(&mut self, i: usize) {
        let outline = fourier::normalize(&(PRESETS[i].outline)()).unwrap_or_default();
        let name = tr(self.lang, PRESETS[i].name).to_string();
        let plot = Plot::new(Source::Preset(i), name, self.presets[i].clone(), outline, self.preset_terms(i));
        self.screen = Screen::Plot(Box::new(plot));
    }

    pub fn open_drawing(&mut self, i: usize) {
        let Some(d) = self.store.drawings.get(i) else { return };
        let outline = fourier::normalize(&d.stroke).unwrap_or_default();
        let plot = Plot::new(Source::Drawing(i), d.name.clone(), d.series.clone(), outline, d.terms);
        self.screen = Screen::Plot(Box::new(plot));
    }

    /// Keeps the open drawing's term count.
    pub fn flush(&mut self) {
        if let Screen::Plot(p) = &self.screen {
            match p.source {
                Source::Preset(i) => self.store.set_preset_terms(PRESETS[i].id, p.n),
                Source::Drawing(i) => self.store.set_terms(i, p.n),
            }
        }
    }

    pub fn update(&mut self, i: &Input, dt: f32) {
        self.time += dt;
        if let Some((_, left)) = &mut self.toast {
            *left -= dt;
            if *left <= 0.0 {
                self.toast = None;
            }
        }
        match &self.overlay {
            Overlay::None => {}
            Overlay::Share(_) => {
                if i.a || i.b || i.y {
                    self.overlay = Overlay::None;
                    self.qr_tex.borrow_mut().take();
                }
                return;
            }
            Overlay::Delete(index) => {
                let index = *index;
                if i.a {
                    self.store.delete(index);
                    self.overlay = Overlay::None;
                    self.refresh();
                } else if i.b {
                    self.overlay = Overlay::None;
                }
                return;
            }
        }
        match &mut self.screen {
            Screen::Library => self.update_library(i),
            Screen::Draw(pen) => match pen.update(i, dt) {
                pen::Action::None => {}
                pen::Action::Back => self.screen = Screen::Library,
                pen::Action::Finish(stroke) => {
                    let preview = fourier::normalize(&stroke).unwrap_or_default();
                    let default = tfill(self.lang, T::DefaultName, self.store.next_number());
                    self.screen = Screen::Name(Namer::new(default, preview), stroke);
                }
            },
            Screen::Name(namer, stroke) => {
                if let name::Action::Done(name) = namer.update(i, dt) {
                    let stroke = std::mem::take(stroke);
                    if let Some(series) = Series::from_outline(&stroke) {
                        let index = self.store.add(name, stroke, series, NEW_TERMS);
                        self.tab = Tab::Mine;
                        self.sel[1] = index + 1;
                        self.refresh();
                        self.open_drawing(index);
                        self.toast(tr(self.lang, T::Saved).to_string());
                    } else {
                        self.screen = Screen::Library;
                    }
                }
            }
            Screen::Plot(plot) => match plot.update(i, dt) {
                plot::Action::None => {}
                plot::Action::Back => {
                    self.flush();
                    self.screen = Screen::Library;
                    self.refresh();
                }
                plot::Action::Share => {
                    let code = share::qr(&plot.name, &plot.series, plot.n);
                    self.qr_tex.borrow_mut().take();
                    self.overlay = Overlay::Share(code);
                }
            },
        }
    }

    fn update_library(&mut self, i: &Input) {
        if i.b {
            self.quit = true;
            return;
        }
        if i.l || i.r {
            self.tab = if self.tab == Tab::Presets { Tab::Mine } else { Tab::Presets };
            return;
        }
        let t = self.tab_index();
        let n = self.count();
        let sel = &mut self.sel[t];
        if i.right && *sel + 1 < n {
            *sel += 1;
        }
        if i.left && *sel > 0 {
            *sel -= 1;
        }
        if i.down && *sel + COLS < n {
            *sel += COLS;
        } else if i.down && *sel / COLS < (n - 1) / COLS {
            *sel = n - 1;
        }
        if i.up && *sel >= COLS {
            *sel -= COLS;
        }
        let sel = *sel;
        self.keep_visible();
        if i.a {
            match self.tab {
                Tab::Presets => self.open_preset(sel),
                Tab::Mine if sel == 0 => self.screen = Screen::Draw(Pen::default()),
                Tab::Mine => self.open_drawing(sel - 1),
            }
        } else if i.x && self.tab == Tab::Mine && sel > 0 {
            self.overlay = Overlay::Delete(sel - 1);
        }
    }

    pub fn draw(&self, fonts: &Fonts, swap_ab: bool) {
        let ctx = Ctx { fonts, lang: self.lang, swap_ab };
        match &self.screen {
            Screen::Library => self.draw_library(&ctx),
            Screen::Draw(pen) => pen.draw(&ctx),
            Screen::Name(namer, _) => namer.draw(&ctx),
            Screen::Plot(plot) => plot.draw(&ctx),
        }
        match &self.overlay {
            Overlay::None => {}
            Overlay::Share(code) => self.draw_share(&ctx, code.as_ref()),
            Overlay::Delete(index) => self.draw_delete(&ctx, *index),
        }
        if let Some((text, left)) = &self.toast {
            let a = left.min(0.4) / 0.4;
            let w = fonts.width(text, BODY) + 36.0;
            rounded(rect((W - w) / 2.0, H - 80.0, w, 32.0), 16.0, fade(INK, 0.85 * a));
            fonts.draw(text, W / 2.0, H - 64.0, BODY, fade(PAPER, a), Align::Center);
        }
    }

    fn draw_library(&self, ctx: &Ctx) {
        fill(rect(0.0, 0.0, W, H), PAPER);
        ui::top_bar(ctx, ctx.tr(T::AppName), ctx.tr(T::Tagline));
        let tabs = [(Tab::Presets, T::Presets), (Tab::Mine, T::Mine)];
        let widths: Vec<f32> = tabs.iter().map(|(_, s)| ctx.fonts.width(ctx.tr(*s), BODY) + 36.0).collect();
        let mut x = (W - widths.iter().sum::<f32>() - 8.0) / 2.0;
        for ((tab, s), w) in tabs.iter().zip(widths) {
            let on = *tab == self.tab;
            let r = rect(x, 40.0, w, 28.0);
            if on {
                rounded(r, 14.0, INK);
            } else {
                rounded_outline(r, 14.0, 1.5, GRID);
            }
            ctx.fonts.draw(ctx.tr(*s), x + w / 2.0, 54.0, BODY, if on { PAPER } else { INK_SOFT }, Align::Center);
            x += w + 8.0;
        }
        let t = self.tab_index();
        let n = self.count();
        let x0 = (W - (COLS as f32 * CARD_W + (COLS - 1) as f32 * CARD_GAP)) / 2.0;
        let visible: Vec<(raylib_sys::Rectangle, usize, bool)> = (0..COLS * ROWS)
            .filter_map(|slot| {
                let index = self.top[t] * COLS + slot;
                if index >= n {
                    return None;
                }
                let (c, r) = (slot % COLS, slot / COLS);
                let on = index == self.sel[t];
                let lift = if on { 3.0 } else { 0.0 };
                let card = rect(
                    x0 + c as f32 * (CARD_W + CARD_GAP),
                    GRID_Y + r as f32 * (CARD_H + CARD_GAP) - lift,
                    CARD_W,
                    CARD_H,
                );
                Some((card, index, on))
            })
            .collect();

        // Pass 1: all card shadows and fills (one cached RoundedMask texture, one draw call).
        {
            let mut mask = self.card_mask.borrow_mut();
            let card_mask = mask.get_or_insert_with(|| RoundedMask::new(CARD_W, CARD_H, ROUND_CARD));
            for &(r, _, _) in &visible {
                card_mask.panel(r, CARD);
            }
        }
        // Pass 2: selected outline, "New drawing" mark, and thumbnail curves (default texture).
        let mut labels = Vec::with_capacity(visible.len());
        for &(r, index, on) in &visible {
            if on {
                rounded_outline(r, ROUND_CARD, 2.5, VERMILION);
            }
            let (cx, cy) = (r.x + r.width / 2.0, r.y + 66.0);
            let (name, note, outline) = match self.tab {
                Tab::Presets => (
                    ctx.tr(PRESETS[index].name).to_string(),
                    tfill(ctx.lang, T::TermsShort, self.preset_terms(index)),
                    self.thumbs[0].get(index),
                ),
                Tab::Mine if index == 0 => {
                    let c = if on { VERMILION } else { INK_SOFT };
                    ring(cx, cy, 34.0, 2.0, fade(c, 0.6));
                    line(cx - 16.0, cy, cx + 16.0, cy, 3.0, c);
                    line(cx, cy - 16.0, cx, cy + 16.0, 3.0, c);
                    (ctx.tr(T::NewDrawing).to_string(), String::new(), None)
                }
                Tab::Mine => {
                    let d = &self.store.drawings[index - 1];
                    (d.name.clone(), tfill(ctx.lang, T::TermsShort, d.terms), self.thumbs[1].get(index - 1))
                }
            };
            if let Some(outline) = outline {
                let pts: Vec<_> = outline.iter().map(|p| v(cx + p.0 * 0.5, cy - p.1 * 0.5)).collect();
                polygon(&pts, 2.0, if on { VERMILION } else { INK });
            }
            labels.push((r, cx, name, note));
        }
        // Pass 3: card titles (Fink Kai brush face) and notes (rayui body face).
        for &(r, cx, ref name, _) in &labels {
            let mut size = 22.0;
            while size > 14.0 && ctx.fonts.brush_width(name, size) > r.width - 16.0 {
                size -= 1.0;
            }
            ctx.fonts.brush(name, cx, r.y + 140.0, size, INK, Align::Center);
        }
        for &(r, cx, _, ref note) in &labels {
            if !note.is_empty() {
                ctx.fonts.draw(note, cx, r.y + 163.0, BODY, INK_SOFT, Align::Center);
            }
        }
        if self.tab == Tab::Mine && n == 1 {
            let y = GRID_Y + CARD_H + CARD_GAP + 50.0;
            ctx.fonts.paragraph(ctx.tr(T::EmptyMine), W / 2.0, y, BODY, 420.0, INK_SOFT, Align::Center);
        }
        let rows = n.div_ceil(COLS);
        if rows > ROWS {
            let track = 2.0 * CARD_H + CARD_GAP;
            let thumb = track * ROWS as f32 / rows as f32;
            let y = GRID_Y + (track - thumb) * self.top[t] as f32 / (rows - ROWS) as f32;
            rounded(rect(W - 8.0, y, 3.0, thumb), 1.5, fade(INK_SOFT, 0.5));
        }
        let mut hints = vec![(Btn::Dpad, ctx.tr(T::Choose)), (Btn::A, ctx.tr(T::Open)), (Btn::LR, ctx.tr(T::Tabs))];
        if self.tab == Tab::Mine && self.sel[1] > 0 {
            hints.push((Btn::X, ctx.tr(T::Delete)));
        }
        hints.push((Btn::B, ctx.tr(T::Quit)));
        ui::hints(ctx, &hints);
    }

    fn draw_share(&self, ctx: &Ctx, code: Option<&QrCode>) {
        let card = ui::modal(580.0, 350.0);
        let side = 300.0;
        let (qx, qy) = (card.x + 22.0, card.y + 25.0);
        rounded(rect(qx, qy, side, side), 14.0, WHITE);
        if let Some(code) = code {
            let size = code.size();
            let m = (side / (size + 8) as f32).floor().max(1.0);
            let span = m * size as f32;
            let off = (side - span) / 2.0;
            let mut cached = self.qr_tex.borrow_mut();
            let tex = cached.get_or_insert_with(|| QrTexture::new(size, |x, y| code.get_module(x, y)));
            tex.draw(rect(qx + off, qy + off, span, span));
        }
        let tx = qx + side + 20.0;
        let tw = card.x + card.width - tx - 18.0;
        ctx.fonts.brush(ctx.tr(T::ShareTitle), tx, card.y + 46.0, 30.0, INK, Align::Left);
        let mut y = card.y + 80.0;
        if let Screen::Plot(p) = &self.screen {
            ctx.fonts.brush(&p.name, tx, y, 22.0, VERMILION, Align::Left);
            ctx.fonts.draw(&tfill(ctx.lang, T::TermsShort, p.n), tx, y + 26.0, BODY, INK_SOFT, Align::Left);
            y += 46.0;
        }
        ctx.fonts.paragraph(ctx.tr(T::ShareBody), tx, y, BODY, tw, INK, Align::Left);
        ctx.fonts.draw("idy.github.io/fink", tx, card.y + card.height - 62.0, BODY, INDIGO, Align::Left);
        let bx = tx;
        let by = card.y + card.height - 30.0;
        let w = ui::badge(ctx, Btn::B, bx, by);
        ctx.fonts.draw(ctx.tr(T::Close), bx + w + 6.0, by, BODY, INK, Align::Left);
    }

    fn draw_delete(&self, ctx: &Ctx, index: usize) {
        let card = ui::modal(430.0, 170.0);
        let name = self.store.drawings.get(index).map(|d| d.name.as_str()).unwrap_or("");
        let ask = tfill(ctx.lang, T::DeleteAsk, name);
        ctx.fonts.brush(&ask, W / 2.0, card.y + 40.0, 22.0, INK, Align::Center);
        ctx.fonts.draw(ctx.tr(T::DeleteNote), W / 2.0, card.y + 80.0, BODY, INK_SOFT, Align::Center);
        let y = card.y + card.height - 34.0;
        let left = W / 2.0 - 90.0;
        let w = ui::badge(ctx, Btn::A, left, y);
        ctx.fonts.draw(ctx.tr(T::Delete), left + w + 6.0, y, BODY, VERMILION, Align::Left);
        let right = W / 2.0 + 30.0;
        let w = ui::badge(ctx, Btn::B, right, y);
        ctx.fonts.draw(ctx.tr(T::Cancel), right + w + 6.0, y, BODY, INK, Align::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut App, f: impl Fn(&mut Input)) {
        let mut i = Input::default();
        f(&mut i);
        app.update(&i, 1.0 / 60.0);
    }

    #[test]
    fn draw_name_save_reopen_and_delete() {
        let dir = std::env::temp_dir().join(format!("fink-app-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = App::new(Lang::En, Store::open(dir.clone()));
        press(&mut app, |i| i.r = true);
        assert_eq!(app.tab, Tab::Mine);
        press(&mut app, |i| i.a = true);
        assert!(matches!(app.screen, Screen::Draw(_)));
        press(&mut app, |i| i.a = true);
        for step in 0..200 {
            let a = std::f32::consts::TAU * step as f32 / 200.0;
            press(&mut app, |i| i.stick = (a.cos(), a.sin()));
        }
        press(&mut app, |i| i.a = true);
        assert!(matches!(app.screen, Screen::Name(..)));
        press(&mut app, |i| i.start = true);
        let Screen::Plot(plot) = &app.screen else { panic!("opens the new drawing") };
        assert_eq!((plot.name.as_str(), plot.n), ("Sketch 1", NEW_TERMS));
        press(&mut app, |i| i.left = true);
        press(&mut app, |i| i.y = true);
        assert!(matches!(app.overlay, Overlay::Share(Some(_))));
        press(&mut app, |i| i.b = true);
        press(&mut app, |i| i.b = true);
        assert!(matches!(app.screen, Screen::Library));

        let again = Store::open(dir.clone());
        assert_eq!(again.drawings.len(), 1);
        assert_eq!(again.drawings[0].terms, NEW_TERMS - 1, "the chosen term count is saved");

        press(&mut app, |i| i.x = true);
        assert!(matches!(app.overlay, Overlay::Delete(0)));
        press(&mut app, |i| i.a = true);
        assert!(app.store.drawings.is_empty());
        assert!(Store::open(dir.clone()).drawings.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn presets_open_with_their_saved_terms_and_b_quits_the_library() {
        let mut app = App::new(Lang::Zh, Store::memory());
        press(&mut app, |i| i.right = true);
        press(&mut app, |i| i.a = true);
        let Screen::Plot(plot) = &app.screen else { panic!() };
        assert_eq!(plot.n, PRESETS[1].terms);
        press(&mut app, |i| i.right = true);
        press(&mut app, |i| i.b = true);
        assert_eq!(app.preset_terms(1), PRESETS[1].terms + 1);
        assert!(!app.quit);
        press(&mut app, |i| i.b = true);
        assert!(app.quit);
    }
}
