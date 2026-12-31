# Feature: Web API Modality

### Scope

- **Purpose:** Define behavioral requirements for self-describing output schemas and the REST (OpenAPI) and MCP server modalities built on top of them
- **Responsibility:** FR-SCHEMA-1..7, FR-WEBAPI-1..7, FR-MCP-1..5: mandatory output schema declaration, schema well-formedness, typed output, output conformance, JSON Schema translation, OpenAPI generation/mapping, MCP tool-list generation/mapping
- **In Scope:** `OutputSchema` authoring and its mandatory presence on every authoring path, `CommandOutput` typed output, the debug-build conformance check, `Kind → JSON Schema` translation contract, OpenAPI document shape, MCP tool-list shape, HTTP/MCP-call-to-command mapping behavior
- **Out of Scope:** The `Kind` description-language grammar itself (see `docs/invariant/007_kind_description_language.md`), the query language (see `docs/feature/007_structured_query.md`), real authentication/authorization, any specific crate's implementation details (see roadmap `M8.2b`–`M8.6`)

### Design

Every `unilang` command describes its *inputs* fully (`arguments: Vec<ArgumentDefinition>`, populated on every authoring path). `OutputData { content: String, format: String, .. }` says nothing about the *output's* shape, so `OutputSchema` (FR-SCHEMA-1) plays the role for output that `arguments()` plays for input. It is mandatory: a command that doesn't declare its output can't be published honestly by REST or MCP, so every authoring path (YAML, builder DSL, `#[command]` proc macro, `StaticCommandDefinition`) rejects omission at the earliest point it can — compile time, build time, or load time. The field is `OutputSchema`, not `Option<OutputSchema>`: the type itself can't say "no schema", so no consumer handles absence.

Required isn't correct. Three mechanisms stack on top of the mandatory declaration: well-formedness (FR-SCHEMA-5) rejects schemas whose `fields` contradict their `kind`; typed output (FR-SCHEMA-6, FR-REG-14) derives the schema from, or checks it against, the Rust type that produces the output, so typed commands can't drift; and the conformance check (FR-SCHEMA-7) compares untyped routines' actual output with their declaration in debug and test builds.

A shared translation core (FR-SCHEMA-2) turns `Kind`/`ArgumentDefinition`/`OutputSchema` into plain JSON Schema `serde_json::Value` — one function used by both the OpenAPI generator's parameter/response schemas and MCP's `inputSchema`/`outputSchema`, so the two modalities can never drift apart on what a given `Kind` means. The translation is intentionally lossy in two small, documented ways (FR-SCHEMA-3) rather than silently wrong: `Kind::Map`'s key type is dropped (JSON object keys are always strings; this costs nothing, since `Value::Map` is already always string-keyed at runtime), and `Kind::Object`/`Kind::JsonString` render permissively — `OutputSchema.fields` is the deliberate escape hatch for anything that needs more precision than that.

REST (FR-WEBAPI-*) and MCP (FR-MCP-*) are then two thin, independent consumers of the same translation core and the same dormant `CommandDefinition` fields (`http_method_hint`, `idempotent`, `permissions`) — each protocol maps those fields through its own idiom (HTTP verb + OpenAPI vendor extension + OAuth2 scopes for REST; `readOnlyHint`/`idempotentHint` annotations for MCP, which has no permissions concept at all). Both mappers share one behavioral rule: the `interactive: true` REPL-prompting protocol has no meaning over a stateless request/response transport, so a missing interactive argument is just a missing-argument error, never a prompt.

### FR-SCHEMA-1 (Mandatory Output Schema)

Every `CommandDefinition` **must** carry an `output_schema: OutputSchema`; there is no undeclared state, and `CommandDefinition::output_schema()` returns `&OutputSchema`. Each authoring path **must** reject omission at the earliest point it allows:

| Authoring path | Rejected at | Mechanism |
|---|---|---|
| Builder DSL (`CommandDefinition::former() … end()` / `build()`) | compile time | `output_schema` is the builder's 7th typestate parameter; `end()` and `build()` exist only once it is `Set` |
| `CommandRegistryBuilder::command_with_routine( name, description, output_schema, routine )` | compile time | required parameter |
| `StaticCommandDefinition` | compile time | non-`Option` field; `StaticCommandDefinition::new()` takes it as a parameter |
| `#[unilang_meta::command]` | compile time | the function's return type must implement `CommandOutput` (FR-SCHEMA-6) |
| Runtime YAML/JSON (`load_command_definitions_from_yaml_str`/`_json_str`, `CommandRegistryBuilder::load_from_*_str`) | load time | a missing or `null` `output_schema` fails deserialization with an error naming the command |
| Build-time YAML/JSON (`build/main.rs` PHF codegen) | build time | the build fails, naming the command |
| Framework-made commands (global `.help`, `.command.help` companions, `aggregate_cli_simple`/`aggregate_cli_complex`) | — | each declares `Kind::String`; their output is plain text |

