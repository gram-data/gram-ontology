# Tasks: `gram-ontology check` on gram-frame

**Input**: `specs/003-gram-frame-semantic-layer/` (spec.md, plan.md, research.md, data-model.md, contracts/, quickstart.md). Design authority: ADR-001. Tests come first where a behavior is new; the golden file (T002) guards every step. Paths are relative to the repository root; `C` is `crates/gram-ontology`.

**Order of work** follows ADR-001 section 2.6: dependencies and universal findings (Phases 2-3), then the profile and identity lookup (Phase 4), then moving families off the CST model (Phase 8, as far as the data allows).

## Phase 1: Setup

- [x] T001 Run `cargo test --workspace` on the branch and record the baseline (52 tests passing).
- [x] T002 [US1] Before any code change, generate a golden record of the current output: run the existing binary with `--json` over every file in `C/tests/fixtures/` and over `examples/pattern-rs-spike/*.ontology.gram`, and write one line per diagnostic (`file rule severity line col end_line end_col`) to `C/tests/golden.txt`. Add `C/tests/golden.rs` that recomputes the same lines and compares them with the file. Ontology checks compare the full range. The rules inherited from `gram lint` (`syntax-error`, `missing-node`, `duplicate-key`, `duplicate-element`) compare rule (after the renames), severity and start line and column only, since the frame and lint may end a span differently. The only renames allowed are those of spec FR-010 (an explicit list in the test: `missing-node` to `missing-token`, `duplicate-element` dropped when a `duplicate-identifier` has the same start).

## Phase 2: Foundational (blocks every story)

- [x] T003 In `C/Cargo.toml` set the dependency set of spec FR-011: remove `gram-data`; add `gram-frame = "=0.1.9"`; `tree-sitter = "0.25"`; `tree-sitter-gram = "=0.7.0"`; `gram-diagnostics = "0.7"`; keep `tree-sitter-gramdoc = "0.3"`. Keep `src/lint.rs` compiling by replacing its `gram_data::lint` call with the frame's own diagnostics through a minimal conversion (a byte span to a `Range`; the full `frame.rs` of T004 refines it), so syntax errors and repeated keys are still reported. Fix every compile error from the tree-sitter 0.25 and gram-diagnostics 0.7 API (in `src/model.rs`, `src/main.rs`, `src/checks/`) without changing behavior. `cargo test --workspace` must pass except `tests/superset.rs` (comparing against lint, which this task removes) and the lint-merge unit tests; `check.rs`, `output.rs` and the golden test must pass.
- [x] T004 [P] Create `C/src/frame.rs`: `lower_file(source) -> Lowering` (calls `gram_frame::lower`), a `LineIndex` built from the source that converts a byte span to a `gram_diagnostics::Range` (0-based line, UTF-16 character), and `frame_diagnostic(&Diagnostic, &LineIndex) -> gram_diagnostics::Diagnostic` carrying the frame's code, severity, message, help and `related`. Unit tests: a span after a non-ASCII character, a span at end of file, a span on a line with CRLF.
- [x] T005 Add `C/tests/frame.rs` with two observation tests (research R6): lower `(actor::Actor:Person)` and two nodes sharing an identifier with `gram_frame::lower` and assert what the frame reports; then update the matching edge-case lines in `specs/003-gram-frame-semantic-layer/spec.md` to state what was observed.

## Phase 3: User Story 2 - Universal problems come from the frame (P1)

**Independent test**: `duplicate-key.bad`, `duplicate-identifier.bad`, `duplicate-identifier.shared-name.bad`, `undefined-reference.bad` and a syntax-error file are each reported once, with help, and nothing is named `missing-node` or `duplicate-element`.

- [x] T006 [US2] Create `C/src/present.rs`: `present(frame_diags, profile_diags) -> Vec<Diagnostic>`. Pass through `syntax-error`, `missing-token`, `duplicate-key`, `invalid-value`, `containment-cycle`, `nesting-too-deep`; report `duplicate-definition` and `endpoint-conflict` as `duplicate-identifier` (error) with help chosen by the kind of definition at fault (reuse the existing help logic in `C/src/checks/identity.rs`); drop `unresolved-reference`; drop `unresolved-member` here (T013 reports `undefined-reference`); drop any two diagnostics with the same rule, range and message; order by position. Unit tests for each mapping and for the dedupe.
- [x] T007 [US2] In `C/src/main.rs` `check_source`, call `frame::lower_file` and `present::present` in place of `lint::lint` and `lint::merge`; delete `C/src/lint.rs` and its tests; a finding identical in rule and range to a CST-check finding (for example `duplicate-identifier`) is kept once.
- [x] T008 [US2] Replace `C/tests/superset.rs` with `C/tests/frame.rs` additions: for each fixture and example, every diagnostic of `gram_frame::lower` appears in the command's output under its translated name at the same range (except the dropped `unresolved-reference` and `unresolved-member`); delete `superset.rs`.
- [x] T009 [US2] Update tests that name lint's findings: `C/tests/check.rs` and `C/tests/output.rs` accept `missing-token` where they accept `missing-node`.
- [x] T010 [P] [US2] Add a test in `C/tests/frame.rs` that an arrow end `(Person)=[R]=>(Car)` with no definition of `Person` or `Car` reports no `unresolved-reference` (FR-005), and a test for an unclosed bracket (output names `syntax-error` or `missing-token`, never `missing-node`, exit status 1) and for a document nested 257 levels deep (`nesting-too-deep`, no crash).

