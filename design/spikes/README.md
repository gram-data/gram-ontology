# Spikes — Time-Boxed Investigations

A spike answers a specific empirical question an [RFC](../rfc/README.md) left open, or one that an [ADR](../adr/README.md) is waiting on, by building or testing something small enough to stay disposable. Its job is to turn an "unknown" into a finding, so that a decision commits to evidence rather than a guess.

A spike is lighter than an RFC or an ADR: no alternatives section, no decision to record. It is kept after it concludes, with its code, for future reference.

## When to write a spike

- An RFC's Open Questions contain an empirical question ("does X work well enough?") rather than a design question.
- A candidate approach in an RFC is marked unmeasured and an ADR should not commit before it is measured.

## Format

Created and updated via `/spike-create`. Always a directory, `design/spikes/SPIKE-NNN-short-name/SPIKE.md`, `NNN` zero-padded, even when the spike produces no code. Code and fixtures live alongside `SPIKE.md` (this project keeps them in a subdirectory, outside the Cargo workspace, so they do not affect the build).

**Front-matter** (YAML):

| Field | Description |
|---|---|
| `id` | `SPIKE-NNN` |
| `title` | Short descriptive title |
| `status` | `planned` \| `in-progress` \| `done` \| `abandoned` |
| `rfcs` | Parent RFC id(s), a list; required, at least one, only ever grows |
| `created` | ISO date (`YYYY-MM-DD`) |

**Sections** (numbered `##`): 1. Question, 2. Method, 3. Time-box, 4. Notes (optional running log), then Findings and Conclusion.

Citing findings back into the parent RFC or an ADR is a manual step; the skill never edits them.

## Index

| Spike | Title | Status | RFCs |
|---|---|---|---|
| [SPIKE-001](SPIKE-001-gram-frame-lowering/SPIKE.md) | Lowering Ontology Files with gram-frame | done | RFC-001 |
