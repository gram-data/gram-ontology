# ADRs — Architecture Decision Records

An ADR records one technical decision that carries an [RFC](../rfc/README.md)'s design into software: a dependency to adopt, a layering, a data shape, an interface, an algorithm. The RFC says what the design is; the ADR says how it is built, concretely enough to implement from. Every ADR names at least one existing parent RFC, and an ADR never contains implementation code.

## Audience

Write for a working engineer who has just found this repository: fluent in Rust and in property graphs, comfortable with gram notation as a general idea, and knowing nothing of this project's specifics, not its RFCs, not its sibling ADRs. Name project artifacts on first use; one clause is enough.

The failure mode to avoid is a document addressed to its own authors: one that argues with past decisions, defends choices nobody has questioned, and cites sibling documents before naming its subject. `/adr-review` criterion 8 checks this, and `/adr-create`'s "Voice and audience" section holds the rules. Section 1 has to teach before it locates: strip every `§`-reference and RFC or ADR number out of it, and what remains must still explain why a decision is needed.

## When to write an ADR

- A parent RFC has settled the design and a specific technical decision has to be made and recorded before, or while, it is built.
- The decision is hard to reverse, or someone joining later would otherwise have to reverse-engineer it from the code (a new dependency, a change of layering, a public data shape).
- A [spike](../spikes/README.md) has produced findings that a decision should now commit to.

A small, focused change that follows an accepted design needs no ADR: a new check that RFC-001 §5.6 already specifies, a bug fix, a message rewording. Open a pull request.

## Implementing an ADR

Two routes, chosen by size. The ADR is cited in either.

- **Directly.** For a small, focused change (roughly: one module, no new acceptance scenarios, a day or two at most), work on a branch and open a pull request that names the ADR. No spec is written.
- **Through speckit, optionally.** For a change that spans several modules, needs its own acceptance scenarios, or is large enough to want a plan and a task list, start with `/speckit-specify` and carry on through the other `speckit-*` skills. The spec's "Design authority" line names the ADR and its parent RFC, and the RFC and ADR win wherever the spec differs. Speckit output lives in `specs/NNN-*/`.

When an implementation shows that an accepted ADR is wrong, change the ADR first (supersede it with a new one), then the code.

## Format

Created and updated via `/adr-create`. File: `design/adr/ADR-NNN-short-title.md`, `NNN` zero-padded.

**Front-matter** (YAML):

| Field | Description |
|---|---|
| `id` | `ADR-NNN` |
| `title` | Short descriptive title |
| `status` | `proposed` \| `accepted` \| `rejected` \| `superseded` |
| `rfcs` | Parent RFC id(s), a list; required, at least one, set at creation, only ever grows |
| `created` | ISO date (`YYYY-MM-DD`) |

**Required sections** (numbered `##`; `status` lives only in the front-matter):

1. Context
2. Decision, split into numbered `###` subsections (`2.1`, `2.2`, ...) when it has more than one distinct facet
3. Alternatives Considered
4. Consequences
5. Related

Use `/adr-review` before moving a draft from `proposed` to `accepted`. Create ADRs on a branch, not on `main`.

## Index

| ADR | Title | Status | RFCs |
|---|---|---|---|
| [ADR-001](ADR-001-gram-frame-semantic-layer.md) | gram-frame as the Semantic Layer, with the Ontology Checks as a Profile | proposed | RFC-001 |
