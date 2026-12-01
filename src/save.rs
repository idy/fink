//! Hand drawings and chosen term counts, kept under `GIZLET_SAVE_DIR`
//! (`./save` when unset). Each drawing is a text file
//! `drawings/sketch-NNNN.fink`:
//!
//! ```text
//! fink 1
//! name Cat 2
//! terms 16
//! stroke 120.0,88.5 121.5,90.0 …
//! z -1+615+173+2+40-42…
//! ```
//!
//! `stroke` is the raw pen path on the 640×480 canvas; `z` holds every
//! computed term in the share link's format. A file whose terms are
//! missing or damaged gets them computed again from its stroke. The term
//! count chosen for each silhouette is one `id n` line in `presets.txt`.

use crate::fourier::{Series, MAX_TERMS};
use crate::share::{parse_tokens, tokens};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub number: usize,
    pub name: String,
    pub terms: usize,
    pub stroke: Vec<(f32, f32)>,
    pub series: Series,
}

pub struct Store {
    dir: Option<PathBuf>,
    /// Newest first.
    pub drawings: Vec<Drawing>,
    presets: BTreeMap<String, usize>,
}

fn file_name(number: usize) -> String {
    format!("sketch-{number:04}.fink")
}

pub fn render(d: &Drawing) -> String {
    let mut s = String::from("fink 1\n");
    let _ = writeln!(s, "name {}", d.name.replace(['\n', '\r'], " "));
    let _ = writeln!(s, "terms {}", d.terms);
    s.push_str("stroke");
    for (x, y) in &d.stroke {
        let _ = write!(s, " {x:.1},{y:.1}");
    }
    let _ = writeln!(s, "\nz {}", tokens(&d.series.terms));
    s
}

pub fn parse(number: usize, text: &str) -> Option<Drawing> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "fink 1" {
        return None;
    }
    let (mut name, mut terms, mut stroke, mut z) = (String::new(), 0, Vec::new(), None);
    for line in lines {
        let (key, value) = line.split_once(' ').unwrap_or((line, ""));
        match key {
            "name" => name = value.trim().to_string(),
            "terms" => terms = value.trim().parse().unwrap_or(0),
            "stroke" => {
                stroke = value
                    .split_whitespace()
                    .filter_map(|p| {
                        let (a, b) = p.split_once(',')?;
                        Some((a.parse().ok()?, b.parse().ok()?))
                    })
                    .collect()
            }
            "z" => z = parse_tokens(value.trim()),
            _ => {}
        }
    }
    let series = match z {
        Some(terms) if !terms.is_empty() && terms.windows(2).all(|w| w[0].r >= w[1].r) => Series { terms },
        _ => Series::from_outline(&stroke)?,
    };
    let terms = terms.clamp(1, series.len());
    Some(Drawing { number, name, terms, stroke, series })
}

fn write_atomic(path: &Path, text: &str) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

impl Store {
    /// A store kept in memory only, for captures and tests.
    pub fn memory() -> Store {
        Store { dir: None, drawings: Vec::new(), presets: BTreeMap::new() }
    }

