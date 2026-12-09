# AGENTS.md

## Purpose

`gram-ontology` is a planned extension to the [`gram` CLI](https://github.com/gram-data/tree-sitter-gram) for `*.ontology.gram` files: strict syntactic and semantic checks over valid gram. The design is in documents first; the code follows it.

- **The shape of a valid `*.ontology.gram` file is the source of truth** (RFC-001). A JSON serialization, for interoperability, is a later and minor concern.
- The RFC wins wherever the code, a spec or a skill differs from it.
- **Status:** `gram-ontology check` implements every RFC-001 §5.6 check (`crates/gram-ontology/`). A JSON export, a nod to interoperability, is not built. RFC-001 is a draft.
- **Before a public release:** the README currently addresses implementors. Shift it to end-users, and add reference docs, guides and agent skills for people who use the tool rather than build it.
- Files are read through [`gram-frame`](https://github.com/gram-data/gram-frame) (ADR-001, `design/spikes/SPIKE-001-gram-frame-lowering/SPIKE.md`): universal rules (syntax, duplicates, unresolved references) come from the frame, and the ontology checks are an `OntologyProfile` over it (`crates/gram-ontology/src/profile.rs`).

## Reference repos (local, read-mostly)

- `/Users/abk/Developer/gram-data/tree-sitter-gram`: the grammar, `docs/gram-reference.md`, and the `gram` CLI.
- `/Users/abk/Developer/gram-data/gram-frame`: the semantic layer (frame, diagnostics, provenance, `Profile` hook in ADR-007). Its `AGENTS.md` is the model for this file.
- `/Users/abk/Developer/relatedb/relate-gram`: a consumer that applies a strict profile over gram-frame.

## Design process

Skills live in `.agents/skills/` (the canonical copy for any agent) and are symlinked from `.claude/skills/` and, for `gram`, from `.github/skills/`. Edit the files under `.agents/skills/`. The `speckit-*` skills and `.specify/` are installed by Spec Kit and stay in `.claude/skills/`.

- **Exploration** (`design/exploration/EXP-NNN-*.md`, `/exploration-create`, `/exploration-review`): divergent thinking, owes nothing to any existing document.
- **RFC** (`design/rfc/RFC-NNN-*.md`, `/rfc-create`, `/rfc-review`): the problem and the design that answers it (notation, rules, checks), not source code.
- **Spike** (`design/spikes/SPIKE-NNN-*/SPIKE.md`, `/spike-create`): a time-boxed investigation of one empirical question; code lives in the same directory, outside the Cargo workspace.
- **ADR** (`design/adr/ADR-NNN-*.md`, `/adr-create`, `/adr-review`): one technical decision that carries an RFC's design into software, always with at least one parent RFC. No implementation code.
- **Implementation** follows an accepted ADR, by one of two routes. A small, focused change goes straight to a branch and pull request that names the ADR. A larger one may use speckit (`specs/NNN-*/`, the `speckit-*` skills), which is optional; the spec's "Design authority" line names the ADR and its RFC. A change that an accepted RFC and ADR already cover, such as a new check from RFC-001 §5.6, needs neither a new ADR nor a spec.
- Don't hand-edit the index tables in `design/*/README.md`; the skills maintain them.
- Work happens on feature branches and goes through pull requests. An RFC passes `/rfc-review` before its status moves toward `review` or `accepted`.
- Write design documents for a newcomer: name project artifacts on first use.

## Build and test

`cargo test --workspace` runs everything. CI also runs `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`; run both before pushing.

```bash
cargo run -p gram-ontology -- check examples/pattern-rs-spike/movies.ontology.gram
```

Validate any `.gram` file with `gram lint --strict <paths>` (a separate analysis; `gram-ontology check` is not a superset of it). Fixtures named `*.bad.ontology.gram` are invalid on purpose.

## Habits that keep the checker honest

- **Every check has fixtures.** A check needs a `<check>.good` and a `<check>.bad` file in `crates/gram-ontology/tests/fixtures/` (`tests/coverage.rs` enforces this). Add a case file for each variant of the rule.
- **Read the output of what you changed.** After adding or changing a check, run `gram-ontology check` on its `.bad` fixture and read the message and `help`. Tests compare names and positions, not wording, so only this habit keeps the advice useful. A `help` should say how to fix the problem, and fit the kind of definition at fault.
- **Severities live in one table**, `SEVERITIES` in `crates/gram-ontology/src/checks/mod.rs`. A check never picks its own.
- **Keep the skill in step.** The `gram-ontology` skill (`.agents/skills/gram-ontology/SKILL.md`) explains each check to coding agents. When a check is added, renamed or changes meaning, update it. A test fails only if a check name is missing from it.
- **Keep the RFC and the code in step.** A new check starts as a line in RFC-001 §5.6; the check catalogue in `specs/001-ontology-check-rfc-001/contracts/check-command.md` and the README list follow.
