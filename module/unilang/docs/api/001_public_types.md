# API: Public Types

### Scope

- **Purpose:** Document the public data structures, environment variables, and stable operations exposed to integrators
- **Responsibility:** Public types, operations, error handling contract, environment variables, compatibility guarantees
- **In Scope:** Public structs, enums, environment variables, API operations, compatibility guarantees
- **Out of Scope:** Internal implementation details, vision/scope, migration history, architectural decisions

### Abstract

The `unilang` public API surface provides integrators with `CommandDefinition`, `ArgumentDefinition`, `CommandRegistry`, `Pipeline`, `Value`, `Kind`, `StaticCommandDefinition`, and related types for building multi-modal command-line utilities. The API is organized into type definitions, registration operations, execution operations, and argument extraction operations.

### Public Type Surface

The public API exposes the following data structures to integrators:

- **CommandDefinition**: Command metadata — name, description, arguments, aliases, status, examples, auto-help flag, per-command version-in-help visibility, listing metadata (`short_desc`, `hidden_from_list`, `priority`, `group`), output and error schemas, and declared semantics: `effect()` (`Option<Effect>`, `None` when undeclared), `surfaces()` (the surfaces it's exposed on; empty means all — `is_exposed_on( surface )` answers for one), and `annotations()` (an open map of dotted lowercase keys to text).
- **Effect**: What running a command does to the world — `ReadOnly`, `Mutating` or `Destructive` (text forms `read_only`, `mutating`, `destructive`). Surfaces derive from it, e.g. MCP's read-only and destructive hints. `SURFACE_CLI`, `SURFACE_REPL`, `SURFACE_MCP` and `SURFACE_HTTP` name the built-in surfaces; any `[a-z][a-z0-9_-]*` name is allowed.
- **ArgumentDefinition**: Argument metadata — name, kind, validation rules, optional/required attributes.
- **ArgumentAttributes**: Behavioral flags for arguments — optional, multiple, sensitive, interactive.
- **Kind**: The one recursive language describing arguments, outputs and error details — String, Integer, Float, Boolean, Path, File, Directory, Enum, Url, DateTime, Pattern, List, Map, JsonString, Object, Bytes, Nullable, Union, Record; `FieldDefinition` is one named, typed field of a `Record`. Its text grammar, which round-trips through `Display`/`FromStr` and serde, is a cross-cutting contract — see [007_kind_description_language.md](../invariant/007_kind_description_language.md).
- **ValidationRule**: Constraint for argument validation — Min, Max, MinLength, MaxLength, Pattern, MinItems.
- **OutputSchema**: Mandatory description of a command's successful result — a `Kind`, which is the whole shape (a scalar, a `Record`, a `List(Record(...))`, records nested at any depth), a description, and a `sensitive` flag. Every `CommandDefinition` carries one (`output_schema()` returns `&OutputSchema`); see [008_mandatory_output_schema.md](../invariant/008_mandatory_output_schema.md). `From<Kind>` builds a schema from a kind, so `.output_schema( Kind::String )` is enough for text output. `check_output()` compares an `OutputData` with the schema (FR-SCHEMA-7), and `output_json()` (feature `json_parser`) reads a conforming output as the JSON value its kind describes, as MCP and HTTP replies carry it. A sensitive schema's mismatch names the kind, never the content.
- **FieldDefinition**: One named field of a `Kind::Record` — name, kind, description, and whether it is optional or sensitive; output records and error details use it alike.
- **CommandOutput**: Trait tying a Rust type to its `OutputSchema` and to the `OutputData` it produces — implemented for `String`, `&'static str`, the integer types, `f64`, `bool`, `PathBuf`, `Vec<T: OutputValue>`, and by `#[derive( unilang_meta::CommandOutput )]` for records. Used by `#[command]` and `register_typed()` (FR-SCHEMA-6, FR-REG-14).
- **OutputValue**: Trait for a type usable inside structured output — one record field or one list item: its `Kind`, whether it is optional, its record fields if it is a record, and its JSON form.
- **OutputData**: Standardized result for successful command execution — content, format, and optional execution timing (auto-populated by the Interpreter).
- **ErrorData**: Standardized error structure — typed `ErrorCode`, human-readable message, optional structured `details` (a boxed `Value`) and optional `source` error.
- **ErrorCode**: Built-in error codes plus `Custom(CustomCode)` for integrators' namespaced codes; see [002_error_codes.md](002_error_codes.md) and [type/005](../type/005_custom_code.md).
- **ErrorSchema** / **ErrorDefinition**: The failures a command declares — each a custom code, a description, and optionally the `Kind` of its details. `check_error()` compares an `ErrorData` with the schema; debug builds run it on every routine error.
- **SchemaFingerprint**: A stable 64-bit identity of a schema's shape, from `Kind::fingerprint()`, `OutputSchema::fingerprint()`, `ErrorSchema::fingerprint()` and `CommandDefinition::schema_fingerprint()`. Equal exactly for schemas that promise consumers the same data, whatever their descriptions and record field order, and the same in every process and build, so plugins, clients and caches can deduplicate schemas and detect skew by it; 16 hex digits as text (`Display`/`FromStr`). See FR-REG-17.
- **Value**: Runtime argument value union type matching the `Kind` enum variants.
- **StaticCommandMap**: Opaque wrapper for compile-time optimized command maps; hides PHF implementation from downstream crates.
- **StaticCommandDefinition**: Const-compatible command definition for static storage. `new( name, namespace, description, output_schema )` takes the schema; the field isn't an `Option`.
- **StaticArgumentDefinition**: Const-compatible argument definition for static storage; converts to `ArgumentDefinition` via `From<&StaticArgumentDefinition>`. Its `new()` and `with_aliases()` refuse the reserved name `help` during constant evaluation (FR-HELP-14).
- **StaticArgumentAttributes**: Const-compatible version of `ArgumentAttributes` for static argument definitions.
- **StaticKind**: Const-compatible version of `Kind` for static argument, output and error-detail kinds.
- **StaticValidationRule**: Const-compatible version of `ValidationRule` for static argument definitions.
- **StaticOutputSchema**: Const-compatible version of `OutputSchema` for static command definitions; converts to `OutputSchema` via `From<&StaticOutputSchema>`.
- **StaticFieldDefinition**: Const-compatible version of `FieldDefinition`, one field of a `StaticKind::Record`.
- **StaticErrorDefinition**: Const-compatible version of `ErrorDefinition`; a `StaticCommandDefinition`'s `error_schema` is a slice of them, alongside its `effect`, `surfaces` and `annotations`.
- **VerifiedCommand**: Validated command output from the semantic analyzer — contains bound, typed argument values.
- **Pipeline**: High-level orchestration object for the Parse → SemanticAnalysis → Interpret flow.
- **CommandRegistry**: Runtime registry for command definitions and their associated routines.
- **SharedCommandRegistry**: A registry some threads update while others run commands from it. `load()` gives an `Arc<CommandRegistry>` snapshot that never changes, to run against (`Pipeline::new( shared.load() )`); `update()` applies a change to a copy and publishes it only if the change succeeds, so readers see an update completely or not at all.
- **VersionRequirement**: Which versions of a command a caller accepts, in Cargo's forms (`*`, `=1.4.2`, `^1.4`, bare `1.4`); `CommandRegistry::command_matching( name, &requirement )` returns the command only when its version satisfies it.
- **ExecutionContext**: What a command runs with: a trace id, a deadline, a `CancellationToken`, the surface the call came through, typed extensions (`with_extension( value )`, `extension::< T >()`) and an `OutputSink`. Built with `with_*` methods; `check_interrupted()` reports `Cancelled` or `DeadlineExceeded` for a routine to return between steps of long work.
- **CancellationToken**: A cancellation signal shared by its clones. Cooperative: the interpreter checks it before each command starts, and a routine between steps (`ExecutionContext::check_interrupted`); async code awaits `cancelled()`.
- **OutputSink**: Receives output a routine streams while it runs (`ExecutionContext::emit`) — progress lines, partial results; each surface decides what a chunk becomes. Any `Fn( OutputData ) + Send + Sync` closure is one.
- **AsyncCommandRoutine** / **CommandFuture**: An async routine (feature `async`) — a closure from `VerifiedCommand` and `ExecutionContext` to a boxed, `Send` future of `Result<OutputData, ErrorData>`. No runtime is pulled in: any executor drives the future, and the sync entry points block on it.

### Operations

**Command Construction**: `CommandDefinition::former()` provides a type-state builder requiring at minimum a name, a description, and an output schema (`.output_schema( impl Into< OutputSchema > )`). The `end()` method provides sensible defaults for the rest; `build()` requires namespace, hint, status, and version too. There is no `CommandDefinition::new()`. `CommandName`, `NamespaceType`, `VersionType`, and `CommandStatus` newtypes enforce valid states at construction time.

**Command Registration**: `CommandRegistry` accepts commands via `register_with_routine()` (single command with full validation), `register_with_auto_help()` (with automatic `.command.help` companion), or `register_typed()`, whose routine returns a `CommandOutput` type checked against the declared schema at registration (FR-REG-14; also on `StaticCommandRegistry`). `register_async()` (feature `async`) registers a command with an `AsyncCommandRoutine`; `async_routine( name )` looks one up. Every `CommandRegistry` registration method rejects a malformed output schema (FR-SCHEMA-5), a parameter or alias named `help` (FR-HELP-14), and an invalid or repeated surface name or an invalid annotation key, each as `Error::Registration`; `StaticCommandRegistry`'s PHF commands are checked by the build script instead. `unilang::data::HELP_PARAMETER` names the reserved parameter every command accepts, and the `const fn` `is_reserved_parameter()` checks a name against it. `CommandRegistryBuilder::command_with_routine( name, description, output_schema, routine )` takes the schema explicitly. `CommandRegistryBuilder` provides a fluent builder API where `build_checked()` propagates registration errors explicitly (preferred over `build()` which silently ignores errors for backward compatibility). `CommandRegistry::set_default_command()` (or the builder's `default_command()`) optionally configures a fallback command name that an empty command path carrying arguments routes to instead of failing with an unknown-parameter error; `default_command()` reports the active configuration, or `None` if unconfigured. Strictly opt-in — a registry that never calls it sees unchanged behavior (see FR-REG-10).

