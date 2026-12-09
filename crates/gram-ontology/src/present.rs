//! Merging the frame's universal diagnostics with the ontology checks, and naming them the way
//! this command does (ADR-001 §2.3).

use gram_diagnostics::{Diagnostic, Range};
use gram_frame::{Code, Lowering};

use crate::checks::diagnostic;
use crate::frame::{frame_diagnostic, LineIndex};
use crate::profile::IdentityLookup;

/// `outer` covers the start of `inner`.
fn covers_start(outer: &Range, inner: &Range) -> bool {
    let key = |p: &gram_diagnostics::Position| (p.line, p.character);
    key(&outer.start) <= key(&inner.start) && key(&inner.start) <= key(&outer.end)
}

fn has(ontology: &[Diagnostic], rule: &str, range: &Range) -> bool {
    ontology
        .iter()
        .any(|d| d.rule == rule && covers_start(&d.range, range))
}

/// The frame's diagnostics, translated, plus the ontology checks, each finding once and in
/// file order.
pub fn present(
    source: &str,
    lowering: &Lowering,
    lookup: &IdentityLookup,
    ontology: Vec<Diagnostic>,
) -> Vec<Diagnostic> {
    let index = LineIndex::new(source);
    let mut out: Vec<Diagnostic> = Vec::new();
    for d in &lowering.diagnostics {
        let mapped = frame_diagnostic(d, &index);
        match d.code {
            Code::SyntaxError
            | Code::MissingToken
            | Code::DuplicateKey
            | Code::InvalidValue
            | Code::ContainmentCycle
            | Code::NestingTooDeep => out.push(mapped),
            Code::DuplicateDefinition | Code::EndpointConflict => {
                if !has(&ontology, "duplicate-identifier", &mapped.range) {
                    out.push(diagnostic(
                        "duplicate-identifier",
                        mapped.message,
                        mapped.range,
                        mapped.help,
                    ));
                }
            }
            Code::UnresolvedMember => {
                let name = source
                    .get(d.span.clone())
                    .unwrap_or_default()
                    .trim_matches('`');
                if !lookup.resolves(name) && !has(&ontology, "undefined-reference", &mapped.range) {
                    out.push(diagnostic(
                        "undefined-reference",
                        format!("`{name}` is not the identifier of any definition"),
                        mapped.range,
                        mapped.help,
                    ));
                }
            }
            // An ontology reads a node written in an arrow as a definition by that name.
            Code::UnresolvedReference => {}
        }
    }
    out.extend(ontology);
    dedupe(&mut out);
    out.sort_by_key(|d| (d.range.start.line, d.range.start.character));
    out
}

/// A finding with the same rule, range and message as an earlier one is dropped.
fn dedupe(findings: &mut Vec<Diagnostic>) {
    type Key = (String, String, (u32, u32, u32, u32));
    let mut seen: Vec<Key> = Vec::new();
    findings.retain(|d| {
        let key = (
            d.rule.clone(),
            d.message.clone(),
            (
                d.range.start.line,
                d.range.start.character,
                d.range.end.line,
                d.range.end.character,
            ),
        );
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
}
