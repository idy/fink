//! Interface text uses rayui's Runtime fonts and desktop fallback. Work
//! names and handwritten headings use the bundled Fink Kai face.

use crate::i18n::{self, Lang};
use raylib_sys::{self as ffi, Color, Font, Vector2};
use rayui::paint::Painter;
use rayui::platform::fonts::{Fonts as UiFonts, Weight};
use rayui::theme::Theme;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ffi::CString;

const BRUSH: &[u8] = include_bytes!("../assets/fonts/FinkKai-Medium.ttf");
pub const SMALL: f32 = 14.0;
pub const BODY: f32 = 16.0;
pub const KEY: f32 = 20.0;
const EXTRA: &str = "0123456789+-=×/·−πφΣ…、，。！？：（）《》「」“”‘’←→↑↓";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

fn labels() -> impl Iterator<Item = &'static str> {
    i18n::ALL.iter().flat_map(|&key| [i18n::tr(Lang::Zh, key), i18n::tr(Lang::En, key)]).chain([EXTRA])
}

fn brush_codepoints() -> Vec<i32> {
    (32..127).chain(labels().flat_map(str::chars).map(|ch| ch as i32)).collect::<BTreeSet<_>>().into_iter().collect()
}

struct Brush {
    size: f32,
    font: Font,
    middle: f32,
}

impl Brush {
    fn new(size: f32, zoom: f32, codepoints: &[i32]) -> Self {
        let pixels = (size * zoom).round() as i32;
        unsafe {
            let font = ffi::LoadFontFromMemory(
                c".ttf".as_ptr(),
                BRUSH.as_ptr(),
                BRUSH.len() as i32,
                pixels,
                codepoints.as_ptr(),
                codepoints.len() as i32,
            );
            ffi::SetTextureFilter(font.texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            let glyph = ffi::GetGlyphInfo(font, '中' as i32);
            let middle = (glyph.offsetY as f32 + glyph.image.height as f32 / 2.0) / font.baseSize as f32;
            Self { size, font, middle }
        }
    }

    fn width(&self, text: &std::ffi::CStr, size: f32) -> f32 {
        unsafe { ffi::MeasureTextEx(self.font, text.as_ptr(), size, 0.0).x }
    }
}

impl Drop for Brush {
    fn drop(&mut self) {
        unsafe { ffi::UnloadFont(self.font) };
    }
}

/// A 640×480 canvas is scaled by the application's camera. The painter uses
/// canvas coordinates and rasterizes its atlases at the camera's pixel zoom.
pub struct Fonts {
    shared: RefCell<Painter>,
    brush: Vec<Brush>,
}

impl Fonts {
    pub fn new(zoom: f32, cover: bool) -> Self {
        let mut painter = Painter::new(UiFonts::new(labels()), Theme::light());
        painter.scale = 1.0;
        painter.dpi = zoom;
        let codepoints = brush_codepoints();
        let brush = [17.0, 22.0, 30.0, 48.0]
            .into_iter()
            .chain(cover.then_some(96.0))
            .map(|size| Brush::new(size, zoom, &codepoints))
            .collect();
        Self { shared: RefCell::new(painter), brush }
    }

    pub fn begin_frame(&mut self) {
        self.shared.get_mut().begin_frame();
    }

    fn brush_face(&self, size: f32) -> &Brush {
        self.brush.iter().find(|face| face.size >= size - 0.5).unwrap_or_else(|| self.brush.last().unwrap())
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        self.shared.borrow_mut().measure(text, size, Weight::Regular)
    }

    pub fn draw(&self, text: &str, x: f32, cy: f32, size: f32, color: Color, align: Align) {
        let mut painter = self.shared.borrow_mut();
        match align {
            Align::Left => painter.text_mid(text, x, cy, size, Weight::Regular, color),
            Align::Center => painter.text_center(text, x, cy, size, Weight::Regular, color),
            Align::Right => painter.text_right(text, x, cy, size, Weight::Regular, color),
        };
    }

    pub fn brush_width(&self, text: &str, size: f32) -> f32 {
        self.brush_face(size).width(&CString::new(text).unwrap_or_default(), size)
    }

    pub fn brush(&self, text: &str, x: f32, cy: f32, size: f32, color: Color, align: Align) {
        let face = self.brush_face(size);
        let text = CString::new(text).unwrap_or_default();
        let x = match align {
            Align::Left => x,
            Align::Center => x - face.width(&text, size) / 2.0,
            Align::Right => x - face.width(&text, size),
        };
        let position = Vector2 { x, y: cy - face.middle * size };
        unsafe { ffi::DrawTextEx(face.font, text.as_ptr(), position, size, 0.0, color) };
    }

    pub fn lines(&self, text: &str, size: f32, max: f32) -> Vec<String> {
        wrap(text, max, |line| self.width(line, size))
    }

    pub fn lead(size: f32) -> f32 {
        size * 1.42
    }

    #[allow(clippy::too_many_arguments)]
    pub fn paragraph(&self, text: &str, x: f32, y: f32, size: f32, max: f32, color: Color, align: Align) -> f32 {
        let lead = Self::lead(size);
        let lines = self.lines(text, size, max);
        for (index, line) in lines.iter().enumerate() {
            self.draw(line, x, y + (index as f32 + 0.5) * lead, size, color, align);
        }
        lines.len() as f32 * lead
    }
}

fn tokens(text: &str) -> Vec<String> {
    const NO_START: &str = "，。！？、；：）》”…%";
    let mut out: Vec<String> = Vec::new();
    let mut word = String::new();
    for ch in text.chars() {
        if NO_START.contains(ch) {
            if !word.is_empty() {
                word.push(ch);
            } else if let Some(last) = out.last_mut() {
                last.push(ch);
            } else {
                word.push(ch);
            }
        } else if ch as u32 >= 0x2E80 {
            if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            out.push(ch.to_string());
        } else {
            word.push(ch);
            if ch == ' ' {
                out.push(std::mem::take(&mut word));
            }
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

fn wrap(text: &str, max: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for token in tokens(paragraph) {
            let candidate = format!("{line}{token}");
            if !line.is_empty() && width(candidate.trim_end()) > max {
                lines.push(line.trim_end().to_string());
                line = token.trim_start().to_string();
            } else {
                line = candidate;
            }
        }
        lines.push(line.trim_end().to_string());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brush_face_has_every_character() {
        let face = ttf_parser::Face::parse(BRUSH, 0).unwrap();
        for ch in brush_codepoints().into_iter().filter_map(|point| char::from_u32(point as u32)) {
            assert!(face.glyph_index(ch).is_some(), "Fink Kai lacks {ch}");
        }
    }

    #[test]
    fn ui_fonts_preseed_every_known_label_without_atlas_rebuild() {
        let mut fonts = UiFonts::new(labels());
        for text in labels() {
            assert!(!fonts.ensure(text), "unseeded text would rebuild atlas: {text}");
        }
        for sample in ["z(t) = Σ", "i(kt − φ)", "· ×"] {
            assert!(!fonts.ensure(sample), "unseeded formula text would rebuild atlas: {sample}");
        }
    }

    #[test]
    fn chinese_wraps_by_character_and_keeps_punctuation_attached() {
        let lines = wrap("一二三四，五六", 4.0, |line| line.chars().count() as f32);
        assert_eq!(lines, vec!["一二三", "四，五六"]);
    }

    #[test]
    fn latin_wraps_by_word() {
        let lines = wrap("make every length count", 12.0, |line| line.len() as f32);
        assert_eq!(lines, vec!["make every", "length count"]);
    }
}