**Pipeline Execution**: `Pipeline::process_command()` orchestrates the full Parse → SemanticAnalysis → Interpret flow and returns a `CommandResult`; a failed one carries the structured `ErrorData` in `error_data` beside the text in `error`. `process_batch()` executes multiple commands independently, collecting all results regardless of failures. `process_sequence()` stops on the first failure. `process_command_from_argv()` and `process_command_from_argv_simple()` accept OS argument arrays directly, preserving argument boundaries without re-quoting. `process_command_async()` (feature `async`) awaits an async routine on the caller's executor instead of blocking on it.

**JSON Calls** (feature `json_parser`): `Pipeline::process_json_command( name, &arguments, context )` runs a command from a JSON object of arguments under canonical names — the entry point for adapters such as MCP and HTTP — and `process_json_command_async()` (with `async`) awaits it. `SemanticAnalyzer::verify_json_call()` does the checking: each value is read by its argument's kind (`unilang::types::json_to_value`, whose counterpart `value_to_json` converts a `Value` back), unknown names are refused, a missing optional argument takes its default, and a missing required one is `ArgumentMissing` even when interactive, since a JSON call has no one to prompt. `ErrorData::to_json()` gives the `{ code, message, details }` envelope adapters report.

**Argument Extraction**: `VerifiedCommand` provides typed extraction methods — `get_string()`, `require_string()`, `get_string_normalized()`, `require_string_normalized()`, `get_integer()`, `require_integer()`, `get_float()`, `require_float()`, `get_boolean()`, `require_boolean()`, `get_path()`, `require_path()`, `get_list()`, `require_list()`, `has_argument()`, and `get_value()` — eliminating manual `Value` enum matching in command routines.