`CommandDefinition::new()` does not exist: a second construction path would be a second place to guard, and it disagreed with the builder's defaults (`idempotent: true` against `false`).

`OutputSchema.kind` **must** support three interpretations, not two: a bare scalar/collection (`fields` empty), a single named record (`kind: Kind::Object`, `fields` populated), and a list of records (`kind: Kind::List(Box::new(Kind::Object), _)`, `fields` describing one item's shape) — the last is what any "one row per X" command (e.g. a project/session listing) actually returns, and without it `OutputSchema` cannot honestly describe that common shape at all.

- **Strict build-time kinds:** the build script **must** parse each `output_schema` into the runtime's own `OutputSchema`, so each `kind`, and each field's `kind`, goes through the runtime grammar (`Kind::from_str`; the build script compiles `src/data/kind.rs` and `src/data/output_schema.rs` in through `#[path]`, unchanged), generate `StaticKind` recursively for `Enum`/`List`/`Map`, and fail the build on anything that doesn't parse. A mandatory key whose value is silently replaced by `String` isn't mandatory. Argument kinds keep their pre-existing lenient generation; changing them is a separate behavior change.
- **Cheap to write correctly:** `OutputSchema`'s `fields` and `description`, and `OutputFieldDefinition`'s `description` and `optional`, **must** default when omitted, on the runtime and the build-time path alike, so the smallest declaration is `output_schema: { kind: String }`.
- **No "no output" marker:** every routine returns text, so `Kind::String` is always truthful. A dedicated marker gets added only when a concrete command needs one.

**Implementation status:** ✅ Implemented (task 121). Non-`Option` field and accessor (`src/data/command_definition/`), 7th builder typestate parameter, hand-written serde rejecting a missing or `null` key with the command's name, `StaticCommandDefinition::new( name, namespace, description, output_schema )`, the build script's strict kind parsing and missing-schema build error (`build/codegen.rs`), the aggregator's unconditional schema emission (`src/multi_yaml/aggregator/codegen.rs`), `Kind::String` on every framework-made command, and the `cargo_unilang` scaffolding templates. Covered by `tests/data/output_schema_field_*.rs`, `tests/data/output_schema_mandatory.rs`, the `t60`/`t61` compile-fail fixtures, and `tests/build/output_schema_build_time.rs`, which runs the build script's own codegen on the fixtures under `tests/test_data/build_time/`.

**History:** M8.2a introduced the field as `Option<OutputSchema>` and required absence to stay backward compatible. Task 121 reversed that: rejecting `None` at registration couldn't reach the PHF static path, `StaticCommandRegistry::register()` doesn't validate at all, and every consumer would still have had to handle `None`.

**List-of-records clarification (M8.2a follow-up, 2026_12_12):** found while evaluating whether a real listing command (`clg`'s `.projects`) could be schema-described at all — `OutputSchema`'s doc comment only named two interpretations (bare scalar; `Object`+fields record), with no defined meaning for "a list of records." Fixed by documenting the third interpretation (`List(Box::new(Object), _)`+fields = each item's shape) in `src/data/output_schema.rs`'s doc comments, and by fixing two bugs in `src/multi_yaml/aggregator/codegen.rs::generate_kind_string()` that would have silently corrupted it: `Kind::List`/`Kind::Map` discarded their inner item/key/value `Kind` entirely and hardcoded `StaticKind::String`, and `Kind::Object` mismapped to `StaticKind::Object`'s unrelated sibling `StaticKind::JsonString`. Both are now fixed to recurse/map correctly. Covered by the `*_list_of_records*`/`*_object_kind_maps_to_static_object*` tests in `tests/data/output_schema_field_{unit,conversion,codegen}.rs`. `build/codegen.rs`, the other generator, couldn't generate `Enum`/`List`/`Map` for any `Kind`-typed field at the time; task 121 fixed that for output schemas (strict build-time kinds, above), while argument kinds still can't use them.

### FR-SCHEMA-2 (Kind-to-JSON-Schema Core)

A shared function **must** translate any `Kind` into a JSON Schema fragment (`serde_json::Value`), covering all 15 variants, and a second function **must** translate an `OutputSchema` (or a slice of `ArgumentDefinition`) into a full object schema. Both REST and MCP generation **must** consume these functions rather than re-implementing the `Kind` match.

**Implementation status:** ⚫ Not yet implemented (follow-on: `unilang_schema_export` crate).

### FR-SCHEMA-3 (Lossy Translation Documented)

Where JSON Schema cannot represent a `Kind` precisely (`Map`'s key type; `Object`/`JsonString`'s shape), the translation **must** degrade to a documented, permissive fallback rather than failing or silently guessing — see `docs/invariant/007_kind_description_language.md`.

**Implementation status:** ⚫ Not yet implemented.

### FR-SCHEMA-4 (Validation Rule Mapping)

Each `ValidationRule` variant **must** map 1:1 onto its JSON Schema keyword equivalent (`Min`→`minimum`, `Max`→`maximum`, `MinLength`→`minLength`, `MaxLength`→`maxLength`, `Pattern`→`pattern`, `MinItems`→`minItems`).

**Implementation status:** ⚫ Not yet implemented.

### FR-SCHEMA-5 (Output Schema Well-Formedness)

An `OutputSchema` whose `fields` contradict its `kind` **must** be rejected:

- record kinds (`Object`, and `List` whose item kind is `Object`) **must** declare at least one field
- every other kind **must** declare none
- field names **must** be non-empty and unique

Every `CommandRegistry` registration method (`register`, `register_or_replace`, `register_with_routine`, `register_typed`) **must** apply this check with its other validation, and the build script **must** apply it to build-time YAML/JSON. JSON whose shape isn't described is declared as `Kind::JsonString`, not as an `Object` with no fields.

**Implementation status:** ✅ Implemented (task 121) as `validate_output_schema()` (`src/command_validation.rs`), called from `validate_command_for_registration()`, and as `parse_output_schema()` in `build/validation.rs`, which `build/codegen.rs` calls for every command. Both apply the same rule, `Kind::output_fields_error()` in `src/data/kind.rs`, which the build script compiles from the same source file.

### FR-SCHEMA-6 (Typed Output)

The framework **must** provide a `CommandOutput` trait that ties a Rust type to both its schema and its output, so a typed command's schema can't drift from what it returns:

```rust,ignore
pub trait CommandOutput
{
  fn output_schema() -> OutputSchema;
  fn into_output( self ) -> OutputData;
}
```

- **Scalars:** `String` and `&'static str` → `Kind::String`; `i8`, `i16`, `i32`, `i64`, `isize`, `u8`, `u16`, `u32`, `u64`, `usize` → `Kind::Integer`; `f64` → `Kind::Float`; `bool` → `Kind::Boolean`; `PathBuf` → `Kind::Path`. Each produces format `"text"` holding the value's display form.
- **Records:** `#[derive( unilang_meta::CommandOutput )]` on a struct with named fields **must** produce `Kind::Object` with one `OutputFieldDefinition` per field, in declaration order — the field's doc comment becomes its description, the struct's doc comment the schema's, and `Option<T>` makes a field optional — and **must** serialize the value as a JSON object with format `"json"`. Each field's type implements `OutputValue`: the scalars above, `Option<T>`, `Vec<T>`, and other derived records. A nested record is described as `Object` without fields of its own; `OutputSchema`'s nesting stops at one level by design.
- **Lists:** `Vec<T>` for any `T: OutputValue` **must** produce `List(T's kind)`, carrying `T`'s fields when `T` is a derived record, serialized as a JSON array.
- **`#[command]`:** the macro **must** take the definition's schema from `< Ret as CommandOutput >::output_schema()` and convert the function's result with `CommandOutput::into_output()`. A function returning a type without an impl, or returning nothing, fails to compile.
- **Derive restrictions:** the derive **must** reject enums, unions, tuple structs, unit structs, structs with no fields, and generic structs at compile time.

`OutputData` deliberately doesn't implement `CommandOutput`: it carries no schema, so an impl would have to invent one.

**Implementation status:** ✅ Implemented (task 121). `CommandOutput`, `OutputValue`, and their impls in `src/data/command_output.rs`; `#[derive( CommandOutput )]` and the `#[command]` switch in `module/unilang_meta/src/lib.rs`. Typed routine registration is FR-REG-14 (`docs/feature/001_command_registry.md`).

### FR-SCHEMA-7 (Output Conformance Check)

In builds with `debug_assertions` (the dev and test profiles), the `Interpreter` **must** check each successful routine output against its command's declared schema and turn a mismatch into an `ErrorCode::InternalError` naming the command and the mismatch, the same way it reports a panicking routine. Release builds skip the automatic check; `OutputSchema::check_output( &OutputData )` is public so a host can run it explicitly.

| Output format | Declared kind | Requirement |
|---|---|---|
| `"json"` | `String`, `Path`, `File`, `Directory`, `Url`, `DateTime`, `Pattern` | a JSON string |
| `"json"` | `Enum(choices)` | a JSON string among `choices` |
| `"json"` | `Integer` / `Float` / `Boolean` | an integral number / any number / a boolean |
| `"json"` | `List(item)` | an array whose every element matches `item` — for a record list, each element matches the schema's `fields` |
| `"json"` | `Map(_, value)` | an object whose every value matches `value` |
| `"json"` | `Object` | an object with every non-optional field present and non-null, no undeclared field, and every present field matching its kind |
| `"json"` | `JsonString` | any JSON |
| any other | `Object`, `List`, `Map` | always a mismatch: a structured kind needs `"json"` |
| any other | `Integer` / `Float` / `Boolean` / `Enum(choices)` | the trimmed content parses as that kind |
| any other | `JsonString` | the content is valid JSON |
| any other | `String`, `Path`, `File`, `Directory`, `Url`, `DateTime`, `Pattern` | anything |

A field whose kind is `Object` accepts any JSON object, and `JsonString` accepts any JSON value: one level of nesting is the most `OutputSchema` describes. Parsing JSON needs the `json_parser` feature. Without it, a `"json"` output is checked only at the top level — the first character for strings, arrays and objects, a direct parse for numbers and booleans — and `JsonString` content isn't checked.

A help response is never checked: `help::1` and its `?`/`??` shorthands are answered during semantic analysis, before the interpreter runs (FR-HELP-3), so the page is framework text, not the routine's output, and the command's schema doesn't describe it (invariant 009).

**Implementation status:** ✅ Implemented (task 121) as `OutputSchema::check_output()` (`src/data/output_conformance.rs`), called from `Interpreter::run()` under `cfg( debug_assertions )`.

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
| [008_mandatory_output_schema.md](../invariant/008_mandatory_output_schema.md) | The no-undeclared-output property FR-SCHEMA-1/5/6/7 enforce |
| [009_universal_help_parameter.md](../invariant/009_universal_help_parameter.md) | Help responses come from the framework, so FR-SCHEMA-7 never checks them |

### Features

| File | Relationship |
|------|--------------|
| [001_command_registry.md](001_command_registry.md) | FR-REG-14: typed routine registration, the registry side of FR-SCHEMA-6 |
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
| `src/data/kind.rs` | `Kind::is_record()` and `Kind::output_fields_error()`, the FR-SCHEMA-5 rule shared with the build script |
| `src/data/command_output.rs` | FR-SCHEMA-6: `CommandOutput`, `OutputValue`, and their impls |
| `src/data/output_conformance.rs` | FR-SCHEMA-7: `OutputSchema::check_output()` |
| `src/data/command_definition/` | `output_schema` field plumbing (core, builder typestate, accessors, serde) |
| `src/command_validation.rs` | FR-SCHEMA-5: `validate_output_schema()` at registration |
| `src/interpreter.rs` | FR-SCHEMA-7: debug-build conformance hook |
| `build/codegen.rs`, `build/validation.rs` | FR-SCHEMA-1 build-time rejection and strict kinds; FR-SCHEMA-5 at build time |
| `module/unilang_meta/src/lib.rs` | FR-SCHEMA-6: `#[derive( CommandOutput )]` and the `#[command]` schema source |

### Tests

| File | Relationship |
|------|--------------|
| `tests/data/output_schema_field_unit.rs` | Builder-pattern unit coverage for `output_schema` |
| `tests/data/output_schema_field_conversion.rs` | Static↔dynamic conversion fidelity |
| `tests/data/output_schema_field_codegen.rs` | Aggregator code generation of output schemas |
| `tests/data/output_schema_mandatory.rs` | FR-SCHEMA-1/5: load-time rejection, serde defaults, well-formedness at registration |
| `tests/data/command_output.rs` | FR-SCHEMA-6: scalar and `Vec` impls, JSON serialization |
| `tests/data/output_conformance.rs` | FR-SCHEMA-7: `check_output()` rules and the interpreter hook |
| `tests/build/output_schema_build_time.rs` | FR-SCHEMA-1/5 at build time: missing schema, unparseable kind, malformed fields, `List(Object)` codegen |
| `tests/compile_fail/t60_*.rs`, `t61_*.rs` | FR-SCHEMA-1 compile-time rejection: builder and static literal without a schema |
| `module/unilang_meta/tests/ui/` | FR-SCHEMA-6: derive and `#[command]` pass and compile-fail cases |
