# Quickstart: validating `gram-ontology check` on gram-frame

Prerequisites: a Rust toolchain and a checkout of this repository.

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo tree -p gram-ontology | grep -E "tree-sitter|gram-data"   # one tree-sitter, one tree-sitter-gram, no gram-data
```

Scenarios (expected outcomes in [spec.md](spec.md)):

1. Story 1: `cargo run -p gram-ontology -- check examples/pattern-rs-spike/*.ontology.gram crates/gram-ontology/tests/fixtures/*.good.ontology.gram` prints nothing and exits 0.
2. Story 2: check each of `duplicate-key.bad`, `duplicate-identifier.bad`, `duplicate-identifier.shared-name.bad`, `undefined-reference.bad`; each finding is reported once with `help:`.
3. Story 2: check a file with an unclosed bracket; the finding is `syntax-error` or `missing-token`, never `missing-node`.
4. Story 3: check `cardinality-length-mismatch.good.ontology.gram`; nothing is reported although it refers to `PLAYS` by type.
5. Story 4: check the four doc-comment fixtures and both examples; unchanged results.
6. Story 5: `grep -rn "missing-node\|duplicate-element\|superset" README.md .agents specs/001-ontology-check-rfc-001/contracts` finds nothing that promises lint's names.

Contract: [contracts/check-command.md](contracts/check-command.md). Data shapes: [data-model.md](data-model.md).
