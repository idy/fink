//! The share link, its QR code and the formula as text.
//!
//! `https://idy.github.io/fink/?v=1&n=NAME&z=TERMS` carries the terms shown,
//! largest first. TERMS lists `k r φ` for each term as integers (r in
//! tenths, φ in hundredths of a radian): the first number is written bare
//! and every later one carries its sign, so `1+615+173-2+40-42` is
//! 61.5 e^{i(t + 1.73)} and 4 e^{i(−2t − 0.42)}. Digits, `+` and `-` fit the
//! QR code's compact alphanumeric mode. The page in `web/` reads the same
//! format; both test it against `web/fixture.txt`.

use crate::fourier::{Series, Term, MAX_FREQ, MAX_TERMS};
use qrcodegen::{QrCode, QrCodeEcc, QrSegment, Version};
use std::fmt::Write;

pub const BASE: &str = "https://idy.github.io/fink/";

/// The longest name a drawing may have, in characters.
pub const NAME_MAX: usize = 16;

pub fn tokens(terms: &[Term]) -> String {
    let mut s = String::new();
    for (i, t) in terms.iter().enumerate() {
        if i > 0 {
            let _ = write!(s, "{:+}", t.k);
        } else {
            let _ = write!(s, "{}", t.k);
        }
        let _ = write!(s, "{:+}{:+}", t.r, t.phase);
    }
    s
}

pub fn parse_tokens(s: &str) -> Option<Vec<Term>> {
    let mut numbers = Vec::new();
    let mut cur = String::new();
    for c in s.chars().map(|c| if c == ' ' { '+' } else { c }) {
        if (c == '+' || c == '-') && !cur.is_empty() {
            numbers.push(cur.parse::<i32>().ok()?);
            cur.clear();
        }
        if !(c.is_ascii_digit() || c == '+' || c == '-') {
            return None;
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        numbers.push(cur.parse::<i32>().ok()?);
    }
    if numbers.len() % 3 != 0 || numbers.len() / 3 > MAX_TERMS {
        return None;
    }
    numbers.chunks(3).map(|p| (p[0] != 0 && p[0].abs() <= MAX_FREQ).then(|| Term::new(p[0], p[1], p[2]))).collect()
}

fn percent(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn parts(name: &str, series: &Series, n: usize) -> (String, String) {
    (format!("{BASE}?v=1&n={}&z=", percent(name)), tokens(&series.truncated(n).terms))
}

/// The link as text; the QR code encodes the same string. The tests and the
/// web page check it against `web/fixture.txt`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn url(name: &str, series: &Series, n: usize) -> String {
    let (head, z) = parts(name, series, n);
    format!("{head}{z}")
}

/// The link as a QR code, its coefficients in an alphanumeric segment.
pub fn qr(name: &str, series: &Series, n: usize) -> Option<QrCode> {
    let (head, z) = parts(name, series, n);
    let segs = [QrSegment::make_bytes(head.as_bytes()), QrSegment::make_alphanumeric(&z)];
    QrCode::encode_segments_advanced(&segs, QrCodeEcc::Low, Version::MIN, Version::MAX, None, true).ok()
}

fn tenths(v: i32) -> String {
    if v % 10 == 0 {
        format!("{}", v / 10)
    } else {
        format!("{}.{}", v / 10, v % 10)
    }
}

fn hundredths(v: i32) -> String {
    let s = format!("{}.{:02}", v / 100, v % 100);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// One term as text, split where it is typeset: the coefficient `r` and the
/// exponent of e, `i(kt ± φ)`, or `kit` when φ is 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermText {
    /// The term's place in the series, from 1.
    pub index: usize,
    pub coef: String,
    pub exp: String,
}

fn times(k: i32, var: &str, minus: &str) -> String {
    let sign = if k < 0 { minus } else { "" };
    match k.abs() {
        1 => format!("{sign}{var}"),
        a => format!("{sign}{a}{var}"),
    }
}

/// Each non-zero term as text, written with `minus` for the minus sign.
pub fn terms_text(terms: &[Term], minus: &str) -> Vec<TermText> {
    terms
        .iter()
        .enumerate()
        .filter(|(_, t)| t.r > 0)
        .map(|(i, t)| {
            let exp = match t.phase {
                0 => times(t.k, "it", minus),
                p if p > 0 => format!("i({} + {})", times(t.k, "t", minus), hundredths(p)),
                p => format!("i({} {minus} {})", times(t.k, "t", minus), hundredths(-p)),
            };
            TermText { index: i + 1, coef: tenths(t.r), exp }
        })
        .collect()
}

/// `z(t) = …` as plain text to copy, with ASCII signs.
#[cfg_attr(not(test), allow(dead_code))]
pub fn formula(terms: &[Term]) -> String {
    let body: Vec<String> = terms_text(terms, "-").into_iter().map(|t| format!("{}e^({})", t.coef, t.exp)).collect();
    let body = if body.is_empty() { "0".to_string() } else { body.join(" + ") };
    format!("z(t) = {body}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::PRESETS;

    const FIXTURE: &str = include_str!("../web/fixture.txt");

    fn fixture_series() -> Series {
        Series {
            terms: vec![
                Term::new(1, 615, 173),
                Term::new(-1, 400, -42),
                Term::new(2, 123, 5),
                Term::new(3, 0, 0),
                Term::new(-3, 5, 0),
                Term::new(1, 3, -314),
            ],
        }
    }

    #[test]
    fn link_and_formula_match_the_web_fixture() {
        let lines: Vec<&str> = FIXTURE.lines().collect();
        let s = fixture_series();
        assert_eq!(url("Cat 猫", &s, 6), lines[0]);
        assert_eq!(formula(&s.terms), lines[1]);
        assert_eq!(formula(&[]), "z(t) = 0");
    }

    #[test]
    fn tokens_round_trip_and_reject_junk() {
        let s = fixture_series();
        assert_eq!(tokens(&s.terms[..2]), "1+615+173-1+400-42");
        assert_eq!(parse_tokens(&tokens(&s.terms)).unwrap(), s.terms);
        assert_eq!(parse_tokens("1 615 173-1+400-42").unwrap(), s.terms[..2].to_vec(), "a + decoded as a space");
        assert!(parse_tokens("1+2").is_none());
        assert!(parse_tokens("1+2+3a").is_none());
        assert!(parse_tokens("0+2+3").is_none(), "no constant term");
        assert!(parse_tokens("41+2+3").is_none());
        assert_eq!(parse_tokens("").unwrap(), vec![]);
    }

    #[test]
    fn names_are_percent_encoded() {
        assert_eq!(percent("Cat 猫&x"), "Cat%20%E7%8C%AB%26x");
    }

    #[test]
    fn every_full_preset_fits_a_qr_code_a_handheld_can_show() {
        for p in PRESETS {
            let s = Series::from_outline(&(p.outline)()).unwrap();
            let code = qr("Sketch 12 abcdefg", &s, MAX_TERMS).expect(p.id);
            assert!(code.version().value() <= 17, "{} needs version {}", p.id, code.version().value());
            assert!(parse_tokens(&tokens(&s.terms)).unwrap() == s.terms);
        }
    }
}
