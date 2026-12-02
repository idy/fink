//! Text drawing. Latin letters and digits come from Atkinson Hyperlegible,
//! everything else (Chinese, full-width punctuation) from Fink Kai, a subset
//! of LXGW WenKai; each character goes to the first face whose `cmap` has
//! it. Titles use Fink Kai alone, the brush face. Atlases are rasterized at
//! a few sizes times the screen zoom, so text stays sharp on a big window.
//! Adapted from The Little Prince (MIT, see `third_party/`).

use crate::i18n::{self, Lang};
use raylib_sys::{self as ffi, Color, Font, GlyphInfo, Rectangle, Vector2};
use std::collections::BTreeSet;
use std::ffi::CString;

pub const LATIN: &[u8] = include_bytes!("../assets/fonts/AtkinsonHyperlegible-Regular.ttf");
pub const CJK: &[u8] = include_bytes!("../assets/fonts/FinkKai-Medium.ttf");

/// The type scale in canvas pixels. A canvas pixel on the R36S's 3.5-inch
/// 640×480 panel is about 0.11 mm, so anything the player has to read is
/// at least `BODY`; `SMALL` is for exponents, counters, short labels and
/// the letters inside button badges.
pub const SMALL: f32 = 14.0;
pub const BODY: f32 = 16.0;
pub const LARGE: f32 = 18.0;
pub const KEY: f32 = 20.0;

/// Font sizes in canvas pixels that get their own atlas: the type scale, so
/// every size is drawn without resampling on the handheld.
const SIZES: [f32; 4] = [SMALL, BODY, LARGE, KEY];
/// Sizes of the brush face, for titles and names.
const BRUSH_SIZES: [f32; 4] = [17.0, 22.0, 30.0, 48.0];
const PADDING: i32 = 2;
/// WenKai draws a little small next to Atkinson Hyperlegible.
const CJK_SCALE: f32 = 1.05;

/// Characters drawn outside the string table: digits, operators, the
/// formula's symbols, separators and the default drawing names.
pub const EXTRA: &str = "0123456789+-=×/·−πφΣ⋯…、，。！？：（）《》「」“”‘’←→↑↓";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..o + 2).map(|b| u16::from_be_bytes([b[0], b[1]]))
}

fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..o + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

fn table(font: &[u8], tag: &[u8; 4]) -> Option<usize> {
    let tables = u16_at(font, 4)? as usize;
    (0..tables).find_map(|i| {
        let entry = 12 + i * 16;
        (font.get(entry..entry + 4)? == tag).then(|| u32_at(font, entry + 8).map(|o| o as usize)).flatten()
    })
}

/// The glyph index for `c` from the font's Unicode `cmap` subtable (format 4
/// or 12), 0 when the font has no glyph for it.
pub fn glyph_index(font: &[u8], c: u32) -> u32 {
    let Some(cmap) = table(font, b"cmap") else { return 0 };
    let count = u16_at(font, cmap + 2).unwrap_or(0) as usize;
    let mut best: Option<usize> = None;
    for i in 0..count {
        let rec = cmap + 4 + i * 8;
        let (Some(platform), Some(encoding), Some(offset)) =
            (u16_at(font, rec), u16_at(font, rec + 2), u32_at(font, rec + 4))
        else {
            continue;
        };
        let sub = cmap + offset as usize;
        let format = u16_at(font, sub).unwrap_or(0);
        let unicode = platform == 0 || (platform == 3 && (encoding == 1 || encoding == 10));
        if unicode && format == 12 {
            best = Some(sub);
            break;
        }
        if unicode && format == 4 && best.is_none() {
            best = Some(sub);
        }
    }
    let Some(sub) = best else { return 0 };
    match u16_at(font, sub) {
        Some(12) => {
            let groups = u32_at(font, sub + 12).unwrap_or(0) as usize;
            for g in 0..groups {
                let at = sub + 16 + g * 12;
                let (start, end, first) = (
                    u32_at(font, at).unwrap_or(1),
                    u32_at(font, at + 4).unwrap_or(0),
                    u32_at(font, at + 8).unwrap_or(0),
                );
                if (start..=end).contains(&c) {
                    return first + (c - start);
                }
            }
            0
        }
        Some(4) => {
            if c > 0xFFFF {
                return 0;
            }
            let segs = u16_at(font, sub + 6).unwrap_or(0) as usize / 2;
            let ends = sub + 14;
            let starts = ends + segs * 2 + 2;
            let deltas = starts + segs * 2;
            let ranges = deltas + segs * 2;
            for s in 0..segs {
                let end = u16_at(font, ends + s * 2).unwrap_or(0) as u32;
                if c > end {
                    continue;
                }
                let start = u16_at(font, starts + s * 2).unwrap_or(0) as u32;
                if c < start {
                    return 0;
                }
                let delta = u16_at(font, deltas + s * 2).unwrap_or(0) as u32;
                let range = u16_at(font, ranges + s * 2).unwrap_or(0) as usize;
                if range == 0 {
                    return (c + delta) & 0xFFFF;
                }
                let at = ranges + s * 2 + range + (c - start) as usize * 2;
                let g = u16_at(font, at).unwrap_or(0) as u32;
                return if g == 0 { 0 } else { (g + delta) & 0xFFFF };
            }
            0
        }
        _ => 0,
    }
}

