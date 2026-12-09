//! The `::` separator checks, read from the frame's label-separator provenance (ADR-001
//! section 2.2). A node reads `::` only directly after its identifier; a relationship never.

use gram_diagnostics::Diagnostic;
use gram_frame::{LabelSep, Provenance, Row, Spelling};

use super::diagnostic;
use crate::frame::LineIndex;

pub fn check(rows: &[Row], provenance: &Provenance, index: &LineIndex, out: &mut Vec<Diagnostic>) {
    for (handle, row) in rows.iter().enumerate().skip(1) {
        let Some(prov) = provenance.row(handle as u32) else {
            continue;
        };
        // A `Graph` or `Doc` is not a node or relationship definition.
        if matches!(
            row.labels.first().map(String::as_str),
            Some("Graph" | "Doc")
        ) {
            continue;
        }
        let doubles = prov
            .label_seps
            .iter()
            .zip(&prov.label_sep_spans)
            .enumerate()
            .filter(|(_, (sep, _))| **sep == LabelSep::Double);
        match prov.spelling {
            Spelling::Node => {
                for (i, (_, span)) in doubles {
                    if !(i == 0 && row.id.is_some()) {
                        out.push(diagnostic(
                            "misplaced-label-separator",
                            "`::` is only read directly after a node's identifier; use `:` here"
                                .into(),
                            index.range(span),
                            Some("use a single `:` here, or move the `::` so that it directly follows the node's identifier".into()),
                        ));
                    }
                }
            }
            Spelling::Arrow | Spelling::Bracket => {
                for (_, (_, span)) in doubles {
                    out.push(diagnostic(
                        "relationship-double-colon",
                        "a relationship has one type and no implied labels, so `::` is not used; write `:`"
                            .into(),
                        index.range(span),
                        Some("write a single `:` before the relationship's type".into()),
                    ));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(src: &str) -> Vec<String> {
        let lowering = gram_frame::lower(src);
        let mut out = Vec::new();
        check(
            lowering.frame.rows(),
            &lowering.provenance,
            &LineIndex::new(src),
            &mut out,
        );
        out.into_iter().map(|d| d.rule).collect()
    }

    #[test]
    fn double_colon_after_the_identifier_is_the_shorthand() {
        assert!(found("(Actor::Person)").is_empty());
        assert!(found("(actor::Actor:Person)").is_empty());
    }

    #[test]
    fn double_colon_elsewhere_in_a_node_is_misplaced() {
        assert_eq!(
            found("(actor:Actor::Person)"),
            ["misplaced-label-separator"]
        );
    }

    #[test]
    fn double_colon_in_a_relationship_is_reported_for_arrows_and_brackets() {
        assert_eq!(
            found("(A)\n(B)\n(A)-[OWNS::X]->(B)"),
            ["relationship-double-colon"]
        );
        assert_eq!(
            found("(A)\n(B)\n[OWNS::X | (A), (B)]"),
            ["relationship-double-colon"]
        );
    }

    #[test]
    fn a_graph_is_not_checked() {
        assert!(found("(A)\n[g::Graph | A]").is_empty());
    }
}
