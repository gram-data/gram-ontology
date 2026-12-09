---
id: SPIKE-001
title: Lowering Ontology Files with gram-frame
status: done
rfcs: [RFC-001]
created: 2026-12-09
---

# SPIKE-001: Lowering Ontology Files with gram-frame

## 1. Question

`gram-ontology check` builds its own model of a file from the tree-sitter-gram syntax tree. gram-frame (0.1.9) is the semantic layer above that tree: it resolves identifiers, reports duplicates and unresolved references, and records syntax provenance. How much of the checks RFC-001 section 5.6 requires could be taken from the frame, and what would the profile still have to supply?

## 2. Method

`harness/` is a standalone crate, outside the workspace, pinned to `gram-frame =0.1.9` (the version relate-gram pins). It lowers each file given on the command line and prints the row classes from `graph::classify` and the frame's diagnostics:

```bash
cd design/spikes/SPIKE-001-gram-frame-lowering/harness && cargo build
./target/debug/frame-spike ../../../../crates/gram-ontology/tests/fixtures/*.ontology.gram
```

The frame's diagnostics were compared with `gram-ontology check` on the `.bad` fixtures for `duplicate-identifier`, `duplicate-key` and `undefined-reference`, and the `.good` fixtures and the two examples were lowered to see what the frame accepts.

## 3. Time-box

Half a day.

## 4. Findings

1. **Dependency pins force a separate crate for now.** gram-frame 0.1.9 builds on `tree-sitter-gram 0.7.0` and `tree-sitter 0.25`. This crate uses `tree-sitter-gram 0.6.1`, `gram-data 0.6.1` and `tree-sitter 0.26`. Both link the native tree-sitter library, so they cannot share a workspace graph. Adopting the frame means moving the whole crate to tree-sitter-gram 0.7 (and probably tree-sitter 0.25, or waiting for gram-frame to follow). The gramdoc crate (`tree-sitter-gramdoc 0.3`) must be checked against that move.

2. **Universal diagnostics already cover three of our checks, at the same positions.**
   - `duplicate-key`: identical to lint's finding, with a `related` span to the first key (ours prints byte offsets instead).
   - `unresolved-member` matches `undefined-reference` on all three occurrences in `undefined-reference.bad` (6:34, 7:49, 10:44).
   - `endpoint-conflict` matches `duplicate-identifier` at the same position, both for two relationships with one bare identifier and for a node and a relationship that share a name (`duplicate-identifier.shared-name.bad`). The frame's message ("already a relationship between other endpoints") does not fit the second case, so the profile has to re-label it. Node-versus-node duplicates were not tried.
   - So `lint.rs` (merge and dedupe against lint) and the identifier and key logic in `model.rs` would be replaced by the frame, with profile messages layered on top.

3. **Gaps the profile must fill.**
   - **Bare relationship identifier vs type.** In the RFC an identifier doubles as the type. The frame sees only the identifier. `cardinality-length-mismatch.good` defines `[:PLAYS | ...]` (a label, not an identifier) and lists `PLAYS` in a Graph, and the frame reports `unresolved-member`, which our check accepts. The profile needs to resolve identifier-or-type itself. This is the real semantic seam between the frame and RFC-001 §5.1.
   - **Implicit nodes.** `(Person)=[ownsCar:OWNS]=>(Car)` with no `Person` definition yields `unresolved-reference` warnings. A profile that wants `undefined-implied-label` or error severity for these has to say so, since it cannot change universal diagnostics (ADR-007).
   - **Doc comments are not lowered.** `person.ontology.gram` and `movies.ontology.gram` have 4 doc comments each and produce no rows for them. Only explicit `[:Doc ...]` patterns appear as annotations. Provenance records the comment span (`doc_comment`), but gramdoc content (`@property`, `@language`) would still be re-parsed by us until gram-frame RFC-002 lands. `doc-comment-no-target`, `documented-property-missing` and `duplicate-doc` depend on that.
   - **Not in the frame at all:** cardinality array length, self-loop ends, implied-label cycles and ambiguity, optional identifying label, reserved `@` property names, orphaned patterns, `anonymous-doc`, `opt-in-mismatch`. These are ontology semantics and belong in a profile. Annotations (`@cardinality(...)`) are available as annotation rows, so they should be straightforward to read.

4. **Provenance is a good fit.** Label separator spans (`:` vs `::`), property separators (`key::`), arrow spans and identifier spans are recorded, which is what `misplaced-label-separator`, `relationship-double-colon` and `property-value-in-definition` currently get from the CST.

5. **Not tested here.** Behavior of `(actor::Actor:Person)` in the frame (how `::` after an identifier is represented), and whether any ontology construct gets dropped by lowering. Both should be checked before porting.

## 5. Conclusion

Adopt the frame as the base layer, in this order: (a) bump to tree-sitter-gram 0.7 and confirm the existing tests still pass on the syntax-tree model; (b) replace identifier, duplicate and unresolved logic with frame diagnostics, mapped to the profile's names and help; (c) move the ontology rules to a `Profile` (`ontology.*` codes) reading frame rows plus provenance; (d) revisit doc-comment handling when gram-frame's RFC-002 is accepted, keeping our own gramdoc reading until then. This is an ADR-sized decision (the frame as semantic layer, and the dependency move it needs), with RFC-001 as parent.
