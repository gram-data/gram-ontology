# Feature Specification: `gram-ontology check` on gram-frame

**Feature Branch**: `003-gram-frame-semantic-layer`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Implement ADR-001: make `gram-ontology check` read files through gram-frame instead of `gram lint`, and run its ontology checks as a profile over the frame. Public check names, severities and the existing fixture suite stay. The command stops being a superset of `gram lint`; document that."

**Design authority**: `design/adr/ADR-001-gram-frame-semantic-layer.md` (accepted) and its parent `design/rfc/RFC-001-ontology-profile.md` (draft), with the evidence in `design/spikes/SPIKE-001-gram-frame-lowering/SPIKE.md`. The ADR and RFC win wherever this spec differs. This spec says what an author sees and what must stay true; the ADR says how the code is arranged.

**Builds on**: `specs/001-ontology-check-rfc-001/spec.md` and `specs/002-ontology-check-cleanup/spec.md`. This feature **supersedes feature 001's FR-028 and SC-007** (the command reports every `gram lint` finding under lint's names) and otherwise leaves their requirements, check names and severities as they are.

## Background

`gram-ontology check` finds the universal problems in a gram file (a syntax error, a repeated record key, a duplicate definition) by running `gram lint`, and finds ontology problems with its own reading of the syntax tree. The universal half repeats what gram-frame, the library that resolves a gram document's identifiers and reports problems with remediation text, already does and what other gram tools use. ADR-001 moves the universal half onto gram-frame and expresses the ontology checks as a profile over the frame, so one analysis serves both. An author running the command should see the same ontology findings as before; what changes is where the universal findings come from, and what they are called.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The same ontology findings after the move (Priority: P1)

An ontology author runs `gram-ontology check` on files that already work with it. Every file that was clean stays clean, and every ontology problem is still reported under the same check name, with the same severity, at the same position.

**Why this priority**: the move must not change what the checks say about a file. Everything else in this feature is secondary to that.

**Independent Test**: run the command on every file in `crates/gram-ontology/tests/fixtures/` and on `examples/pattern-rs-spike/*.ontology.gram`. Each `.good` file and each example reports nothing; each `.bad` file reports its check, with its severity and position, as before.

**Acceptance Scenarios**:

1. **Given** any existing `.good` fixture or example, **When** the command runs, **Then** it reports no diagnostics and exits 0.
2. **Given** any existing `.bad` fixture, **When** the command runs, **Then** it reports the check named in its file name, at the same severity and range, and nothing else that it did not report before, other than the universal-finding renames in story 2.
3. **Given** the check catalogue, **When** compared with the checks the command can report, **Then** every ontology check keeps its name, and a severity table remains the single place severities are set.

---

### User Story 2 - Universal problems come from the frame (Priority: P1)

An author writes a file with a universal problem: a syntax error, a missing token, a record key written twice, an identifier defined twice, or a reference to nothing. The command reports it using gram-frame's analysis, with gram-frame's remediation help, so that it agrees with every other gram tool built on the frame.

**Why this priority**: this is the point of adopting the frame, and the one place where output changes.

**Independent Test**: run the command on `duplicate-key.bad`, `duplicate-identifier.bad`, `duplicate-identifier.shared-name.bad`, `undefined-reference.bad` and a file with a syntax error; each is reported once, with help.

**Acceptance Scenarios**:

1. **Given** a record that repeats a key, **When** the command runs, **Then** one `duplicate-key` error is reported at the repeated key, with a pointer to the first one.
2. **Given** two definitions of one identifier, whether two relationships with one type or a node and a relationship sharing a name, **When** the command runs, **Then** one `duplicate-identifier` error is reported, with help that suggests an explicit identifier suited to the kind of definition at fault (feature 002 FR-008).
3. **Given** a missing bracket or parenthesis, **When** the command runs, **Then** the syntax error is reported once, as `syntax-error`, or as `missing-token` where gram-frame calls it that. The name `missing-node` is no longer used.
4. **Given** a `Graph` member, `Doc` target or bracket-form relationship member that no definition has, **When** the command runs, **Then** `undefined-reference` is reported as in feature 002, and gram-frame's own `unresolved-member` is not reported in addition.
5. **Given** a node written inside an arrow, `(Person)`, with no separate definition, **When** the command runs, **Then** gram-frame's `unresolved-reference` warning is not reported (an ontology reads it as a node whose identifier is its label).
6. **Given** a document nested more than 256 levels, **When** the command runs, **Then** `nesting-too-deep` is reported and the command still exits normally.

