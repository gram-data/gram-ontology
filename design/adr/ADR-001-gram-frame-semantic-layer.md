---
id: ADR-001
title: gram-frame as the Semantic Layer, with the Ontology Checks as a Profile
status: accepted
rfcs: [RFC-001]
created: 2026-12-09
---

# ADR-001: gram-frame as the Semantic Layer, with the Ontology Checks as a Profile

## 1. Context

`gram-ontology check` reads an `*.ontology.gram` file in two steps. It parses the text with `tree-sitter-gram`, which gives a concrete syntax tree (CST) of every token and comment. It then walks that tree to build its own model of the file (`crates/gram-ontology/src/model.rs`, about 830 lines): definitions, identifiers, labels, record entries, annotations, `Graph` membership and doc comments. A second path runs `gram lint` as a library (`gram-data`) and merges its findings in, so that the command reports a superset of lint.

Much of that model repeats work any consumer of gram needs. Resolving identifiers across a whole document, finding a repeated record key and finding a reference to nothing are universal gram semantics, not ontology rules. `gram-frame` is the library that provides them: it lowers the CST into a flat table of rows (`id`, `labels`, `props`, `members`), reports universal diagnostics with remediation text, records a span for every token (provenance), and offers a `Profile` trait for rules that a consumer layers on top. `relate-gram`, the loader between gram files and the Relate database, reads gram this way.

SPIKE-001 lowered the project's fixtures and examples with gram-frame 0.1.9 and compared the result with the current checker. Four findings drive this decision.

- gram-frame's `duplicate-key`, `unresolved-member` and `endpoint-conflict` fall at the same positions as this command's `duplicate-key`, `undefined-reference` and `duplicate-identifier`.
- The frame knows an element only by its identifier. RFC-001 lets a relationship's type serve as its identifier, so the frame reports `PLAYS` as unresolved in a fixture that the command accepts.
- The frame does not lower doc comments (its RFC on lowering doc comments to annotation rows is in review), so the content of `@property`, `@language` and the other gramdoc tags is not in any row.
- gram-frame 0.1.9 depends on `tree-sitter 0.25` and `tree-sitter-gram =0.7.0`. This crate depends on `tree-sitter 0.26`, `tree-sitter-gram 0.6.1` and `gram-data 0.6.1`. Each of these crates links the native tree-sitter library, and Cargo allows one copy per build, so the two sets cannot coexist. No release of `gram-data` resolves alongside the frame: 0.5 and 0.6.1 pin older `tree-sitter` versions, 0.7.0 requires `tree-sitter ^0.26`, and 0.7.1 requires a `tree-sitter-gram` newer than the frame's exact pin.

RFC-001 (§5.6) specifies the checks a conforming tool makes, and its goals include checks that other gram tools can share and a profile that a later gram schema can be distilled from.

## 2. Decision

### 2.1 Dependencies

The command depends on `gram-frame` with an exact pin (`=0.1.9`), as `relate-gram` does while the library is 0.x, so every frame upgrade is a deliberate pull request. It takes the frame's own versions of `tree-sitter` (0.25) and `tree-sitter-gram` (`=0.7.0`) for the CST it still walks, and `gram-diagnostics 0.7` for output. `tree-sitter-gramdoc 0.3` is unchanged. `gram-data` is removed.

### 2.2 Layers

A file is read in three steps, each owning one kind of rule.

1. **Lowering.** `gram_frame::lower` produces the frame, its provenance and the universal diagnostics. These cover syntax errors, duplicate definitions, repeated keys, invalid values, unresolved references, endpoint conflicts, containment cycles and the nesting limit. The command no longer re-derives any of them.
2. **The ontology profile.** An `OntologyProfile` in this crate implements `gram_frame::Profile`. It reads rows, the derived graph classes and provenance, and holds every check specific to RFC-001: identity (explicit identifiers, the type serving as an identifier), `Graph` membership, label conventions, cardinality and other annotations, property declarations, and `Doc` rules. Its diagnostics are `ProfileDiagnostic` values, whose codes carry the dotted form the `Profile` contract requires, `ontology.<check>`, and whose `help` is always set. The presentation step converts each into a `gram_diagnostics::Diagnostic`: the code becomes the public check name and the rule's severity from the table below, the byte span becomes a 0-based line and UTF-16 character range, and `help` and related locations carry over.
3. **Presentation.** The command merges lowering and profile diagnostics, orders them by position and prints them. One table maps each diagnostic to its public check name and severity. Public names stay as they are today (`duplicate-identifier`, `undefined-reference`, and so on), so the `ontology.` prefix is dropped on output and the check catalogue, the fixtures' names and the agent skill keep their wording.

### 2.3 Where the frame's universal diagnostics are translated

Most frame diagnostics are passed through under the frame's own code and severity (`syntax-error`, `missing-token`, `duplicate-key`, `invalid-value`, `containment-cycle`, `nesting-too-deep`). Three are given ontology meaning, because RFC-001 assigns them a specific reading.

- `duplicate-definition` and `endpoint-conflict` are reported as `duplicate-identifier` (an error, as RFC-001 §5.6 states), with help that fits the kind of definition at fault: a relationship type used between different pairs of nodes, or a node and a relationship sharing a name.
- `unresolved-member` is reported as `undefined-reference` (an error) only when the profile, applying RFC-001's identity rules, also finds no definition.
- `unresolved-reference`, the frame's warning that an implicit node was created, is not reported. In an ontology a node written inside an arrow, `(Person)`, is a node whose identifier and identifying label are the same name, so no definition is implied that the author did not write. The command does not report undefined arrow ends today: the model collects references from `Graph` members, `Doc` targets and the members of bracket-form relationships (`[:R | A, D]`), and `undefined-reference` is reported for those. That scope is unchanged.

