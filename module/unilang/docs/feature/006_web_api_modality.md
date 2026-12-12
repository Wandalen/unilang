# Feature: Web API Modality

### Scope

- **Purpose:** Define behavioral requirements for self-describing output schemas and the REST (OpenAPI) and MCP server modalities built on top of them
- **Responsibility:** FR-SCHEMA-1..4, FR-WEBAPI-1..7, FR-MCP-1..5: output schema declaration, JSON Schema translation, OpenAPI generation/mapping, MCP tool-list generation/mapping
- **In Scope:** `OutputSchema` authoring, `Kind → JSON Schema` translation contract, OpenAPI document shape, MCP tool-list shape, HTTP/MCP-call-to-command mapping behavior
- **Out of Scope:** The `Kind` description-language grammar itself (see `docs/invariant/007_kind_description_language.md`), the query language (see `docs/feature/007_structured_query.md`), real authentication/authorization, any specific crate's implementation details (see roadmap `M8.2b`–`M8.6`)

### Design

Every `unilang` command already describes its *inputs* fully (`arguments: Vec<ArgumentDefinition>`, already populated on every authoring path). It describes none of its *output* — `OutputData { content: String, format: String, .. }` always flattens to a string even when `format == "json"`, and nothing on `CommandDefinition` plays the role `arguments()` plays for input. `OutputSchema` (FR-SCHEMA-1) closes that gap with the smallest possible addition: one new optional field, additive on every authoring path (YAML, builder DSL, `#[command]` proc macro, `StaticCommandDefinition`), following exactly the same three-location update discipline `permissions`/`idempotent`/`http_method_hint` already established.

A shared translation core (FR-SCHEMA-2) turns `Kind`/`ArgumentDefinition`/`OutputSchema` into plain JSON Schema `serde_json::Value` — one function used by both the OpenAPI generator's parameter/response schemas and MCP's `inputSchema`/`outputSchema`, so the two modalities can never drift apart on what a given `Kind` means. The translation is intentionally lossy in two small, documented ways (FR-SCHEMA-3) rather than silently wrong: `Kind::Map`'s key type is dropped (JSON object keys are always strings; this costs nothing, since `Value::Map` is already always string-keyed at runtime), and `Kind::Object`/`Kind::JsonString` render permissively — `OutputSchema.fields` is the deliberate escape hatch for anything that needs more precision than that.

REST (FR-WEBAPI-*) and MCP (FR-MCP-*) are then two thin, independent consumers of the same translation core and the same dormant `CommandDefinition` fields (`http_method_hint`, `idempotent`, `permissions`) — each protocol maps those fields through its own idiom (HTTP verb + OpenAPI vendor extension + OAuth2 scopes for REST; `readOnlyHint`/`idempotentHint` annotations for MCP, which has no permissions concept at all). Both mappers share one behavioral rule: the `interactive: true` REPL-prompting protocol has no meaning over a stateless request/response transport, so a missing interactive argument is just a missing-argument error, never a prompt.

### FR-SCHEMA-1 (Output Schema Declaration)

`CommandDefinition` **must** support an optional `output_schema: Option<OutputSchema>` field, settable on every authoring path (YAML, builder DSL, `#[command]` proc macro) and on `StaticCommandDefinition`. Absence **must** be fully backward compatible — existing command definitions with no `output_schema` **must** continue to deserialize, convert, and codegen identically.