---

### User Story 3 - A type can stand in for an identifier (Priority: P1)

RFC-001 lets a relationship's type serve as its identifier. A file that refers to a relationship by its type, such as `[:PLAYS | (Person), (Movie), (Role)]` listed in a `Graph` as `PLAYS`, must not be told that the reference is unresolved.

**Why this priority**: it is the one place the frame's view and the RFC disagree (SPIKE-001), and a false error on valid files would make the move a regression.

**Independent Test**: `cardinality-length-mismatch.good` has this shape and reports nothing.

**Acceptance Scenarios**:

1. **Given** a relationship identified by its type and a `Graph` or `Doc` that refers to it by that type, **When** the command runs, **Then** no `undefined-reference` and no frame `unresolved-member` is reported.
2. **Given** a relationship with an explicit identifier (`ownsCar:OWNS`) and a reference to `OWNS`, **When** the command runs, **Then** `undefined-reference` is reported, as in feature 002.

---

### User Story 4 - Doc comments still work (Priority: P2)

An author documents elements with `/** ... */` comments. Checks that depend on what the comment says (`documented-property-missing`, `doc-comment-no-target`, `duplicate-doc`, `gramdoc-parse-error`) behave as before, although the frame does not yet lower doc comments.

**Why this priority**: it protects four checks while the frame lacks doc-comment support.

**Independent Test**: the fixtures for those four checks pass unchanged, and `movies.ontology.gram` and `person.ontology.gram`, which carry doc comments, report nothing.

**Acceptance Scenarios**:

1. **Given** the existing fixtures for those four checks, **When** the command runs, **Then** each reports its check as before.
2. **Given** a doc comment inside a region the frame dropped or that failed to parse, **When** the command runs, **Then** no finding is derived from it (feature 001 FR-027).

---

### User Story 5 - The change is documented and the lint link is gone (Priority: P2)

A user who knew the command as "everything `gram lint` reports, plus more" learns from the README and the agent skill that it is now built on gram-frame, which names and decides some universal findings differently, and that running `gram lint` first is not required.

**Why this priority**: the behavior change is deliberate and users need to be told.

**Independent Test**: read the README, the check catalogue and the agent skill; none promises lint's names or a superset of lint, and each names the frame.

**Acceptance Scenarios**:

1. **Given** the README, the check catalogue (`specs/001-ontology-check-rfc-001/contracts/check-command.md`) and the agent skill, **When** read, **Then** none says the command reports everything `gram lint` reports, and each lists the universal findings under the names the command now uses.
2. **Given** the agent skill's coverage test, **When** the suite runs, **Then** it passes with the updated names.

---

### Edge Cases

