//! The universal findings come from gram-frame (spec 003): what the frame reports, how the
//! command names it, and the two cases the ADR left unverified.
mod common;
use common::*;

use std::path::PathBuf;

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn all_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(crate_dir().join("tests/fixtures"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "gram"))
        .collect();
    for name in ["movies", "person"] {
        files.push(crate_dir().join(format!(
            "../../examples/pattern-rs-spike/{name}.ontology.gram"
        )));
    }
    files
}

fn write(name: &str, text: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, text).unwrap();
    (dir, path)
}

/// How the frame names a diagnostic in this command's output; `None` when it is not printed.
fn printed(code: &str) -> Option<&'static str> {
    match code {
        "duplicate-definition" | "endpoint-conflict" => Some("duplicate-identifier"),
        "unresolved-member" => Some("undefined-reference"),
        "unresolved-reference" => None,
        "syntax-error" => Some("syntax-error"),
        "missing-token" => Some("missing-token"),
        "duplicate-key" => Some("duplicate-key"),
        "invalid-value" => Some("invalid-value"),
        "containment-cycle" => Some("containment-cycle"),
        "nesting-too-deep" => Some("nesting-too-deep"),
        other => panic!("unknown frame code {other}"),
    }
}

#[test]
fn every_frame_diagnostic_is_printed_under_its_translated_name() {
    let mut seen = 0;
    for path in all_files() {
        let source = std::fs::read_to_string(&path).unwrap();
        let ours = run_path(&path).1;
        for d in gram_frame::lower(&source).diagnostics {
            let Some(rule) = printed(d.code.as_str()) else {
                continue;
            };
            seen += 1;
            // `unresolved-member` is only printed when no definition resolves under the
            // ontology's identity rules (a relationship type serves as an identifier).
            if d.code.as_str() == "unresolved-member"
                && ours.iter().all(|o| o.rule != "undefined-reference")
            {
                continue;
            }
            assert!(
                ours.iter()
                    .any(|o| o.rule == rule && o.line == d.line as u32),
                "{}: frame's {} at line {} is not printed as {rule}: {ours:?}",
                path.display(),
                d.code,
                d.line
            );
        }
    }
    assert!(seen > 0, "the fixtures include frame diagnostics");
}

#[test]
fn a_relationship_type_stands_in_for_an_identifier() {
    // The frame alone reports `PLAYS` as unresolved here; the command does not.
    let src = std::fs::read_to_string(
        crate_dir().join("tests/fixtures/cardinality-length-mismatch.good.ontology.gram"),
    )
    .unwrap();
    assert!(gram_frame::lower(&src)
        .diagnostics
        .iter()
        .any(|d| d.code.as_str() == "unresolved-member"));
    assert_clean("cardinality-length-mismatch.good");
}

#[test]
fn an_explicit_identifier_hides_the_type() {
    let (_d, path) = write(
        "t.ontology.gram",
        "{ kind: \"ontology\" }\n(Person)\n(Car)\n(Person)=[ownsCar:OWNS]=>(Car)\n[g:Graph | Person, Car, ownsCar, OWNS]\n",
    );
    let (code, diags) = run_path(&path);
    assert_eq!(code, 1);
    assert!(
        diags.iter().any(|d| d.rule == "undefined-reference"),
        "{diags:?}"
    );
}

#[test]
fn an_arrow_end_with_no_definition_is_not_reported() {
    let (_d, path) = write(
        "t.ontology.gram",
        "{ kind: \"ontology\" }\n(Person)=[R]=>(Car)\n[g:Graph | R]\n",
    );
    let (_, diags) = run_path(&path);
    assert!(
        diags.iter().all(|d| d.rule != "unresolved-reference"),
        "{diags:?}"
    );
}

#[test]
fn an_unclosed_bracket_is_a_syntax_error_or_missing_token() {
    let (_d, path) = write("t.ontology.gram", "{ kind: \"ontology\" }\n[g:Graph | (A\n");
    let (code, diags) = run_path(&path);
    assert_eq!(code, 1);
    assert!(!diags.is_empty());
    assert!(
        diags
            .iter()
            .any(|d| d.rule == "syntax-error" || d.rule == "missing-token"),
        "{diags:?}"
    );
    assert!(diags.iter().all(|d| d.rule != "missing-node"));
}

#[test]
fn a_document_nested_too_deep_is_reported() {
    let depth = 300;
    let text = format!(
        "{{ kind: \"ontology\" }}\n{}(A){}\n",
        "[x | ".repeat(depth),
        "]".repeat(depth)
    );
    let (_d, path) = write("t.ontology.gram", &text);
    let (_, diags) = run_path(&path);
    assert!(
        diags.iter().any(|d| d.rule == "nesting-too-deep"),
        "{diags:?}"
    );
}

/// What the frame does with `(actor::Actor:Person)` (ADR-001 section 4): it records the double
/// colon in provenance and does not expand the shorthand, so the row's identifier is `actor`,
/// its labels are `Actor` and `Person`, and nothing is reported.
#[test]
fn the_frame_records_a_double_colon_after_an_identifier_without_expanding_it() {
    use gram_frame::LabelSep;
    let l = gram_frame::lower("(actor::Actor:Person)");
    assert!(l.diagnostics.is_empty(), "{:?}", l.diagnostics);
    let (handle, row) = l
        .frame
        .rows()
        .iter()
        .enumerate()
        .find(|(_, r)| r.id.as_deref() == Some("actor"))
        .expect("a row for actor");
    assert_eq!(row.labels, ["Actor", "Person"]);
    let prov = &l.provenance.rows()[handle];
    assert_eq!(prov.label_seps, [LabelSep::Double, LabelSep::Single]);
}

/// Two nodes with one identifier (ADR-001 section 4): the frame reports
/// `duplicate-definition`, and the command reports `duplicate-identifier` once.
#[test]
fn two_nodes_with_one_identifier_are_one_duplicate_identifier() {
    let text = "{ kind: \"ontology\" }\n(Person { a:: \"STRING\" })\n(Person { b:: \"STRING\" })\n[g:Graph | Person]\n";
    let l = gram_frame::lower(&text.replace("::", ":"));
    assert!(
        l.diagnostics
            .iter()
            .any(|d| d.code.as_str() == "duplicate-definition"),
        "{:?}",
        l.diagnostics
    );
    let (_d, path) = write("t.ontology.gram", text);
    let (code, diags) = run_path(&path);
    assert_eq!(code, 1);
    assert_eq!(
        diags
            .iter()
            .filter(|d| d.rule == "duplicate-identifier")
            .count(),
        1,
        "{diags:?}"
    );
}