**Static Registry**: `StaticCommandMap` provides O(1) lookups via `get()`, `contains_key()`, `keys()`, `entries()`, `values()`, `len()`, and `is_empty()`. Created by the build script and integrated via `StaticCommandRegistry::from_commands()`. Supports indexing syntax with `Index<&str>` (panics if key not found).

**Configuration Utilities** (requires `json_parser` feature): Typed extraction functions support configuration parsing from `ConfigMap<S>` — a `HashMap<String, (JsonValue, S)>` typed alias. Available for u8, u16, u32, u64, i32, i64, f64, bool, String, and string arrays.

**Help Generation**: `HelpGenerator::with_verbosity()` creates a generator at a specific verbosity level. `set_verbosity()` updates the level dynamically. `verbosity()` queries the current level. Levels 0–4 range from Minimal to Comprehensive; default is Level 2 (Standard). `CommandDefinition::with_show_version_in_help(false)` (or `show_version_in_help: false` on `StaticCommandDefinition`) hides a specific command's version line from both `HelpGenerator` and `.command.help` output. `HelpGenerator::with_display_options()` (or the `UNILANG_HELP_HIDE_VERSION` environment variable, via `HelpDisplayOptions::with_env_overrides()`) provides the registry-wide default toggle for version, status, aliases, and tags; a command's own `show_version_in_help` and the registry-wide `HelpDisplayOptions.show_version` are AND-composed — either one suppressing the version line is enough to hide it.