## Phase 4: User Story 3 - A type can stand in for an identifier (P1)

**Independent test**: `cardinality-length-mismatch.good` reports nothing; `undefined-reference.bad` still reports its three references.

- [x] T011 [US3] Create `C/src/profile.rs` with the identity lookup of data-model.md: build `BTreeMap<String, Vec<Handle>>` once per file from frame rows (explicit identifier; otherwise a node's first label, a relationship's type), plus `Graph` and `Doc` pattern identifiers. Unit tests: type as identifier, explicit identifier hides the type, two rows under one name.
- [x] T012 [US3] In `C/src/profile.rs` add `OntologyProfile` implementing `gram_frame::Profile` (name `ontology`): `check` builds the lookup, runs the existing CST-based checks over `ctx.src()` (one tree-sitter parse, as `check_source` does), and returns `ProfileDiagnostic`s coded `ontology.<check>` with non-empty help (add a one-line help to any warning that has none). `ProfileDiagnostic.span` is a byte range while the CST checks produce `gram_diagnostics::Range`: give `LineIndex` (T004) the inverse conversion from a `Range` to a byte range, and keep the original `Range` alongside so presentation does not round-trip. `check_opt_in` and `check_doc_comments` from `src/main.rs` run inside the profile too. Unit test: the profile on a small ontology returns the same checks the CST path returned.
- [x] T013 [US3] Derive `undefined-reference` from the frame: a frame `unresolved-member` becomes `undefined-reference` only when the lookup does not resolve its name (message and help as feature 002 FR-004); remove the duplicate CST computation in `C/src/checks/identity.rs` once `C/tests/golden.rs`, `identity.rs` and `frame.rs` agree. Derive `duplicate-identifier` from the frame's `duplicate-definition` and `endpoint-conflict` the same way, and remove the CST copy once tests agree; keep the CST copy for any case the frame does not report (recorded in T005).
- [x] T014 [US3] Make `check_source` call the profile through `present::present`: ontology diagnostics pass through the public-name table (strip `ontology.`), severities from the single table in `C/src/checks/mod.rs`.

## Phase 5: User Story 4 - Doc comments still work (P2)

- [x] T015 [US4] Confirm that the four doc-comment checks (`documented-property-missing`, `doc-comment-no-target`, `duplicate-doc`, `gramdoc-parse-error`) still run from the profile through the gramdoc path and that the existing fixtures for them pass unchanged; add a test that a doc comment inside a region that failed to parse yields no finding (feature 001 FR-027).

## Phase 6: User Story 1 - Same ontology findings (P1)

- [x] T016 [US1] Run `C/tests/golden.rs` against the finished pipeline; fix any difference other than the allowed renames; confirm `examples/pattern-rs-spike/*.ontology.gram` and every `.good` fixture report nothing, and that `C/tests/perf.rs` still passes (SC-005).

## Phase 7: User Story 5 - Documentation (P2)

- [x] T017 [P] [US5] Update `README.md`: state that the command is built on gram-frame, drop "plus everything `gram lint` reports" and lint's names, list the universal findings under their current names, and say that running `gram lint` first is not required.
- [x] T018 [P] [US5] Update `specs/001-ontology-check-rfc-001/contracts/check-command.md` to the new catalogue (the contract in `specs/003-gram-frame-semantic-layer/contracts/check-command.md` is the target) and add a note at the top of `specs/001-ontology-check-rfc-001/spec.md` that FR-028 and SC-007 are superseded by feature 003.
- [x] T019 [P] [US5] Update `.agents/skills/gram-ontology/SKILL.md`: the inherited rows now name gram-frame (`missing-token`, `invalid-value`, `containment-cycle`, `nesting-too-deep`) and drop `missing-node` and `duplicate-element`; keep `tests/coverage.rs` passing.
- [x] T020 [P] [US5] Update `AGENTS.md` and `design/README.md` where they say the command includes lint's findings; add one line to `AGENTS.md` that universal rules come from gram-frame and ontology rules from the profile.

## Phase 8: Polish

- [x] T021 (done: record checks and the `::` separator checks moved; the rest stay on the CST model, see research R12) Move check families onto rows and provenance where the data is already there (research R4): first `reserved-property-name`, `property-value-in-definition` and the label-separator checks using `label_seps` and `label_sep_spans`; after each family run the golden test and revert that family if any line differs. Families that need annotation values, graph membership or gram doc comments stay on the CST model; list them in the final report.
- [x] T022 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo tree -p gram-ontology | grep -E "tree-sitter|gram-data"` (one `tree-sitter`, one `tree-sitter-gram`, no `gram-data`); run each scenario in `quickstart.md`.

## Dependencies

T001 → T002 → T003 → {T004, T005} → T006 → T007 → T008, T009, T010 → T011 → T012 → T013 → T014 → T015 → T016 → {T017..T020} → T021 → T022. T004 and T005 can run in parallel after T003; T008-T010 after T007; T017-T020 after T016. T021 is optional-by-evidence: it stops wherever the golden test would change.

## Implementation strategy

MVP is Phases 1-3 plus T016: universal findings from the frame with the golden test green, which already satisfies the dependency change and spec FR-001, FR-003, FR-006, FR-010 and FR-011. Phases 4-5 add the profile and identity lookup (FR-004, FR-007, FR-008, FR-009). Phase 7 closes FR-012. Commit after each task or small group; keep the suite green at every commit.
