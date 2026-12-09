# Implementation Plan: `gram-ontology check` on gram-frame

**Branch**: `003-gram-frame-semantic-layer` | **Date**: 2026-12-09 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-gram-frame-semantic-layer/spec.md`. Design authority: `design/adr/ADR-001-gram-frame-semantic-layer.md`.

## Summary

Replace the `gram lint` dependency with gram-frame as the source of universal diagnostics, translate three of them into the profile's check names, resolve identity once in the profile, and run the ontology checks as an `OntologyProfile` over the frame. Public check names, severities, output shape and the existing fixture suite stay. The hand-built CST model is kept for what the frame does not carry yet (doc comments) and is retired check family by check family only where rows and provenance already supply the data (research R4).

## Technical Context

**Language/Version**: Rust 2021, stable toolchain (CI uses `dtolnay/rust-toolchain@stable`)

**Primary Dependencies**: `gram-frame =0.1.9`, `tree-sitter 0.25`, `tree-sitter-gram =0.7.0`, `tree-sitter-gramdoc 0.3`, `gram-diagnostics 0.7`, `clap 4.5`, `serde_json 1`. Removed: `gram-data`.

**Storage**: N/A (reads files, writes stdout)

**Testing**: `cargo test --workspace` (assert_cmd integration tests over fixtures; unit tests in `model.rs` and `lint.rs`), plus a new profile unit-test module

**Target Platform**: the five release targets of `gram extension install` (unchanged)

**Project Type**: CLI (single crate, `crates/gram-ontology`)

**Performance Goals**: 10,000-line ontology under two seconds (existing `tests/perf.rs`)

**Constraints**: public check names and severities unchanged; `gram-diagnostics` JSON schema unchanged; one copy of `tree-sitter` and of `tree-sitter-gram` in the build; frame limits apply (nesting 256)

**Scale/Scope**: about 1,600 lines of Rust moved or adapted; no new check

## Constitution Check

`.specify/memory/constitution.md` is still the unfilled template, so no project gates are defined. Working constraints taken from the repository instead: `cargo fmt --check`, `clippy -D warnings` and `cargo test --workspace` pass (CI); the RFC and ADR win over the spec; every check has a `.good` and a `.bad` fixture (`tests/coverage.rs`). No violations. Re-checked after design: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/003-gram-frame-semantic-layer/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── check-command.md   # the command's contract after the move (diff against feature 001's)
├── checklists/requirements.md
└── tasks.md               # /speckit-tasks
```

### Source Code (repository root)

```text
crates/gram-ontology/
├── Cargo.toml                 # dependency set (FR-011)
├── src/
│   ├── main.rs                # pipeline: lower -> profile -> present
│   ├── frame.rs               # NEW: lower(), line index, frame diagnostics -> Diagnostic
│   ├── profile.rs             # NEW: OntologyProfile (gram_frame::Profile), identity lookup
│   ├── present.rs             # NEW: merge, translate (FR-003..006), public names, ordering
│   ├── lint.rs                # REMOVED
│   ├── model.rs               # kept; shrinks as check families move (R4)
│   └── checks/                # check families; identity.rs moves first
└── tests/
    ├── superset.rs            # REMOVED, replaced by frame.rs below
    ├── frame.rs               # NEW: universal diagnostics through the frame (stories 2, 3)
    └── (existing files)       # names updated where they mention missing-node / duplicate-element
```

**Structure Decision**: one crate, as today. The three new modules map to ADR-001 section 2.2's three steps (lowering, profile, presentation); `lint.rs` is deleted.

## Complexity Tracking

No constitution violations to justify.