### Error Handling

All API errors are returned as `unilang::Error` wrapping an `ErrorData` struct with a typed `ErrorCode` enum, a human-readable message and optional structured details; `Error::to_error_data()` gives the `ErrorData` for any variant. See [002_error_codes.md](002_error_codes.md) for the complete error code reference and stability guarantees.

### Environment Variables

| Variable | Purpose | Example |
| :--- | :--- | :--- |
| `UNILANG_VERBOSITY` | Sets logging verbosity for CLI binaries (0=quiet, 1=normal, 2=debug) | `2` |
| `UNILANG_HELP_VERBOSITY` | Controls help output detail level (0=Minimal, 1=Basic, 2=Standard/DEFAULT, 3=Detailed, 4=Comprehensive) | `2` |
| `UNILANG_HELP_HIDE_VERSION` | Sets `HelpDisplayOptions.show_version` to `false` when set, suppressing the version line from every help route alike (`help::1`, `?`/`??`, `.command.help`) — the registry-wide default, AND-composed with the per-command `show_version_in_help` flag. | `1` |

### Compatibility Guarantees

- Semver: Breaking changes increment major version
- `StaticCommandDefinition` fields are additive — new fields have defaults (no breaking change) — except where a requirement makes a field mandatory: `output_schema` became a required constructor parameter in a breaking release (FR-SCHEMA-1)
- Environment variable names are stable after v1.0

### Analyses

| File | Relationship |
|------|--------------|
| [001_api_analysis.md](../analysis/001_api_analysis.md) | Analysis of public type usage patterns and boilerplate |

### APIs

| File | Relationship |
|------|--------------|
| [002_error_codes.md](002_error_codes.md) | Error codes stable API contract |

### Architectures

| File | Relationship |
|------|--------------|
| [004_implementation_details.md](../architecture/004_implementation_details.md) | Internal implementation of StaticCommandMap |

### Features

| File | Relationship |
|------|--------------|
| [001_command_registry.md](../feature/001_command_registry.md) | CommandRegistry and CommandDefinition types |
| [002_argument_system.md](../feature/002_argument_system.md) | ArgumentDefinition and Kind types |
| [003_pipeline.md](../feature/003_pipeline.md) | Pipeline operations |
| [004_help_system.md](../feature/004_help_system.md) | HelpGenerator and help verbosity |
| [006_web_api_modality.md](../feature/006_web_api_modality.md) | OutputSchema, CommandOutput, and the conformance check |

### Invariants

| File | Relationship |
|------|--------------|
| [002_non_functional_requirements.md](../invariant/002_non_functional_requirements.md) | NFRs that govern API performance |
| [007_kind_description_language.md](../invariant/007_kind_description_language.md) | `Kind`'s text grammar and its round-trip contract |
| [008_mandatory_output_schema.md](../invariant/008_mandatory_output_schema.md) | Every command declares a well-formed `OutputSchema` |
| [009_universal_help_parameter.md](../invariant/009_universal_help_parameter.md) | Every command accepts `help`, which `HELP_PARAMETER` names and registration reserves |

### Types

| File | Relationship |
|------|--------------|
| [001_command_name.md](../type/001_command_name.md) | CommandName validated newtype for command identifiers |
| [002_namespace_type.md](../type/002_namespace_type.md) | NamespaceType validated newtype for namespace identifiers |
| [003_version_type.md](../type/003_version_type.md) | VersionType validated newtype for version strings |
| [004_command_status.md](../type/004_command_status.md) | CommandStatus lifecycle enum for command metadata |

### Sources

| File | Relationship |
|------|--------------|
| `src/data/` | Core data types: CommandDefinition, argument types, validated types |
| `src/registry/` | Registry types: CommandRegistry, SharedCommandRegistry, VersionRequirement, StaticCommandMap |
| `src/pipeline/` | Pipeline types: PipelineResult; text, argv, async and JSON entry points |
| `src/interpreter/` | ExecutionContext, CancellationToken, OutputSink |

### Tests

| File | Relationship |
|------|--------------|
| `tests/data/` | Data model and type validation tests |
| `tests/api/` | Public API contract tests |

### Guides

| File | Relationship |
|------|--------------|
| [phf_reexport.md](../phf_reexport.md) | Usage and migration guide for the public `unilang::phf` re-export |
