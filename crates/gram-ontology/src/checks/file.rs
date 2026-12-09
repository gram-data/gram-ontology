//! Checks on the file as a whole: the opt-in, and the syntax of each doc comment.

use std::path::Path;

use gram_diagnostics::{Diagnostic, Position, Range};
use tree_sitter::{Node, Parser as TsParser, Tree};

use crate::model::{range_of, text};

/// A file opts in with both the `*.ontology.gram` name and `kind: ontology` in the top-level
/// record. What to do when they disagree is an open question in
/// `design/exploration/EXP-002-ontology-tooling-over-the-cst.md`;
/// for now any mismatch is a warning.
pub fn check_opt_in(path: &Path, source: &str, tree: &Tree, out: &mut Vec<Diagnostic>) {
    let by_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.ends_with(".ontology.gram"));
    let by_kind = has_kind_ontology(tree.root_node(), source);

    let message = match (by_name, by_kind) {
        (true, true) | (false, false) => return,
        (true, false) => {
            "file is named *.ontology.gram but its top-level record has no `kind: ontology`"
        }
        (false, true) => {
            "top-level record has `kind: ontology` but the file is not named *.ontology.gram"
        }
    };
    out.push(diagnostic(
        "opt-in-mismatch",
        message.into(),
        whole_file(),
        "name the file `*.ontology.gram` and write `kind: \"ontology\"` in its top-level record, or neither",
    ));
}

fn has_kind_ontology(root: Node, source: &str) -> bool {
    let Some(record) = root.child_by_field_name("root") else {
        return false;
    };
    let mut cursor = record.walk();
    for property in record
        .children(&mut cursor)
        .filter(|n| n.kind() == "record_property")
    {
        let key = property.child_by_field_name("key").map(|n| text(n, source));
        let value = property
            .child_by_field_name("value")
            .map(|n| text(n, source));
        if key == Some("kind") && value.map(|v| v.trim_matches('"')) == Some("ontology") {
            return true;
        }
    }
    false
}

/// Each `doc_comment` is parsed with gramdoc. Gramdoc errors point into the host file.
pub fn check_doc_comments(node: Node, source: &str, out: &mut Vec<Diagnostic>) {
    if node.kind() == "doc_comment" {
        let mut parser = TsParser::new();
        parser
            .set_language(&tree_sitter_gramdoc::LANGUAGE.into())
            .expect("load gramdoc grammar");
        let comment = text(node, source);
        if let Some(tree) = parser.parse(comment, None) {
            if tree.root_node().has_error() {
                out.push(diagnostic(
                    "gramdoc-parse-error",
                    "doc comment is not valid gramdoc".into(),
                    range_of(node),
                    "fix the tag at the reported position inside the comment",
                ));
            }
        }
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        check_doc_comments(child, source, out);
    }
}

fn whole_file() -> Range {
    Range {
        start: Position {
            line: 0,
            character: 0,
        },
        end: Position {
            line: 0,
            character: 0,
        },
    }
}

fn diagnostic(rule: &str, message: String, range: Range, help: &str) -> Diagnostic {
    super::diagnostic(rule, message, range, Some(help.into()))
}