/// The baseline as a fraction of the pixel height raylib scales a face to,
/// from the `hhea` table: ascender / (ascender - descender).
fn baseline(font: &[u8]) -> f32 {
    if let Some(hhea) = table(font, b"hhea") {
        let ascender = u16_at(font, hhea + 4).unwrap_or(0) as i16 as f32;
        let descender = u16_at(font, hhea + 6).unwrap_or(0) as i16 as f32;
        if ascender - descender > 0.0 {
            return ascender / (ascender - descender);
        }
    }
    0.8
}

/// Every character the game can draw, in either language.
pub fn codepoints() -> BTreeSet<i32> {
    let mut set: BTreeSet<i32> = (32..127).collect();
    for &t in i18n::ALL {
        for lang in [Lang::Zh, Lang::En] {
            set.extend(i18n::tr(lang, t).chars().map(|c| c as i32));
        }
    }
    set.extend(EXTRA.chars().map(|c| c as i32));
    set
}

fn glyphs(font: &[u8], px: i32, codepoints: &[i32]) -> Vec<GlyphInfo> {
    if codepoints.is_empty() {
        return Vec::new();
    }
    let mut count = 0;
    unsafe {
        let ptr = ffi::LoadFontData(
            font.as_ptr(),
            font.len() as i32,
            px,
            codepoints.as_ptr(),
            codepoints.len() as i32,
            ffi::FontType::FONT_DEFAULT as i32,
            &mut count,
        );
        if ptr.is_null() {
            return Vec::new();
        }
        let out = std::slice::from_raw_parts(ptr, count.max(0) as usize).to_vec();
        // The glyph images now belong to `out`; only the array is freed.
        ffi::MemFree(ptr.cast());
        out
    }
}

/// A glyph's ink, top and bottom, in pixels below the top of its line.
fn ink(g: &GlyphInfo) -> (f32, f32) {
    (g.offsetY as f32, (g.offsetY + g.image.height) as f32)
}

/// The middle of `c`'s ink in `font` at `px`, in pixels below the line top.
fn ink_middle(font: &[u8], px: i32, c: char) -> Option<f32> {
    let probe = glyphs(font, px, &[c as i32]);
    let middle = probe.first().filter(|g| g.image.height > 0).map(|g| {
        let (top, bottom) = ink(g);
        (top + bottom) / 2.0
    });
    for g in probe {
        unsafe { ffi::UnloadImage(g.image) };
    }
    middle
}

/// The glyphs of one atlas and the visual middle of its lines, in pixels
/// below the line top. The middle is halfway up the Latin capitals; Chinese
/// glyphs move so that an ideograph's ink centres on the same middle.
fn layout(px: i32, latin: &[i32], cjk: &[i32]) -> (Vec<GlyphInfo>, f32) {
    let cjk_px = (px as f32 * CJK_SCALE).round() as i32;
    let middle = ink_middle(LATIN, px, 'H').unwrap_or(baseline(LATIN) * px as f32 * 0.6);
    let cjk_middle = ink_middle(CJK, cjk_px, '中').unwrap_or(cjk_px as f32 * 0.5);
    let shift = (middle - cjk_middle).round() as i32;
    let mut all = glyphs(LATIN, px, latin);
    for mut g in glyphs(CJK, cjk_px, cjk) {
        g.offsetY += shift;
        all.push(g);
    }
    (all, middle)
}

