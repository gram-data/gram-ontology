# Data Model

- **Lowering** (gram-frame): `Frame` rows (`id: Option<String>`, `labels`, `props`, `members: Vec<Handle>`), `Provenance` per row, and universal `Diagnostic`s (`Code`, `Severity`, byte `span`, 1-based `line`, `column`, `message`, `help`, `related`). Produced once per file by `lower(source)`.
- **LineIndex**: per-file table of line start byte offsets; converts a byte span to a `gram_diagnostics::Range` (0-based line, UTF-16 character).
- **IdentityLookup**: `BTreeMap<String, Vec<Handle>>` from a name to the rows it can refer to, built once per file. A row contributes its explicit identifier if it has one; otherwise a node contributes its first label (the identifying label) and a relationship its type (its first label). A name that maps to more than one row is a duplicate identifier; a name that maps to none is undefined. Also records `Graph` and `Doc` identifiers as pattern identifiers, as `model.pattern_identifiers` does today.
- **OntologyProfile**: unit struct implementing `gram_frame::Profile`; `check` returns `ProfileDiagnostic`s coded `ontology.<check>`.
- **PublicName table**: the existing `SEVERITIES` table (`checks/mod.rs`), still the only place severities are set, extended with the three translated frame codes' mapping.
- **Model** (existing): the CST-derived definitions, graphs and docs; unchanged in shape, smaller over time (research R4).

State transitions: none. One run reads one file and prints diagnostics.
