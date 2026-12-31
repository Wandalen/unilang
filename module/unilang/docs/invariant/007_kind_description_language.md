# Invariant: Kind Description Language

### Scope

- **Purpose:** Formalize the grammar `Kind` uses to describe data shape, and fence off its one known serialization hazard
- **Responsibility:** Documents the flat-string `Kind` grammar, the structured-mapping convention built on top of it (`ArgumentDefinition`, `OutputSchema`), the `Serialize`/`Deserialize` asymmetry, and the compatibility contract for new variants
- **In Scope:** `Kind`'s `FromStr`/`Display` grammar, where that grammar is embedded in YAML and in Rust source, the serialize/deserialize asymmetry and the rule it implies, new-variant compatibility
- **Out of Scope:** `Kind → JSON Schema` translation (see `unilang_schema_export`, `docs/feature/006_web_api_modality.md` FR-SCHEMA-2), argument-level validation semantics (see `docs/feature/002_argument_system.md`)

### Invariant Statement

`Kind` has exactly one authoring grammar, usable identically from a standalone YAML file and from Rust source, and exactly one safe direction for producing it as text: through `FromStr`/`Display`, never through derived `serde::Serialize`.

**The flat-string grammar** (`src/data/kind.rs`): a bare name for every primitive variant (`String`, `Integer`, `Float`, `Boolean`, `Path`, `File`, `Directory`, `Url`, `DateTime`, `Pattern`, `JsonString`, `Object`), plus three composite forms, each a comma-split micro-grammar inside one string scalar:

| Form | Example | Meaning |
|---|---|---|
| `Enum(a,b,c)` | `Enum(low,medium,high)` | A closed set of string choices |
| `List(ItemKind[,delim])` | `List(Integer,;)` | A delimited list of one item `Kind`; `delim` defaults to `,` |
| `Map(KeyKind,ValueKind[,entryDelim[,kvDelim]])` | `Map(String,Integer)` | A delimited map; both delimiters default (`,` entries, `=` key/value) |

This is one string, parsed by `Kind::from_str`, produced by `Kind`'s `Display`/`Into<String>` — and it is **identical whether the `Kind` originates in a `.commands.yaml` file or in a Rust `CommandDefinitionBuilder`/`#[unilang_meta::command]` call**: both paths construct the same `Kind` enum through the same string grammar (YAML authoring parses the string via `serde`'s hand-written `Deserialize`; Rust builder code either parses the same string or constructs the enum variant directly — there is no second, Rust-only grammar).

**The structured-mapping convention**: one level up, `ArgumentDefinition` and `OutputSchema`/`OutputFieldDefinition` (`docs/api/001_public_types.md`) are YAML mappings (or their Rust-struct equivalent) whose leaf `kind:` fields use the flat-string grammar above. Any new description-language construct follows this same two-layer shape — a structured mapping of named, described fields, each typed via the one `Kind` string grammar — rather than inventing a parallel grammar.

<!-- BUG-139 task/unilang/bug/139_kind_text_grammar_not_round_trip.md — the reader can't parse nested composites or keep empty delimiter slots, and Map's Display writes its delimiters outside the parentheses -->

### Enforcement Mechanism

`Kind::from_str` (and the hand-written `Deserialize` that calls it) is the only parser; an unrecognized form fails loudly with `"Unknown kind: <input>"` rather than silently misparsing — this is a property to preserve whenever a new variant is added, not a gap to fix.

**The serialize/deserialize asymmetry** (verified directly in `src/data/kind.rs`): `Deserialize` is hand-written and string-based (exactly the `FromStr` grammar above). `Serialize` is `#[derive(Serialize)] #[serde(untagged)]`, which for an untagged enum serializes a unit variant as JSON `null` and a tuple variant as a bare array — e.g. `Kind::Enum(vec!["a".into()])` serializes to the JSON array `["a"]`, **not** the string `"Enum(a)"` that `FromStr`/`Deserialize` would need to read it back. Reading YAML into Rust (the only path exercised anywhere in this codebase today) works correctly. Writing a `Kind`-bearing struct back out via ordinary `serde_json::to_value`/`serde_yaml::to_string` does **not** round-trip.

**The rule this implies:** never produce a `Kind` (or anything containing one) as JSON/YAML via ordinary derived serialization. Always go through a dedicated, hand-written translation — `Display`/`Into<String>` for the YAML/debug direction (already exists), and the dedicated `kind_to_json_schema` function (`unilang_schema_export`, follow-on crate) for JSON Schema export. This matters now specifically because schema *export* — the entire point of the Web API Modality work — is the first feature that will actually exercise the broken direction; nothing before it ever serialized a `Kind` back out.

Pinned by `tests/data/kind_serde_asymmetry.rs`, which asserts the current (hazardous) behavior explicitly: `serde_json::to_value(&Kind::Enum(vec!["a".into()])).unwrap() != serde_json::Value::String("Enum(a)".into())`. The test exists so a future attempt to "fix" the asymmetry by deriving `Deserialize` too is caught immediately, rather than silently breaking every existing `.commands.yaml` file's `kind:` field.

### Violation Consequences

Adding a new `Kind` variant without a matching `FromStr` arm reintroduces silent misparsing risk — callers would see `"Unknown kind: X"` only if the fallthrough is preserved; omitting the fallthrough arm entirely would be a compile error in the `match`, which is the intended guardrail. Producing a `Kind`-bearing type via derived `Serialize` and feeding the result back through `Deserialize` (e.g. a naive round-trip test, or a naive schema exporter that calls `serde_json::to_value` directly on a `CommandDefinition`) silently produces wrong or unparsceable output instead of failing loudly — this is the exact failure mode `kind_to_json_schema` and this invariant exist to prevent.

### Features

| File | Relationship |
|------|--------------|
| [002_argument_system.md](../feature/002_argument_system.md) | `ArgumentDefinition`'s existing use of the flat-string `Kind` grammar |
| [006_web_api_modality.md](../feature/006_web_api_modality.md) | FR-SCHEMA-2/3: the `kind_to_json_schema` translation this invariant fences off from derived serde |

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | `Kind`, `ArgumentDefinition`, `OutputSchema` public type definitions |

### Sources

| File | Relationship |
|------|--------------|
| `src/data/kind.rs` | `Kind` enum, `FromStr`, `Display`, derived `Serialize` |

### Tests

| File | Relationship |
|------|--------------|
| `tests/data/kind_serde_asymmetry.rs` | Pins the current `Serialize`/`Deserialize` asymmetry so it cannot regress silently |