/// An atlas at `px` and its line middle as a fraction of the font size.
fn build(px: i32, latin: &[i32], cjk: &[i32]) -> (Font, f32) {
    let (all, middle) = layout(px, latin, cjk);
    unsafe {
        let size = std::mem::size_of::<GlyphInfo>() * all.len().max(1);
        let array = ffi::MemAlloc(size as u32) as *mut GlyphInfo;
        std::ptr::copy_nonoverlapping(all.as_ptr(), array, all.len());
        let mut recs: *mut Rectangle = std::ptr::null_mut();
        let atlas = ffi::GenImageFontAtlas(array, &mut recs, all.len() as i32, px, PADDING, 0);
        let texture = ffi::LoadTextureFromImage(atlas);
        ffi::UnloadImage(atlas);
        ffi::SetTextureFilter(texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
        let font =
            Font { baseSize: px, glyphCount: all.len() as i32, glyphPadding: PADDING, texture, recs, glyphs: array };
        (font, middle / px as f32)
    }
}

/// Splits text into the pieces a line may break between: each Chinese
/// character on its own (with closing punctuation kept on it), each Latin
/// word with its trailing spaces.
pub fn tokens(s: &str) -> Vec<String> {
    const NO_START: &str = "，。！？、；：）》”…%";
    let mut out: Vec<String> = Vec::new();
    let mut word = String::new();
    for c in s.chars() {
        let wide = c as u32 >= 0x2E80;
        if NO_START.contains(c) {
            if !word.is_empty() {
                word.push(c);
            } else if let Some(last) = out.last_mut() {
                last.push(c);
            } else {
                word.push(c);
            }
            continue;
        }
        if wide {
            if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            word.push(c);
            out.push(std::mem::take(&mut word));
        } else if c == ' ' {
            word.push(c);
            out.push(std::mem::take(&mut word));
        } else {
            if word.ends_with(' ') {
                out.push(std::mem::take(&mut word));
            }
            word.push(c);
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

/// Lines of at most `max` wide, measured by `width`.
pub fn wrap(s: &str, max: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for para in s.split('\n') {
        let mut line = String::new();
        for tok in tokens(para) {
            let candidate = format!("{line}{tok}");
            if !line.is_empty() && width(candidate.trim_end()) > max {
                lines.push(line.trim_end().to_string());
                line = tok.trim_start().to_string();
            } else {
                line = candidate;
            }
        }
        lines.push(line.trim_end().to_string());
    }
    lines
}

pub struct Fonts {
    /// Canvas size, atlas, and line middle as a fraction of the size.
    faces: Vec<(f32, Font, f32)>,
    /// The same for the brush face.
    brush: Vec<(f32, Font, f32)>,
}

fn pick_in(faces: &[(f32, Font, f32)], size: f32) -> (Font, f32) {
    faces.iter().find(|(px, _, _)| *px >= size - 0.5).or(faces.last()).map(|(_, f, m)| (*f, *m)).expect("fonts")
}

fn draw_with(face: (Font, f32), s: &str, x: f32, cy: f32, size: f32, color: Color, align: Align) {
    let text = CString::new(s).unwrap_or_default();
    let (font, middle) = face;
    let w = unsafe { ffi::MeasureTextEx(font, text.as_ptr(), size, 0.0).x };
    let x = match align {
        Align::Left => x,
        Align::Center => x - w / 2.0,
        Align::Right => x - w,
    };
    let y = cy - middle * size;
    unsafe { ffi::DrawTextEx(font, text.as_ptr(), Vector2 { x, y }, size, 0.0, color) };
}

impl Fonts {
    /// Atlases for a canvas drawn `zoom` times larger on screen. `cover`
    /// adds a large brush size for the Store cover's title.
    pub fn new(zoom: f32, cover: bool) -> Fonts {
        let set = codepoints();
        let (latin, cjk): (Vec<i32>, Vec<i32>) = set.iter().partition(|&&c| glyph_index(LATIN, c as u32) != 0);
        let all: Vec<i32> = set.iter().copied().filter(|&c| glyph_index(CJK, c as u32) != 0).collect();
        let big: &[f32] = if cover { &[96.0] } else { &[] };
        let faces = SIZES
            .iter()
            .chain(big)
            .map(|&px| {
                let (font, middle) = build((px * zoom).round() as i32, &latin, &cjk);
                (px, font, middle)
            })
            .collect();
        let brush = BRUSH_SIZES
            .iter()
            .chain(big)
            .map(|&px| {
                let (font, middle) = build((px * zoom).round() as i32, &[], &all);
                (px, font, middle)
            })
            .collect();
        Fonts { faces, brush }
    }

    fn pick(&self, size: f32) -> (Font, f32) {
        pick_in(&self.faces, size)
    }

    pub fn width(&self, s: &str, size: f32) -> f32 {
        let text = CString::new(s).unwrap_or_default();
        unsafe { ffi::MeasureTextEx(self.pick(size).0, text.as_ptr(), size, 0.0).x }
    }

    pub fn brush_width(&self, s: &str, size: f32) -> f32 {
        if s.is_ascii() {
            return self.width(s, size);
        }
        let text = CString::new(s).unwrap_or_default();
        unsafe { ffi::MeasureTextEx(pick_in(&self.brush, size).0, text.as_ptr(), size, 0.0).x }
    }

    /// Draws one line whose letters are centred vertically on `cy`: Latin
    /// capitals and digits, and Chinese characters, are halved by it.
    pub fn draw(&self, s: &str, x: f32, cy: f32, size: f32, color: Color, align: Align) {
        draw_with(self.pick(size), s, x, cy, size, color, align);
    }

    /// Draws one line in the brush face, for titles. Text without Chinese
    /// stays in the Latin face, whose serifed I keeps "fInk" from reading
    /// as "flnk".
    pub fn brush(&self, s: &str, x: f32, cy: f32, size: f32, color: Color, align: Align) {
        let face = if s.is_ascii() { self.pick(size) } else { pick_in(&self.brush, size) };
        draw_with(face, s, x, cy, size, color, align);
    }

    pub fn lines(&self, s: &str, size: f32, max: f32) -> Vec<String> {
        wrap(s, max, |l| self.width(l, size))
    }

    /// The height of one line of wrapped text.
    pub fn lead(size: f32) -> f32 {
        size * 1.42
    }

    /// Draws wrapped text in line boxes from `y` down, each line centred in
    /// its box, and returns the total height of the boxes.
    #[allow(clippy::too_many_arguments)]
    pub fn paragraph(&self, s: &str, x: f32, y: f32, size: f32, max: f32, color: Color, align: Align) -> f32 {
        let lead = Self::lead(size);
        let lines = self.lines(s, size, max);
        for (i, l) in lines.iter().enumerate() {
            self.draw(l, x, y + (i as f32 + 0.5) * lead, size, color, align);
        }
        lines.len() as f32 * lead
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_has_a_glyph_in_some_face() {
        let missing: String = codepoints()
            .into_iter()
            .filter(|&c| c != ' ' as i32)
            .filter(|&c| glyph_index(LATIN, c as u32) == 0 && glyph_index(CJK, c as u32) == 0)
            .filter_map(|c| char::from_u32(c as u32))
            .collect();
        assert!(missing.is_empty(), "no glyph for: {missing}");
    }

    #[test]
    fn the_brush_face_has_every_character() {
        let missing: String = codepoints()
            .into_iter()
            .filter(|&c| c != ' ' as i32 && glyph_index(CJK, c as u32) == 0)
            .filter_map(|c| char::from_u32(c as u32))
            .collect();
        assert!(missing.is_empty(), "Fink Kai lacks: {missing}");
    }

    #[test]
    fn latin_face_covers_ascii_and_cjk_face_covers_chinese() {
        for c in ['A', 'z', '0', '9', '?'] {
            assert_ne!(glyph_index(LATIN, c as u32), 0, "{c}");
        }
        for c in ['一', '笔', '成', '式', '，'] {
            assert_ne!(glyph_index(CJK, c as u32), 0, "{c}");
        }
        assert_eq!(glyph_index(LATIN, '笔' as u32), 0);
    }

    #[test]
    fn capitals_digits_and_chinese_centre_on_the_line_middle() {
        let probe: Vec<i32> = "HOB0368A一笔成式圆".chars().map(|c| c as i32).collect();
        let (latin, cjk): (Vec<i32>, Vec<i32>) = probe.iter().partition(|&&c| glyph_index(LATIN, c as u32) != 0);
        for px in [15, 30, 60] {
            let (glyphs, middle) = layout(px, &latin, &cjk);
            assert_eq!(glyphs.len(), probe.len());
            let tolerance = (px as f32 * 0.05).max(1.0);
            for g in &glyphs {
                let (top, bottom) = ink(g);
                let c = char::from_u32(g.value as u32).unwrap_or('?');
                assert!(
                    ((top + bottom) / 2.0 - middle).abs() <= tolerance,
                    "{c} at {px}px: ink {top}..{bottom}, line middle {middle}"
                );
            }
        }
    }

    #[test]
    fn chinese_wraps_by_character_and_keeps_punctuation_attached() {
        let lines = wrap("一二三四，五六", 4.0, |l| l.chars().count() as f32);
        assert_eq!(lines, vec!["一二三", "四，五六"]);
    }

    #[test]
    fn latin_wraps_by_word() {
        let lines = wrap("make every length count", 12.0, |l| l.len() as f32);
        assert_eq!(lines, vec!["make every", "length count"]);
    }
}
