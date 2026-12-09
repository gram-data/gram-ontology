//! The output on every fixture and example matches the record taken before the move to
//! gram-frame (spec 003 SC-002). `golden.txt` has one line per diagnostic:
//! `file rule severity line col end_line end_col`, with `C/` for this crate's directory.
//!
//! Ontology checks compare the full range. Rules inherited from `gram lint` compare rule (after
//! the renames of spec FR-010), severity and start only: the frame and lint may end a span
//! differently.
mod common;
use common::*;

use std::path::PathBuf;

const INHERITED: &[&str] = &["syntax-error", "missing-node", "duplicate-key"];

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rename(rule: &str) -> &str {
    match rule {
        "missing-node" => "missing-token",
        other => other,
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Line {
    file: String,
    rule: String,
    severity: String,
    line: u32,
    col: u32,
    end_line: u32,
    end_col: u32,
}

fn golden() -> Vec<Line> {
    std::fs::read_to_string(crate_dir().join("tests/golden.txt"))
        .unwrap()
        .lines()
        .map(|l| {
            let p: Vec<&str> = l.split(' ').collect();
            Line {
                file: p[0].into(),
                rule: rename(p[1]).into(),
                severity: p[2].into(),
                line: p[3].parse().unwrap(),
                col: p[4].parse().unwrap(),
                end_line: p[5].parse().unwrap(),
                end_col: p[6].parse().unwrap(),
            }
        })
        .collect()
}

fn files() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(crate_dir().join("tests/fixtures"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "gram"))
        .map(|p| {
            format!(
                "C/tests/fixtures/{}",
                p.file_name().unwrap().to_string_lossy()
            )
        })
        .collect();
    v.sort();
    for name in ["movies", "person"] {
        v.push(format!("examples/pattern-rs-spike/{name}.ontology.gram"));
    }
    v
}

fn path_of(file: &str) -> PathBuf {
    match file.strip_prefix("C/") {
        Some(rest) => crate_dir().join(rest),
        None => crate_dir().join("../..").join(file),
    }
}

fn is_inherited(rule: &str) -> bool {
    INHERITED.contains(&rule) || rule == "missing-token"
}

fn same(a: &Line, b: &Line) -> bool {
    a.file == b.file
        && a.rule == b.rule
        && a.severity == b.severity
        && a.line == b.line
        && a.col == b.col
        && (is_inherited(&a.rule) || (a.end_line == b.end_line && a.end_col == b.end_col))
}

#[test]
fn output_matches_the_record_taken_before_the_move() {
    let mut actual = Vec::new();
    for f in files() {
        for d in run_path(&path_of(&f)).1 {
            actual.push(Line {
                file: f.clone(),
                rule: d.rule,
                severity: d.severity,
                line: d.line,
                col: d.col,
                end_line: d.end_line,
                end_col: d.end_col,
            });
        }
    }
    let expected = golden();
    for g in &expected {
        assert!(
            actual.iter().any(|a| same(a, g)),
            "missing from output: {g:?}\nactual for that file: {:?}",
            actual
                .iter()
                .filter(|a| a.file == g.file)
                .collect::<Vec<_>>()
        );
    }
    for a in &actual {
        assert!(
            expected.iter().any(|g| same(a, g)),
            "not in the record: {a:?}"
        );
    }
    assert_eq!(
        actual.len(),
        expected.len(),
        "different number of diagnostics"
    );
}
