# Contract: `gram-ontology check` (after spec 003)

Changes from `specs/001-ontology-check-rfc-001/contracts/check-command.md`: universal findings come from gram-frame, not `gram lint`. Everything else is unchanged.

```text
gram-ontology check [--json] <FILE>...
```

## Behavior
- Each file is checked independently; results are reported per file in command-line order.
- The command reads files and writes only to stdout. It never modifies files.
- Output includes every universal finding gram-frame makes on the file (spec 003) and every profile check below. The command no longer reports everything `gram lint` reports.

## Exit status
- `0`: no error-severity diagnostics (warnings allowed).
- `1`: at least one error-severity diagnostic.

## Text output
One line per diagnostic, in file order:
`<path>:<line>:<column>: <Severity> [<check-name>] <message>`
Lines and columns are 1-based. A second location, where relevant, is appended on the following line as `help: ...`.

## JSON output (`--json`)
Same content and order as the text output, in the existing schema: `{ schema_version: 1, tool: "gram-ontology", files: [{ path, diagnostics: [{ severity, rule, message, range: {start:{line,character}, end:{...}}, code?, help? }] }] }`. Ranges are 0-based, as the schema defines.

## Check catalogue

| Check name | Severity | Source |
|------------|----------|--------|
| `syntax-error`, `missing-token`, `duplicate-key`, `invalid-value`, `containment-cycle`, `nesting-too-deep` | as gram-frame (errors) | inherited from the frame |
| `io-error` | error | existing |
| `gramdoc-parse-error` | error | existing |
| `opt-in-mismatch` | warning | RFC §5.1 |
| `orphaned-pattern` | warning | RFC §5.1 |
| `anonymous-doc` | warning | RFC §5.1 |
| `misplaced-label-separator` | warning | RFC §5.4 |
| `undefined-implied-label` | warning | RFC §5.4 |
| `ambiguous-implied-label` | warning | RFC §5.4 |
| `property-value-in-definition` | warning | RFC §5.5 |
| `duplicate-doc` | warning | clarified |
| `duplicate-identifier` | error | clarified |
| `undefined-reference` | error | RFC §5.6 (feature 002) |
| `documented-property-missing` | error | clarified |
| `doc-comment-no-target` | error | clarified |
| `cardinality-length-mismatch` | error | clarified |
| `self-loop-ends-differ` | error | clarified |
| `implied-label-cycle` | error | clarified |
| `optional-identifying-label` | error | clarified |
| `relationship-double-colon` | error | clarified |
| `reserved-property-name` | error | clarified |

Check names are stable. Spec 003 retires `missing-node` and `duplicate-element` (lint's names): the frame's `missing-token` replaces the first, and `duplicate-identifier` covers the second. The frame's `duplicate-definition`, `endpoint-conflict`, `unresolved-member` and `unresolved-reference` are never printed under their own names (translated as in ADR-001 section 2.3).
