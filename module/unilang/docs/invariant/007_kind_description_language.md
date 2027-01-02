# Invariant: Kind Description Language

### Scope

- **Purpose:** Formalize the one language `Kind` uses to describe data shape — of arguments, outputs and error details — and its text form
- **Responsibility:** Documents the `Kind` text grammar, the structured-mapping convention built on top of it (`ArgumentDefinition`, `OutputSchema`, `FieldDefinition`), the round-trip contract between its reader, its writer and serde, and the compatibility contract for new variants
- **In Scope:** `Kind`'s `FromStr`/`Display` grammar and its escapes, where that grammar is embedded in YAML and in Rust source, serialization, new-variant compatibility
- **Out of Scope:** `Kind → JSON Schema` translation (see `docs/feature/006_web_api_modality.md` FR-SCHEMA-2), argument-level validation semantics (see `docs/feature/002_argument_system.md`), which kinds an output schema accepts (see `008_mandatory_output_schema.md`)

### Invariant Statement

`Kind` has exactly one text form, usable identically from a standalone YAML file and from Rust source, and it round-trips: for every kind the reader accepts, `Display` writes text the reader reads back as the same kind, and `Serialize` writes exactly that text.

**The grammar** (`unilang_types`' `kind.rs`, re-exported as `unilang::data::Kind`): a bare name for every primitive variant (`String`, `Integer`, `Float`, `Boolean`, `Path`, `File`, `Directory`, `Url`, `DateTime`, `Pattern`, `JsonString`, `Object`, `Bytes`), plus six composite forms that nest freely:

| Form | Example | Meaning |
|---|---|---|
| `Enum(a,b,c)` | `Enum(low,medium,high)` | A closed set of string choices |
| `List(Item[,delim])` | `List(Integer,;)` | A delimited list of one item kind; `delim` defaults to `,` |
| `Map(Key,Value[,entryDelim[,kvDelim]])` | `Map(String,Integer,,:)` | A delimited map; an empty or absent slot keeps its default (`,` between entries, `=` between key and value) |
| `Nullable(Inner)` | `Nullable(Bytes)` | A value of the inner kind, or null |
| `Union(K1,K2[,…])` | `Union(Integer,String)` | A value of any one member, tried in order; at least two members |
| `Record(name:Kind,opt?:Kind,…)` | `Record(id:Integer,note?:String)` | An object with named, typed fields; `?` marks a field optional; at least one field, names unique |

Text slots — enum choices, field names, delimiters — take `\` to escape the next character. `,`, `(`, `)` and `\` always need it, `:` and `?` need it in a field name, and whitespace needs it at either end of a slot; unescaped whitespace around slots is ignored. `Display` writes exactly these escapes, so `Enum(a\,b)` is the one choice `a,b` and `List(Integer,\,)` a list delimited by commas.

This is one string, read by `Kind::from_str`, written by `Kind`'s `Display` — and it is **identical whether the `Kind` originates in a `.commands.yaml` file or in a Rust `CommandDefinitionBuilder`/`#[unilang_meta::command]` call**: both paths construct the same `Kind` enum through the same grammar (YAML authoring reads the string through `Kind`'s `Deserialize`; Rust builder code either parses the same string or constructs the enum variant directly — there is no second, Rust-only grammar). `unilang_build` reads manifests with the same crate, `unilang_types`, so a build-time manifest is read by this grammar too.

**The structured-mapping convention**: one level up, `ArgumentDefinition`, `OutputSchema` and `FieldDefinition` (`docs/api/001_public_types.md`) are YAML mappings (or their Rust-struct equivalent) whose `kind:` fields use the grammar above. A record can be written inline (`Record(...)`), or — where its fields need descriptions or `sensitive` — as a `fields:` list beside a kind that holds exactly one `Object` at its level: `kind: List(Object)` with `fields:` is a list of those records, and a field can carry `fields:` of its own. Any new description-language construct follows this same two-layer shape — a structured mapping of named, described fields, each typed via the one `Kind` grammar — rather than inventing a parallel grammar.

### Enforcement Mechanism

`Kind::from_str` (and the `Deserialize` that calls it) is the only reader: a recursive-descent parser over the grammar above. Text outside the grammar fails loudly with a message naming the problem and the text — an unknown name keeps the documented `"Unknown kind: <name>"` — rather than silently misparsing; preserve this whenever a variant is added.

`Display` is the only writer, and `Serialize` writes `Display`'s text, so a `Kind`-bearing type serialized to JSON or YAML deserializes back to the same value. An inline record's text carries its shape but not its field descriptions or `sensitive` flags; `OutputSchema` and `FieldDefinition` therefore serialize a record that's alone at its level through `fields:`, keeping both, and leave records that share a level (`Union(Record(…),Record(…))`) inline.

Both code generators — `unilang_build` and the multi-YAML aggregator — write a kind into generated source through one renderer, `Kind::static_expr()`, so a kind is generated one way whichever path generates it.

Pinned by `module/unilang_types/tests/kind_text_round_trip.rs`: every composite form, nested, with explicit, skipped and escaped slots, is written back as exactly the text it was read from, survives JSON and YAML, and malformed text fails naming the problem.

### Violation Consequences

`Kind` is exhaustive (no `#[non_exhaustive]`), so a new variant stops every `match` on it compiling — `Display`, `static_expr`, the static-data conversions — until each handles it. The reader's name table is the one place the compiler can't check: a variant missing there reads as `"Unknown kind: X"`, so its text form never round-trips. A writer that stops escaping a character the reader takes as syntax silently changes the kind on the way back — the failure the round-trip test exists to catch.

### Features

| File | Relationship |
|------|--------------|
| [002_argument_system.md](../feature/002_argument_system.md) | `ArgumentDefinition`'s use of the `Kind` grammar |
| [006_web_api_modality.md](../feature/006_web_api_modality.md) | FR-SCHEMA-2/3: the JSON Schema translation of `Kind` |

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | `Kind`, `ArgumentDefinition`, `OutputSchema` public type definitions |

### Sources

| File | Relationship |
|------|--------------|
| `module/unilang_types/src/kind.rs` | `Kind`, `FieldDefinition`, the reader, `Display`, serde, `static_expr` |

### Tests

| File | Relationship |
|------|--------------|
| `module/unilang_types/tests/kind_text_round_trip.rs` | Every form round-trips through `Display`/`FromStr` and serde; malformed text fails |
| `tests/build/generated_source_round_trip.rs` | Kinds survive both code generators, compiled |
