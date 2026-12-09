//! The ontology profile: RFC-001's identity rules over the frame (ADR-001 §2.2 step 2, §2.4).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gram_diagnostics::{Diagnostic, Severity as OutSeverity};
use gram_frame::{Frame, Handle, Profile, ProfileContext, ProfileDiagnostic, Severity};
use tree_sitter::{Parser as TsParser, Tree};

use crate::checks;
use crate::frame::LineIndex;
use crate::model;

/// The profile's own namespace for diagnostic codes (ADR-007 section 2.2).
const NAMESPACE: &str = "ontology.";

/// The per-file map from a name to the rows it can refer to. A row is known by its explicit
/// identifier; without one, by its identifying label (a node) or its type (a relationship),
/// which is the row's first label. Built once per file; every check that resolves a name uses
/// it.
pub struct IdentityLookup {
    names: BTreeMap<String, Vec<Handle>>,
}

impl IdentityLookup {
    pub fn from_frame(frame: &Frame) -> Self {
        let mut names: BTreeMap<String, Vec<Handle>> = BTreeMap::new();
        for (handle, row) in frame.rows().iter().enumerate().skip(1) {
            let name = match (&row.id, row.labels.first()) {
                (Some(id), _) => Some(id.clone()),
                (None, Some(label)) => Some(label.trim_end_matches('?').to_string()),
                (None, None) => None,
            };
            if let Some(name) = name {
                names.entry(name).or_default().push(handle as Handle);
            }
        }
        IdentityLookup { names }
    }

    /// Also know `name`: a definition the frame dropped (for example one with a repeated record
    /// key) has no row, but the author still wrote it, so a reference to it resolves.
    pub fn add(&mut self, name: &str) {
        self.names.entry(name.to_string()).or_default();
    }

    /// Whether some definition is known by `name`.
    pub fn resolves(&self, name: &str) -> bool {
        self.names.contains_key(name)
    }
}

/// The checks RFC-001 section 5.6 requires of an ontology file, as a profile over the frame.
/// They read the file's definitions, graphs and `Doc`s (still built from the syntax tree, since
/// the frame does not lower doc comments), resolving names with the shared identity lookup.
pub struct OntologyProfile {
    path: PathBuf,
    tree: Option<Tree>,
    model: Option<model::Model>,
    lookup: IdentityLookup,
}

impl OntologyProfile {
    /// Reads `source` once: the syntax tree and model for the checks, and the identity lookup
    /// from the frame's rows plus every definition the model found.
    pub fn new(path: &Path, source: &str, frame: &Frame) -> Self {
        let mut parser = TsParser::new();
        parser
            .set_language(&tree_sitter_gram::LANGUAGE.into())
            .expect("load gram grammar");
        let tree = parser.parse(source, None);
        let model = tree.as_ref().map(|t| model::build(t, source));
        let mut lookup = IdentityLookup::from_frame(frame);
        if let Some(model) = &model {
            for def in &model.defs {
                lookup.add(&def.identifier);
            }
            for id in &model.pattern_identifiers {
                lookup.add(id);
            }
        }
        OntologyProfile {
            path: path.to_path_buf(),
            tree,
            model,
            lookup,
        }
    }

    pub fn lookup(&self) -> &IdentityLookup {
        &self.lookup
    }
}

impl Profile for OntologyProfile {
    fn name(&self) -> &'static str {
        "ontology"
    }

    fn check(&self, ctx: &ProfileContext<'_>) -> Vec<ProfileDiagnostic> {
        let source = ctx.src();
        let (Some(tree), Some(model)) = (&self.tree, &self.model) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        checks::file::check_opt_in(&self.path, source, tree, &mut found);
        checks::file::check_doc_comments(tree.root_node(), source, &mut found);
        let index = LineIndex::new(source);
        found.extend(checks::run(
            model,
            &self.lookup,
            ctx.frame().rows(),
            ctx.provenance(),
            &index,
        ));

        found
            .into_iter()
            .map(|d| {
                let start = index.offset(&d.range.start);
                let end = index.offset(&d.range.end);
                ctx.diagnostic(
                    format!("{NAMESPACE}{}", d.rule),
                    match d.severity {
                        OutSeverity::Error => Severity::Error,
                        _ => Severity::Warning,
                    },
                    start..end,
                    d.message,
                    d.help.unwrap_or_default(),
                )
            })
            .collect()
    }
}

/// A profile diagnostic as this command's diagnostic: the public check name (the code without
/// the namespace), its severity from the one table, and the range of its span.
pub fn public_diagnostic(d: &ProfileDiagnostic, index: &LineIndex) -> Diagnostic {
    let rule = d.code.strip_prefix(NAMESPACE).unwrap_or(&d.code);
    Diagnostic {
        severity: checks::severity(rule),
        rule: rule.into(),
        message: d.message.clone(),
        range: index.range(&d.span),
        code: None,
        help: (!d.help.is_empty()).then(|| d.help.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(src: &str) -> IdentityLookup {
        IdentityLookup::from_frame(&gram_frame::lower(src).frame)
    }

    #[test]
    fn a_relationship_type_is_an_identifier_when_there_is_no_explicit_one() {
        let l = lookup("(A)\n(B)\n[:PLAYS | (A), (B)]");
        assert!(l.resolves("PLAYS"));
    }

    #[test]
    fn an_explicit_identifier_is_the_name() {
        let l = lookup("(Person)\n(Car)\n(Person)=[ownsCar:OWNS]=>(Car)");
        assert!(l.resolves("ownsCar"));
        assert!(!l.resolves("OWNS"));
        assert!(l.resolves("Person"));
    }

    #[test]
    fn a_node_is_known_by_its_identifier() {
        let l = lookup("(actor:Actor:Person)");
        assert!(l.resolves("actor"));
        assert!(!l.resolves("Actor"));
    }

    #[test]
    fn a_graph_is_known_by_its_identifier() {
        let l = lookup("(A)\n[g:Graph | A]");
        assert!(l.resolves("g"));
    }

    #[test]
    fn the_profile_reports_checks_under_the_namespace_and_the_public_name_drops_it() {
        let src = "{ kind: \"ontology\" }\n(A)\n";
        let lowering = gram_frame::lower(src);
        let profile = OntologyProfile::new(Path::new("t.ontology.gram"), src, &lowering.frame);
        let ctx = ProfileContext::new(src, &lowering);
        let found = profile.check(&ctx);
        let orphan = found
            .iter()
            .find(|d| d.code == "ontology.orphaned-pattern")
            .expect("A is listed by no graph");
        assert!(!orphan.help.is_empty());
        let public = public_diagnostic(orphan, &LineIndex::new(src));
        assert_eq!(public.rule, "orphaned-pattern");
        assert_eq!(public.range.start.line, 1);
    }

    #[test]
    fn a_definition_the_frame_dropped_still_resolves() {
        let src = "(Person { k: 1, k: 2 })\n[g:Graph | Person]";
        let lowering = gram_frame::lower(src);
        assert!(!IdentityLookup::from_frame(&lowering.frame).resolves("Person"));
        let profile = OntologyProfile::new(Path::new("t.ontology.gram"), src, &lowering.frame);
        assert!(profile.lookup().resolves("Person"));
    }
}
