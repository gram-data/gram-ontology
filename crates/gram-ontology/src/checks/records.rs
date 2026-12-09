//! Record checks, read from the frame's property provenance (ADR-001 section 2.2).

use gram_diagnostics::Diagnostic;
use gram_frame::{LabelSep, PropProvenance, Row};

use super::diagnostic;
use crate::frame::LineIndex;

/// A `Doc` holds the semantic half of a definition and a `Graph` holds model-level fields; both
/// are written as values, not as property declarations, so their records are not checked.
fn is_definition(row: Option<&Row>) -> bool {
    row.is_some_and(|r| !matches!(r.labels.first().map(String::as_str), Some("Graph" | "Doc")))
}

pub fn check(rows: &[Row], props: &[PropProvenance], index: &LineIndex, out: &mut Vec<Diagnostic>) {
    // Row 0 is the document. A property annotation such as `@unique(title)` has no separator
    // token; it is not a record entry.
    for prop in props
        .iter()
        .filter(|p| p.row != 0 && !p.sep_span.is_empty() && is_definition(rows.get(p.row as usize)))
    {
        let range = index.range(&(prop.key_span.start..prop.value_span.end));
        if prop.sep == LabelSep::Single {
            out.push(diagnostic(
                "property-value-in-definition",
                format!(
                    "`{}: value` looks like a value where a property declaration belongs",
                    prop.key
                ),
                range.clone(),
                Some(format!("declare the property with `{}:: type`", prop.key)),
            ));
        }
        if prop.key.starts_with('@') {
            out.push(diagnostic(
                "reserved-property-name",
                format!(
                    "property names cannot begin with `@`; `{}` is reserved for metadata",
                    prop.key
                ),
                range,
                None,
            ));
        }
    }
}
