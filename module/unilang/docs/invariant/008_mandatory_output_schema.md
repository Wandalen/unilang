# Invariant: Mandatory Output Schema

### Scope

- **Purpose:** Guarantee every command describes its successful result, so output-consuming modalities never meet an undeclared command
- **Responsibility:** States the no-undeclared-output property, the two strengths of guarantee behind it, and where each authoring path enforces it
- **In Scope:** The non-`Option` `output_schema` field, per-path rejection points, schema well-formedness, typed-output correctness, the debug-build conformance check
- **Out of Scope:** `Kind → JSON Schema` translation (FR-SCHEMA-2..4), the `Kind` grammar itself (see [007_kind_description_language.md](007_kind_description_language.md)), `OutputData` formats other than `json` and text, help responses (framework text answered before the routine runs — see [009_universal_help_parameter.md](009_universal_help_parameter.md))

### Invariant Statement

Every `CommandDefinition` that exists at runtime carries a well-formed `OutputSchema`. No authoring path can produce a command without one, and no consumer handles absence: `CommandDefinition::output_schema()` returns `&OutputSchema`, and `StaticCommandDefinition::output_schema` is a plain `StaticOutputSchema`.

Two strengths of guarantee sit behind that statement:

- **Declared**, on every path: the schema exists (FR-SCHEMA-1) and its `kind` is one a result can honestly have (FR-SCHEMA-5).
- **Correct by construction**, on the typed paths: when a `CommandOutput` type produces the output — a `#[command]` function, or a routine registered with `register_typed` — the schema is derived from that same type, or compared with it at registration, so declaration and output can't disagree (FR-SCHEMA-6, FR-REG-14).

Untyped routines (`register_with_routine`, `command_with_routine`) return `OutputData`, which carries no schema. The interpreter compares their output with their declaration in debug and test builds (FR-SCHEMA-7); in release builds a host can call `check_output()` (the `OutputConformance` trait, in unilang's prelude) itself.

### Enforcement Mechanism

The type carries most of the weight. Because the field isn't an `Option`, every construction path has to supply a value, and each path turns that into an error at its earliest point — compile time for Rust code, build time for build-time YAML/JSON, load time for runtime YAML/JSON. FR-SCHEMA-1's table lists the mechanism per path. Commands the framework itself creates (the global `.help`, `.command.help` companions, the `aggregate_cli_*` demo commands) declare `Kind::String`, which is truthful for their plain-text output.

The build parses each `output_schema` into the runtime's own `OutputSchema`: `unilang_build` reads manifests with `unilang_types`, the crate that defines `Kind` and `OutputSchema` for the runtime too (see [006_build_runtime_separation.md](006_build_runtime_separation.md)). So a build-time schema, its defaults, and every `kind` in it mean exactly what they would mean at runtime, and a kind the runtime couldn't parse fails the build rather than becoming `String`. The well-formedness rule, `Kind::output_kind_error()`, lives in the same crate, and registration and the build both apply it through `output_schema_problem()`, so they can't drift apart on it.

### Violation Consequences

If any path could produce a command without a schema, every consumer of `output_schema()` would have to handle absence, and REST/MCP generation would have to either omit the response schema, publishing an untyped endpoint, or invent one, publishing a contract nobody declared. A build-time kind that silently becomes `String` fails the same way one level down: the declaration exists, but it says something its author didn't write. And a malformed schema (a record with no fields, an undescribed `Object` where the result's own record belongs) is a declaration no consumer can interpret consistently.

### Features

| File | Relationship |
|------|--------------|
| [006_web_api_modality.md](../feature/006_web_api_modality.md) | FR-SCHEMA-1 (mandatory field), FR-SCHEMA-5 (well-formedness), FR-SCHEMA-6 (typed output), FR-SCHEMA-7 (conformance check) |
| [001_command_registry.md](../feature/001_command_registry.md) | FR-REG-14: typed routine registration and its bind-time schema comparison |

### Invariants

| File | Relationship |
|------|--------------|
| [006_build_runtime_separation.md](006_build_runtime_separation.md) | The `unilang_types` crate the build and the runtime share, `Kind` and `OutputSchema` included |
| [007_kind_description_language.md](007_kind_description_language.md) | The `Kind` grammar every `output_schema` `kind` is written in |
| [009_universal_help_parameter.md](009_universal_help_parameter.md) | Help responses aren't routine output, so no output schema describes them |

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | `OutputSchema`, `CommandOutput`, `OutputValue`, `StaticOutputSchema` public type definitions |

### Sources

| File | Relationship |
|------|--------------|
| `src/data/command_definition/` | Non-`Option` field, accessor, builder typestate, serde rejection |
| `src/static_data/mod.rs` | Non-`Option` `StaticCommandDefinition::output_schema` and its constructor parameter |
| `module/unilang_types/src/kind.rs` | `Kind::output_kind_error()`, the well-formedness rule shared with the build |
| `module/unilang_types/src/output_schema.rs` | `OutputSchema` and its serde defaults, the same at build time and at run time |
| `module/unilang_types/src/command_manifest.rs`, `module/unilang_types/src/definition_rules.rs` | Rejection of a missing or unparseable schema when a manifest is read, and of a malformed one (`output_schema_problem()`) by the build and registration alike |
| `src/data/command_output.rs` | `CommandOutput`/`OutputValue`: the typed paths' single source of schema and output |
| `src/data/output_conformance.rs` | `OutputConformance::check_output()`, the conformance check for untyped routines |
| `module/unilang_build/src/codegen.rs` | Exact `StaticKind` generation for composite output kinds (`Kind::static_expr()`) |

### Tests

| File | Relationship |
|------|--------------|
| `tests/data/output_schema_mandatory.rs` | IN-1; load-time rejection and well-formedness at registration |
| `tests/data/output_schema_field_conversion.rs` | IN-2: static-to-dynamic conversion keeps the schema |
| `module/unilang_meta/tests/smoke_test.rs` | IN-3: `#[command]` schemas match what the functions return (in `unilang_meta`, since `unilang` can't depend on it) |
| `tests/registry/register_typed.rs` | Bind-time schema comparison for typed routines |
| `tests/data/output_conformance.rs` | The conformance check and its debug-build interpreter hook |
| `tests/build/output_schema_build_time.rs` | Build-time rejection and strict kinds |
| `tests/compile_fail/t60_builder_missing_output_schema.rs` | Builder without a schema doesn't compile |
| `tests/compile_fail/t61_static_literal_missing_output_schema.rs` | `StaticCommandDefinition` literal without a schema doesn't compile |