### 2.4 Identity is resolved by the profile

The frame resolves identifiers. The profile resolves RFC-001 identity: a reference among a pattern's elements may name a node by its identifying label or a relationship by its type, in addition to an explicit identifier. The profile builds this lookup from frame rows and labels once per file, and every check that needs it (graph membership, `Doc` and annotation targets, relationship ends, implied labels) shares that lookup. A frame `unresolved-member` that the lookup resolves is dropped.

### 2.5 Doc comments stay on the CST until the frame lowers them

The profile reads each doc comment's text from its provenance span (`doc_comment`) and parses it with `tree-sitter-gramdoc`, as `model.rs` does today. The checks that depend on gramdoc content (`documented-property-missing`, `doc-comment-no-target`, `duplicate-doc`, `gramdoc-parse-error`) therefore keep working unchanged. When gram-frame lowers doc comments to annotation rows, these checks read the rows instead and the second parse is removed.

### 2.6 Order of work

Each step keeps the existing test suite passing, and a step that is too large to review as one pull request is split.

1. Move the dependency set (2.1), replace `gram-data` lint with frame diagnostics (2.2 step 1 and 2.3), and adapt `model.rs` to the 0.25 and 0.7.0 APIs, still building its own model. The dependency move and the adaptation can be separate pull requests.
2. Introduce `OntologyProfile` and the identity lookup (2.4), and move the identity checks onto it.
3. Move the remaining checks from the hand-built model onto rows and provenance, one check family at a time, and delete the parts of `model.rs` that are no longer read.

## 3. Alternatives Considered

- **Keep the hand-built CST model and `gram lint`.** Rejected: identifier resolution, duplicate detection and reference checking stay implemented a second time, with no shared diagnostics, and no provenance beyond what `model.rs` records itself. The project would remain on a grammar version that gram-frame, and so `relate-gram`, has moved past.
- **Wait for gram-frame to move to `tree-sitter 0.26` so `gram-data` can stay.** Rejected: there is no date for it, and gram-frame pins `tree-sitter-gram` exactly. Keeping `gram lint` beside the frame would also run two analyses over every file and report overlapping findings under two sets of names.
- **Run `gram lint` as a subprocess to keep lint's findings.** Rejected: `gram-ontology check` is documented to need neither `gram` nor a prior lint run, and a subprocess would add an installation requirement and a second parse.
- **Run the frame through its command-line tool and read its JSON.** Rejected: the profile needs rows and provenance with byte spans, which the library gives directly and the command's output gives only partly.
- **Implement the checks inside gram-frame.** Rejected: gram-frame keeps its semantic layer free of consumer policy, and a profile is the extension point its ADR-007 provides. Ontology rules are specific to one kind of gram file.
- **Publish dotted codes (`ontology.duplicate-identifier`).** Rejected for now: the check names appear in the README, the check catalogue, the agent skill and every fixture, and nothing outside this command consumes the prefix. Whether to publish them is left open (4).
- **Drop the direct `tree-sitter` dependency and read only frame rows and provenance.** Rejected for now: doc comments are not rows (2.5), and the gramdoc parse needs the comment's text from the CST. Once the frame lowers doc comments, step 3 of 2.6 removes the direct dependency if nothing else needs it.
- **Move the model onto the frame in one step.** Rejected: the model is 830 lines tied to 52 tests; moving it check family by family lets each step be reviewed against the same fixtures.

## 4. Consequences

- **The command no longer reports a superset of `gram lint`.** `syntax-error` and `duplicate-key` keep their names. `missing-node` becomes the frame's `missing-token`, and `duplicate-element` becomes `duplicate-identifier` for ontology files. The README, the check catalogue in `specs/001-ontology-check-rfc-001/contracts/check-command.md` (which this decision supersedes where it promises lint's names), the agent skill and RFC-001 §5.6's remark about lint all need the same update.
- **Lint and this command no longer share an analysis.** A file that passes `gram lint` may fail `gram-ontology check` for a universal problem lint does not detect, and the reverse. The README states that `gram-ontology check` is built on gram-frame and that running `gram lint` first is not required.
- **Frame upgrades are deliberate.** The exact pin means each gram-frame release, and the tree-sitter version it carries, is reviewed in its own pull request. This crate follows the frame's tree-sitter version, not the other way round.
- **Two readings of doc comments coexist** until gram-frame lowers them, and the gramdoc parse is repeated per comment. Giving gram-frame the ontology `Doc` shape as input to its RFC-002 is follow-up work.
- **Two cases are untested** and must be checked before step 3: how the frame represents `::` directly after a node identifier (`(actor::Actor:Person)`), and whether it reports a clash between two nodes that share an identifier. SPIKE-001 covers relationships and a node and relationship sharing a name.
- **Limits and error behavior come from the frame.** A pattern nested more than 256 levels is dropped with `nesting-too-deep`. An element the frame drops is absent from the rows the profile reads, so a duplicate definition that the frame drops has its record, labels and annotations unchecked, where today's model walks both copies. The frame's diagnostic is the only report for the dropped copy. Whether any fixture relies on a check firing inside a dropped duplicate has to be confirmed before step 2.
- **Open:** whether to publish dotted `ontology.*` codes, and whether a plugin interface for external profiles in gram-frame's command line would make the `Profile` implementation reachable from `gram-frame check --profile ontology`. gram-frame's built-in list is closed today.

## 5. Related

- RFCs: RFC-001
- Spikes: SPIKE-001 (lowering ontology files with gram-frame)