- A file with only a header record, an empty file, and a file that cannot be read: reported as before (`io-error` for the last).
- A definition the frame drops as a duplicate: its second copy is not checked further, and the frame's diagnostic is the only report for it (ADR-001 section 4). Whether any fixture relied on checks inside a dropped copy is confirmed during implementation.
- Two syntax errors with the same range and message: reported once (feature 002 FR-006); two at different positions: both reported.
- `(actor::Actor:Person)`: observed (ADR-001 section 4): the frame keeps identifier `actor` and labels `Actor`, `Person`, records the `::` in provenance, does not expand the shorthand and reports nothing. Two nodes sharing an identifier: the frame reports `duplicate-definition`, and the command reports one `duplicate-identifier`.
- A definition the frame drops (a repeated record key, for example) has no row, so a reference to it would look undefined; the identity lookup also takes the names of definitions found in the syntax tree, so it resolves (observed on `duplicate-key.bad`).
- Ten thousand lines: the command still finishes in under two seconds (feature 001's performance test).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The command MUST read each file through gram-frame and report the frame's universal diagnostics, and MUST NOT run `gram lint` or depend on the `gram-data` crate.
- **FR-002**: Every ontology check keeps its name, its severity (from one table), and its position as in features 001 and 002, on every existing fixture and example. This feature adds no new check.
- **FR-003**: The frame's `duplicate-definition` and `endpoint-conflict` MUST be reported as `duplicate-identifier` (error), with the help of feature 002 FR-008, and MUST NOT also be reported under the frame's own names.
- **FR-004**: The frame's `unresolved-member` MUST be reported as `undefined-reference` (error) only when no definition resolves under RFC-001's identity rules: an explicit identifier, otherwise the identifying label (node) or type (relationship). A reference that resolves MUST NOT be reported.
- **FR-005**: The frame's `unresolved-reference` warning MUST NOT be reported for a node written in an arrow.
- **FR-006**: The frame's other diagnostics (`syntax-error`, `missing-token`, `duplicate-key`, `invalid-value`, `containment-cycle`, `nesting-too-deep`) MUST be reported under the frame's own code and severity, once each, with the frame's help.
- **FR-007**: The ontology checks MUST be implemented as a profile over the frame (an `OntologyProfile` implementing the frame's `Profile` trait), with diagnostics coded `ontology.<check>`, and the command MUST print the public check name without the prefix.
- **FR-008**: Identity resolution (FR-004) MUST be one lookup built once per file and shared by every check that needs it.
- **FR-009**: Doc comments MUST continue to be read with gramdoc, and the four checks that depend on their content MUST behave as before.
- **FR-010**: Text and JSON output MUST keep their existing shapes; only the names of universal findings change (`missing-node` becomes `missing-token`; `duplicate-element` becomes `duplicate-identifier` for ontology files).
- **FR-011**: The dependency set MUST be `gram-frame =0.1.9`, the `tree-sitter` and `tree-sitter-gram` versions it uses, and `gram-diagnostics 0.7`, with `tree-sitter-gramdoc 0.3` unchanged.
- **FR-012**: The README, the check catalogue, the agent skill and the lint-superset test MUST be updated so that nothing promises lint's names or a superset of lint (story 5).
- **FR-013**: The repository MUST pass `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.

### Key Entities

- **Frame**: gram-frame's flat table of rows (identifier, labels, properties, members) for one file, with provenance and universal diagnostics.
- **Ontology profile**: the checks RFC-001 §5.6 requires, reading the frame and provenance.
- **Identity lookup**: the per-file map from a name to the definition it refers to, built under RFC-001's identity rules.
- **Public check name**: the stable name an author sees, held in one severity table.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All existing tests other than the lint-superset test pass unchanged, except for changes to the names `missing-node` and `duplicate-element` where tests mention them.
- **SC-002**: Every `.good` fixture and both examples report zero diagnostics; every `.bad` fixture reports exactly its check's findings and no frame-named duplicates of them.
- **SC-003**: No run reports two diagnostics with the same check name, range and message.
- **SC-004**: The command no longer links `gram-data`, and `cargo tree` shows one copy each of `tree-sitter` and `tree-sitter-gram`.
- **SC-005**: A 10,000-line ontology file is checked in under two seconds.
- **SC-006**: A reader of the README, the check catalogue or the agent skill cannot conclude that the command reports `gram lint`'s findings or names.

## Assumptions

- **Public names stay** (ADR-001 section 2.2): the dotted `ontology.<check>` form is internal to the profile. Publishing it is an open question in the ADR and out of scope here.
- **Severities** of the frame's own diagnostics are the frame's. Feature 001's severity table covers ontology checks only.
- **`gram-data` removal** follows from ADR-001: no release of it resolves alongside the frame.
- **Lint superset retired**: feature 001 FR-028 and SC-007 and the test `tests/superset.rs` are superseded; the test is removed or replaced by one that checks the command against the frame.
- **Order of work** follows ADR-001 section 2.6, in separate commits: dependencies and universal findings, then the profile and identity lookup, then moving checks off the hand-built model as far as the frame and provenance allow.
- **Doc comments** stay on the gramdoc path until gram-frame lowers them; reading them from rows is a later feature.
- **Scope**: one file at a time (feature 001 A5); no new checks; no change to RFC-001 or the ADR.