    pub fn from_env() -> Store {
        let dir = std::env::var_os("GIZLET_SAVE_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("save"));
        Store::open(dir)
    }

    pub fn open(dir: PathBuf) -> Store {
        let mut drawings = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir.join("drawings")) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let Some(number) = name.strip_prefix("sketch-").and_then(|n| n.strip_suffix(".fink")) else {
                    continue;
                };
                let Ok(number) = number.parse() else { continue };
                if let Some(d) = std::fs::read_to_string(entry.path()).ok().and_then(|t| parse(number, &t)) {
                    drawings.push(d);
                }
            }
        }
        drawings.sort_by_key(|d| std::cmp::Reverse(d.number));
        let presets = std::fs::read_to_string(dir.join("presets.txt"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| {
                let (id, n) = l.trim().split_once(' ')?;
                Some((id.to_string(), n.trim().parse::<usize>().ok()?.clamp(1, MAX_TERMS)))
            })
            .collect();
        Store { dir: Some(dir), drawings, presets }
    }

    /// The number the next drawing gets, also used in its default name.
    pub fn next_number(&self) -> usize {
        self.drawings.iter().map(|d| d.number).max().unwrap_or(0) + 1
    }

    pub fn preset_terms(&self, id: &str) -> Option<usize> {
        self.presets.get(id).copied()
    }

    pub fn set_preset_terms(&mut self, id: &str, n: usize) {
        if self.presets.insert(id.to_string(), n) == Some(n) {
            return;
        }
        if let Some(dir) = &self.dir {
            let text: String = self.presets.iter().map(|(id, n)| format!("{id} {n}\n")).collect();
            write_atomic(&dir.join("presets.txt"), &text);
        }
    }

    fn write(&self, d: &Drawing) {
        if let Some(dir) = &self.dir {
            write_atomic(&dir.join("drawings").join(file_name(d.number)), &render(d));
        }
    }

    /// Saves a new drawing in front of the others and returns its index, 0.
    pub fn add(&mut self, name: String, stroke: Vec<(f32, f32)>, series: Series, terms: usize) -> usize {
        let d = Drawing { number: self.next_number(), name, terms, stroke, series };
        self.write(&d);
        self.drawings.insert(0, d);
        0
    }

    pub fn set_terms(&mut self, index: usize, n: usize) {
        let Some(d) = self.drawings.get_mut(index) else { return };
        if d.terms != n {
            d.terms = n;
            let d = d.clone();
            self.write(&d);
        }
    }

    pub fn delete(&mut self, index: usize) {
        if index >= self.drawings.len() {
            return;
        }
        let d = self.drawings.remove(index);
        if let Some(dir) = &self.dir {
            let _ = std::fs::remove_file(dir.join("drawings").join(file_name(d.number)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke() -> Vec<(f32, f32)> {
        vec![(100.0, 100.0), (180.5, 100.0), (180.0, 170.0), (100.0, 160.0)]
    }

    #[test]
    fn a_drawing_round_trips_through_its_file() {
        let series = Series::from_outline(&stroke()).unwrap();
        let d = Drawing { number: 3, name: "Box 1".into(), terms: 12, stroke: stroke(), series };
        assert_eq!(parse(3, &render(&d)).unwrap(), d);
    }

    #[test]
    fn damaged_terms_are_computed_again_from_the_stroke() {
        let series = Series::from_outline(&stroke()).unwrap();
        let d = Drawing { number: 1, name: "Box".into(), terms: 99, stroke: stroke(), series: series.clone() };
        let text = render(&d).replace("\nz ", "\nz 1+2+").replace("terms 99", "terms 0");
        let back = parse(1, &text).unwrap();
        assert_eq!(back.series, series);
        assert_eq!(back.terms, 1);
        assert!(parse(1, "not a drawing").is_none());
    }

    #[test]
    fn drawings_and_preset_terms_persist_in_the_save_dir() {
        let dir = std::env::temp_dir().join(format!("fink-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut store = Store::open(dir.clone());
        let series = Series::from_outline(&stroke()).unwrap();
        store.add("One".into(), stroke(), series.clone(), 8);
        store.add("Two".into(), stroke(), series, 9);
        store.set_terms(1, 20);
        store.set_preset_terms("heart", 7);
        let again = Store::open(dir.clone());
        let names: Vec<_> = again.drawings.iter().map(|d| (d.name.as_str(), d.terms)).collect();
        assert_eq!(names, vec![("Two", 9), ("One", 20)]);
        assert_eq!(again.preset_terms("heart"), Some(7));
        assert_eq!(again.next_number(), 3);
        let mut again = again;
        again.delete(0);
        assert_eq!(Store::open(dir.clone()).drawings.len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }
}