`OutputSchema.kind` **must** support three interpretations, not two: a bare scalar/collection (`fields` empty), a single named record (`kind: Kind::Object`, `fields` populated), and a list of records (`kind: Kind::List(Box::new(Kind::Object), _)`, `fields` describing one item's shape) — the last is what any "one row per X" command (e.g. a project/session listing) actually returns, and without it `OutputSchema` cannot honestly describe that common shape at all.

**Implementation status:** ✅ Implemented (M8.2a). `OutputSchema`/`OutputFieldDefinition` (`src/data/output_schema.rs`) plus full plumbing: builder/accessors (`src/data/command_definition/`), hand-written serde (`serde_impl.rs`, absent-key defaults to `None`), `StaticOutputSchema`/`StaticOutputFieldDefinition` (`src/static_data/`) with the `conversions.rs` exhaustive-destructure safety net, both YAML code generators (`build/codegen.rs`'s PHF path and `src/multi_yaml/aggregator/codegen.rs`), and `#[command]` proc-macro scalar-return-type inference (`module/unilang_meta/src/lib.rs`). Backward compatibility and conversion fidelity covered by `tests/data/output_schema_field_*.rs` and `tests/data/kind_serde_asymmetry.rs`.

**List-of-records clarification (M8.2a follow-up, 2026_12_12):** found while evaluating whether a real listing command (`clg`'s `.projects`) could be schema-described at all — `OutputSchema`'s doc comment only named two interpretations (bare scalar; `Object`+fields record), with no defined meaning for "a list of records." Fixed by documenting the third interpretation (`List(Box::new(Object), _)`+fields = each item's shape) in `src/data/output_schema.rs`'s doc comments, and by fixing two bugs in `src/multi_yaml/aggregator/codegen.rs::generate_kind_string()` that would have silently corrupted it: `Kind::List`/`Kind::Map` discarded their inner item/key/value `Kind` entirely and hardcoded `StaticKind::String`, and `Kind::Object` mismapped to `StaticKind::Object`'s unrelated sibling `StaticKind::JsonString`. Both are now fixed to recurse/map correctly. Covered by the `*_list_of_records*`/`*_object_kind_maps_to_static_object*` tests in `tests/data/output_schema_field_{unit,conversion,codegen}.rs`. `build/codegen.rs` (the other generator) has a separate, pre-existing, broader limitation — it has never supported `Enum`/`List`/`Map` for *any* `Kind`-typed field, argument or output — left unfixed here as out of scope for this specific gap.

### FR-SCHEMA-2 (Kind-to-JSON-Schema Core)

A shared function **must** translate any `Kind` into a JSON Schema fragment (`serde_json::Value`), covering all 15 variants, and a second function **must** translate an `OutputSchema` (or a slice of `ArgumentDefinition`) into a full object schema. Both REST and MCP generation **must** consume these functions rather than re-implementing the `Kind` match.

**Implementation status:** ⚫ Not yet implemented (follow-on: `unilang_schema_export` crate).

### FR-SCHEMA-3 (Lossy Translation Documented)

Where JSON Schema cannot represent a `Kind` precisely (`Map`'s key type; `Object`/`JsonString`'s shape), the translation **must** degrade to a documented, permissive fallback rather than failing or silently guessing — see `docs/invariant/007_kind_description_language.md`.

**Implementation status:** ⚫ Not yet implemented.

### FR-SCHEMA-4 (Validation Rule Mapping)

Each `ValidationRule` variant **must** map 1:1 onto its JSON Schema keyword equivalent (`Min`→`minimum`, `Max`→`maximum`, `MinLength`→`minLength`, `MaxLength`→`maxLength`, `Pattern`→`pattern`, `MinItems`→`minItems`).

**Implementation status:** ⚫ Not yet implemented.

### FR-WEBAPI-1 (OpenAPI Generation)

A function **must** generate a valid OpenAPI v3+ document from a `CommandRegistry`, using FR-SCHEMA-2's shared core for every operation's parameter and response schemas.

**Implementation status:** ⚫ Not yet implemented (follow-on: `unilang_openapi` crate).

### FR-WEBAPI-2 (HTTP Method Mapping)

A command's `http_method_hint`, when non-empty and recognized, **must** be used verbatim as its OpenAPI operation's HTTP method. When empty, the method **must** be derived from `idempotent()`: `GET` if idempotent, `POST` otherwise.

**Implementation status:** ⚫ Not yet implemented.

### FR-WEBAPI-3 (Idempotency Annotation)

A command's `idempotent` flag **must** be surfaced on its OpenAPI operation as an `x-idempotent` vendor extension (OpenAPI has no native field for this).

**Implementation status:** ⚫ Not yet implemented.

### FR-WEBAPI-4 (Permissions-as-Scopes)

A command's `permissions` **must** render as OpenAPI OAuth2 scopes: one shared `securityScheme` whose `scopes` map is the union of every `permissions` value seen across the registry, with each operation's `security` listing its own command's permissions. Descriptive only — this requirement does not imply any actual authentication/authorization implementation.

**Implementation status:** ⚫ Not yet implemented.

### FR-WEBAPI-5 (HTTP-to-Command Mapping)

A mapper **must** convert an incoming HTTP request (method, path, query/body parameters) into a `unilang` command invocation against a `CommandRegistry`, and convert the resulting `CommandResult`/`ErrorData` back into an HTTP response.

**Implementation status:** ⚫ Not yet implemented.

### FR-WEBAPI-6 (Stateless Interactive Behavior)

An `interactive: true` argument missing from an incoming HTTP request **must** be treated as a plain missing-argument error, never the REPL interactive-prompting signal (FR-INTERACTIVE-1) — there is no interactive channel over HTTP.

**Implementation status:** ⚫ Not yet implemented.

### FR-WEBAPI-7 (Web API Example)

A standalone example application **must** demonstrate serving a real `unilang` registry as a REST API, isolated from the core `unilang` crate's own dependency tree (own `Cargo.toml`, empty `[workspace]`, mirroring `examples/wasm-repl/`'s existing isolation).

**Implementation status:** ⚫ Not yet implemented.

### FR-MCP-1 (Tool List Generation)

A function **must** generate an MCP-compliant tool list from a `CommandRegistry`, using FR-SCHEMA-2's shared core for every tool's `inputSchema`/`outputSchema`.

**Implementation status:** ⚫ Not yet implemented (follow-on: `unilang_mcp` crate).

### FR-MCP-2 (Behavior Annotations)

A tool's MCP annotations **must** be derived where an honest unilang-side field backs them: `readOnlyHint` from the same read-only derivation as FR-WEBAPI-2's method check; `idempotentHint` from `idempotent()`, emitted only when the tool is not already read-only. `destructiveHint`/`openWorldHint` **must not** be derived — no unilang-side field backs either; they are left unset, deferring to MCP's own conservative client-side defaults.

**Implementation status:** ⚫ Not yet implemented.

### FR-MCP-3 (Tool-Call Mapping)

A mapper **must** convert an incoming MCP `tools/call` request into a `unilang` command invocation, and convert the result back into an MCP tool result: when `output_schema` is declared and `OutputData.format == "json"`, the content **must** be parsed back into `structuredContent` while still emitting the same content as a `content: [{type:"text",...}]` block, per the MCP spec's backward-compatibility recommendation.

**Implementation status:** ⚫ Not yet implemented.

### FR-MCP-4 (Stateless Interactive Behavior)

Identical rule to FR-WEBAPI-6, applied to MCP `tools/call`: a missing `interactive: true` argument is a plain missing-argument error, never the REPL prompting signal.

**Implementation status:** ⚫ Not yet implemented.

### FR-MCP-5 (MCP Server Example)

A standalone example application **must** demonstrate serving a real `unilang` registry as an MCP server, with the same dependency isolation as FR-WEBAPI-7.

**Implementation status:** ⚫ Not yet implemented.

### Invariants

| File | Relationship |
|------|--------------|
| [007_kind_description_language.md](../invariant/007_kind_description_language.md) | `Kind` grammar and the serialize/deserialize asymmetry FR-SCHEMA-2/3 must route around |

### Features

| File | Relationship |
|------|--------------|
| [002_argument_system.md](002_argument_system.md) | `ArgumentDefinition`/`Kind` consumed by FR-SCHEMA-2's input-side translation |
| [005_repl_interactive.md](005_repl_interactive.md) | FR-INTERACTIVE-1, the REPL protocol FR-WEBAPI-6/FR-MCP-4 explicitly do not extend to |
| [007_structured_query.md](007_structured_query.md) | `query::` post-processing, a sibling feature operating on the same `OutputSchema`-typed results |

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | `OutputSchema`/`OutputFieldDefinition` public type definitions |

### Sources

| File | Relationship |
|------|--------------|
| `src/data/output_schema.rs` | `OutputSchema`/`OutputFieldDefinition` definitions |
| `src/data/command_definition/` | `output_schema` field plumbing (core, builder, accessors, serde) |

### Tests

| File | Relationship |
|------|--------------|
| `tests/data/output_schema_field_unit.rs` | Builder-pattern unit coverage for `output_schema` |
| `tests/data/output_schema_field_conversion.rs` | Static↔dynamic conversion fidelity |
| `tests/data/output_schema_field_backward_compat.rs` | Absent-field YAML/static-literal backward compatibility |
