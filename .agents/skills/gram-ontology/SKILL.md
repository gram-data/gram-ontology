---
name: gram-ontology
description: Check ontology files written in gram notation (*.ontology.gram) against the RFC-001 ontology profile. Use this skill when writing, editing or validating an *.ontology.gram file, when a file declares kind ontology, and whenever `gram-ontology check` prints a diagnostic.
compatibility: Requires the gram-ontology command (`cargo run -p gram-ontology -- check` in a checkout). For gram syntax itself, use the `gram` skill.
---

# gram-ontology

An ontology file is plain gram with conventions on top: the file is named `*.ontology.gram` and its top-level record says `kind: "ontology"`. `gram-ontology check` reports gram-frame's universal findings, plus the profile checks below. The design is `design/rfc/RFC-001-ontology-profile.md`; where this skill and the RFC differ, the RFC wins.

## Check a file

```bash
gram-ontology check file.ontology.gram [more files]
gram-ontology check --json file.ontology.gram     # same schema as `gram lint --json`
```

Each diagnostic is one line, `path:line:column: Severity [check-name] message`, often followed by `help:`. **Read the `help:` line and apply it**, then run the check again. Exit status is `1` if any error was reported and `0` if there were only warnings. Silence means no findings.

## The conventions in one place

- **Identity:** a node's identifier is its identifying label (`(Person)`); a relationship's is its type. Where one name cannot serve, write `identifier:Label`, as in `[ownsCar:OWNS]`. Identifiers are unique per file.
- **Graphs:** `[g:Graph | Person, ACTED_IN]` lists members by identifier. A definition no graph lists is orphaned.
- **Meaning:** a `Doc` pattern, usually written as a `/** ... */` doc comment, describes an element. Its own keys start with `@` (written in backticks), so a property name may not.
- **Structure:** an annotation wraps the definition: `@cardinality([0..., 1...])` has one range per element of the pattern.
- **Labels:** `::` directly after a node's identifier means the identifier is also the identifying label (`(Actor::Person)`); later labels are implied; `` `Director?` `` is optional.
- **Properties:** `key:: TYPE` declares a property in a definition; `key: value` is a value and belongs in `Graph` and `Doc` records.

## Checks and the usual fix

| Check | Severity | Usual fix |
|---|---|---|
| `syntax-error`, `missing-token` | error | From gram-frame: look for a missing or extra bracket, parenthesis, brace or comma at the position, or insert the token the message names. |
| `duplicate-key` | error | From gram-frame: remove or rename the repeated record key. |
| `invalid-value` | error | From gram-frame: rewrite the property value as a number, string, boolean, range, array, map or tagged string. |
| `containment-cycle` | error | From gram-frame: remove a member so that no element contains itself. |
| `nesting-too-deep` | error | From gram-frame: a pattern is nested more than 256 levels; flatten it and refer to inner elements by identifier. |
| `io-error` | error | The file could not be read; check the path. |
| `gramdoc-parse-error` | error | A doc comment's tags do not parse; fix the tag at the reported position inside the comment. |
| `opt-in-mismatch` | warning | Make the file name (`*.ontology.gram`) and `kind: "ontology"` agree. |
| `orphaned-pattern` | warning | List the definition in a `Graph` pattern's elements. |
| `anonymous-doc` | warning | Give the top-level `Doc` an identity, or reference an element so it documents something. |
| `misplaced-label-separator` | warning | Write `::` only directly after a node's identifier; use `:` elsewhere. |
| `undefined-implied-label` | warning | Define a node whose identifying label is that name, or fix the spelling. |
| `ambiguous-implied-label` | warning | Several definitions have that identifying label; give them distinct labels. |
| `property-value-in-definition` | warning | In a definition's record write `key:: TYPE`, not `key: value`. |
| `duplicate-doc` | warning | Two `Doc`s for one element and graph cannot be told apart; give them different `@language` or other `@` fields, or merge them. |
| `duplicate-identifier` | error | Give one definition an explicit identifier, as in `ownsCar:OWNS`. |
| `undefined-reference` | error | Refer to the definition by its identifier (`ownsCar`, not `OWNS`, once it has one), or fix the spelling. |
| `documented-property-missing` | error | The `@property` named in a `Doc` or doc comment is not declared on the element; fix the name or declare it. |
| `doc-comment-no-target` | error | Put the doc comment immediately before the element it documents. |
| `cardinality-length-mismatch` | error | Give `@cardinality` exactly one range per element of the pattern, in the pattern's order. |
| `self-loop-ends-differ` | error | Only declare a self-loop where both ends are the same node. |
| `implied-label-cycle` | error | Remove a label so no node implies itself through its labels. |
| `optional-identifying-label` | error | Remove the trailing `?`; an identifying label cannot be optional. |
| `relationship-double-colon` | error | Use a single `:` before a relationship's type. |
| `reserved-property-name` | error | Rename the property; names starting with `@` are reserved for metadata. |

## Related

- Fixtures for every check, one `.good` and one `.bad`, are in `crates/gram-ontology/tests/fixtures/` and show each rule in its smallest form.
- `gram-ontology check` reads files through gram-frame (`gram-frame check` shows the same universal findings under the frame's own names). It is not a superset of `gram lint`; run `gram lint` separately if you want lint's own findings.
