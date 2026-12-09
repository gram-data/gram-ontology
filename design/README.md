# Design process

gram-ontology's design is worked out in the open, in documents, before and alongside code. The process is borrowed from gram-frame, a sibling project, and is deliberately light: each document type answers one question, and a small change needs none of them.

| Document | Question it answers | Where |
|---|---|---|
| **Exploration** (`EXP-NNN`) | What are the several ways to look at this space? Divergent on purpose; owes nothing to any existing document. | [`exploration/`](exploration/README.md) |
| **RFC** (`RFC-NNN`) | What is the problem, why does it matter, and what design answers it? The design itself (notation, rules, checks), not source code or a build plan. | [`rfc/`](rfc/README.md) |
| **Spike** (`SPIKE-NNN`) | One empirical question an RFC or ADR is waiting on, answered by building or testing something small. | [`spikes/`](spikes/README.md) |
| **ADR** (`ADR-NNN`) | How is the design built? One technical decision, with alternatives and consequences, concrete enough to implement from. Always has a parent RFC. | [`adr/`](adr/README.md) |

An Exploration may lead to an RFC, an RFC raises questions that spikes answer, and an RFC with its spikes' findings leads to ADRs. An ADR is then implemented, by one of two routes chosen by size: **directly**, as a branch and pull request that names the ADR, for a small and focused change, or **through speckit** (`specs/NNN-*/`), optionally, for a change large enough to want a spec, plan and task list. A change that an accepted RFC and ADR already cover, such as one more check from RFC-001 §5.6, needs neither.

The current Explorations are [EXP-001, structural ontologies for a multi-graph space](exploration/EXP-001-structural-ontologies.md), [EXP-002, ontology tooling over the gram syntax tree](exploration/EXP-002-ontology-tooling-over-the-cst.md), [EXP-003, meaning and structure as annotation](exploration/EXP-003-meaning-as-annotation.md), and [EXP-004, labels in an ontology](exploration/EXP-004-labels.md).

## Tooling

The skills in `.agents/skills/` (symlinked from `.claude/skills/`) create and review these documents:

- `/exploration-create`, `/exploration-review`
- `/rfc-create`, `/rfc-review`
- `/spike-create`
- `/adr-create`, `/adr-review`

They keep each directory's index table in sync, so do not hand-edit those tables. Create documents on a branch, not on `main`, so design work goes through the same review as code.

## Where to start

The model comes first: the shape of a valid `*.ontology.gram` file is the source of truth, and JSON is only one serialization of it. `kind` will eventually be associated with a gram schema, and this project is one of the hand-built kinds that schema is distilled from. EXP-001 starts from structural ideas (spans, layering informal semantics before tightening boundaries) that bear on that shape, and EXP-002 covers where the tooling sits. RFC-001 states that shape. The next document is an ADR on the layering the tooling is built on (see [SPIKE-001](spikes/SPIKE-001-gram-frame-lowering/SPIKE.md)).
