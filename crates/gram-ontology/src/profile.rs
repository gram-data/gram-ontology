//! The ontology profile: RFC-001's identity rules over the frame (ADR-001 §2.2 step 2, §2.4).

use std::collections::BTreeMap;

use gram_frame::{Frame, Handle};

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

    /// Whether some definition is known by `name`.
    pub fn resolves(&self, name: &str) -> bool {
        self.names.contains_key(name)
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
}
