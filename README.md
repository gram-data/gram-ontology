# gram-ontology

A planned extension to the [`gram` CLI](https://github.com/gram-data/tree-sitter-gram) for working with `*.ontology.gram` files: strict syntactic and semantic checks over valid gram, and export of the ontology as JSON.

`gram-ontology check <file>...` reads each file through [gram-frame](https://github.com/gram-data/gram-frame), the semantic layer of gram, and reports its universal findings plus the checks RFC-001 §5.6 requires of a conforming `*.ontology.gram` file. It is not a superset of `gram lint`: it names and decides some universal findings through gram-frame, and it runs on its own, needing neither `gram` nor a prior lint run. Diagnostics use the same JSON schema as `gram lint --json` (`--json`), or one line each: `path:line:column: Severity [check-name] message`. The command exits 1 if any diagnostic is an error, and 0 if there are only warnings.

Severities are fixed per check; there is no configuration yet. The full list, and what each check means, is in [`specs/001-ontology-check-rfc-001/contracts/check-command.md`](specs/001-ontology-check-rfc-001/contracts/check-command.md). Warnings: `opt-in-mismatch`, `orphaned-pattern`, `anonymous-doc`, `misplaced-label-separator`, `undefined-implied-label`, `ambiguous-implied-label`, `property-value-in-definition`, `duplicate-doc`. Errors: `duplicate-identifier`, `undefined-reference`, `documented-property-missing`, `doc-comment-no-target`, `cardinality-length-mismatch`, `self-loop-ends-differ`, `implied-label-cycle`, `optional-identifying-label`, `relationship-double-colon`, `reserved-property-name`, `gramdoc-parse-error`, `io-error` (a file that cannot be read). Findings from gram-frame keep its names: `syntax-error`, `missing-token`, `duplicate-key`, `invalid-value`, `containment-cycle`, `nesting-too-deep` (all errors). The frame's own duplicate-definition and unresolved-reference findings are reported as `duplicate-identifier` and `undefined-reference`.

```bash
cargo run -p gram-ontology -- check examples/pattern-rs-spike/movies.ontology.gram
```

## Layout

| Path | Contents |
|---|---|
| `crates/gram-ontology/` | The `gram-ontology` binary |
| `design/` | Design documents: [Explorations, RFCs, spikes and ADRs](design/README.md), including [EXP-001](design/exploration/EXP-001-structural-ontologies.md) and [EXP-002](design/exploration/EXP-002-ontology-tooling-over-the-cst.md) |
| `examples/` | Seed fixtures, see [`examples/README.md`](examples/README.md) |
| `.agents/skills/` | Agent skills (symlinked from `.claude/skills/`): `/exploration-*`, `/rfc-*`, `/adr-*`, `/spike-create`, `gram`, `gram-ontology`. See [`AGENTS.md`](AGENTS.md) |
| `.github/workflows/` | CI, and the release workflow that builds the registry-style artifacts |

## Releases

Pushing a `v*` tag builds `gram-ontology-<target-triple>.<tar.gz|zip>` for the five targets `gram extension install` supports and attaches them to a GitHub release. After the first release, add an entry to the registry in [gram-data/gram-extensions](https://github.com/gram-data/gram-extensions).
