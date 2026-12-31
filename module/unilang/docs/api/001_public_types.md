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

- **CommandDefinition**: Command metadata — name, description, arguments, aliases, status, examples, auto-help flag, and per-command version-in-help visibility.
- **ArgumentDefinition**: Argument metadata — name, kind, validation rules, optional/required attributes.
- **ArgumentAttributes**: Behavioral flags for arguments — optional, multiple, sensitive, interactive.
- **Kind**: Data type enum for arguments — String, Integer, Float, Boolean, Path, File, Directory, Enum, Url, DateTime, Pattern, List, Map, JsonString, Object. Its flat-string grammar and serialize/deserialize asymmetry are a cross-cutting contract — see [007_kind_description_language.md](../invariant/007_kind_description_language.md).
- **ValidationRule**: Constraint for argument validation — Min, Max, MinLength, MaxLength, Pattern, MinItems.
- **OutputSchema**: Mandatory description of a command's successful result shape — a `Kind` plus, for record-shaped results (`Kind::Object`) or list-of-records results (`Kind::List(Box::new(Kind::Object), _)`), a list of `OutputFieldDefinition`s describing the record (or each list item). Every `CommandDefinition` carries one (`output_schema()` returns `&OutputSchema`); see [008_mandatory_output_schema.md](../invariant/008_mandatory_output_schema.md). `From<Kind>` builds a bare-kind schema, so `.output_schema( Kind::String )` is enough for text output. `check_output()` compares an `OutputData` with the schema (FR-SCHEMA-7).
- **OutputFieldDefinition**: One named field within a record-shaped `OutputSchema` — name, kind, description, and whether it may be absent from a given result.
- **CommandOutput**: Trait tying a Rust type to its `OutputSchema` and to the `OutputData` it produces — implemented for `String`, `&'static str`, the integer types, `f64`, `bool`, `PathBuf`, `Vec<T: OutputValue>`, and by `#[derive( unilang_meta::CommandOutput )]` for records. Used by `#[command]` and `register_typed()` (FR-SCHEMA-6, FR-REG-14).
- **OutputValue**: Trait for a type usable inside structured output — one record field or one list item: its `Kind`, whether it is optional, its record fields if it is a record, and its JSON form.
- **OutputData**: Standardized result for successful command execution — content, format, and optional execution timing (auto-populated by the Interpreter).
- **ErrorData**: Standardized error structure — typed `ErrorCode` enum and human-readable message.
- **Value**: Runtime argument value union type matching the `Kind` enum variants.
- **StaticCommandMap**: Opaque wrapper for compile-time optimized command maps; hides PHF implementation from downstream crates.
- **StaticCommandDefinition**: Const-compatible command definition for static storage. `new( name, namespace, description, output_schema )` takes the schema; the field isn't an `Option`.
- **StaticArgumentDefinition**: Const-compatible argument definition for static storage; converts to `ArgumentDefinition` via `From<&StaticArgumentDefinition>`. Its `new()` and `with_aliases()` refuse the reserved name `help` during constant evaluation (FR-HELP-14).
- **StaticArgumentAttributes**: Const-compatible version of `ArgumentAttributes` for static argument definitions.
- **StaticKind**: Const-compatible version of `Kind` for static argument definitions.
- **StaticValidationRule**: Const-compatible version of `ValidationRule` for static argument definitions.
- **StaticOutputSchema**: Const-compatible version of `OutputSchema` for static command definitions; converts to `OutputSchema` via `From<&StaticOutputSchema>`.
- **StaticOutputFieldDefinition**: Const-compatible version of `OutputFieldDefinition` for static output schemas.
- **VerifiedCommand**: Validated command output from the semantic analyzer — contains bound, typed argument values.
- **Pipeline**: High-level orchestration object for the Parse → SemanticAnalysis → Interpret flow.
- **CommandRegistry**: Runtime registry for command definitions and their associated routines.

### Operations

**Command Construction**: `CommandDefinition::former()` provides a type-state builder requiring at minimum a name, a description, and an output schema (`.output_schema( impl Into< OutputSchema > )`). The `end()` method provides sensible defaults for the rest; `build()` requires namespace, hint, status, and version too. There is no `CommandDefinition::new()`. `CommandName`, `NamespaceType`, `VersionType`, and `CommandStatus` newtypes enforce valid states at construction time.

**Command Registration**: `CommandRegistry` accepts commands via `register_with_routine()` (single command with full validation), `register_with_auto_help()` (with automatic `.command.help` companion), or `register_typed()`, whose routine returns a `CommandOutput` type checked against the declared schema at registration (FR-REG-14; also on `StaticCommandRegistry`). Every `CommandRegistry` registration method rejects a malformed output schema (FR-SCHEMA-5) and a parameter or alias named `help` (FR-HELP-14), each as `Error::Registration`; `StaticCommandRegistry`'s PHF commands are checked by the build script instead. `unilang::data::HELP_PARAMETER` names the reserved parameter every command accepts, and the `const fn` `is_reserved_parameter()` checks a name against it. `CommandRegistryBuilder::command_with_routine( name, description, output_schema, routine )` takes the schema explicitly. `CommandRegistryBuilder` provides a fluent builder API where `build_checked()` propagates registration errors explicitly (preferred over `build()` which silently ignores errors for backward compatibility). `CommandRegistry::set_default_command()` (or the builder's `default_command()`) optionally configures a fallback command name that an empty command path carrying arguments routes to instead of failing with an unknown-parameter error; `default_command()` reports the active configuration, or `None` if unconfigured. Strictly opt-in — a registry that never calls it sees unchanged behavior (see FR-REG-10).

**Pipeline Execution**: `Pipeline::process_command()` orchestrates the full Parse → SemanticAnalysis → Interpret flow. `process_batch()` executes multiple commands independently, collecting all results regardless of failures. `process_sequence()` stops on the first failure. `process_command_from_argv()` and `process_command_from_argv_simple()` accept OS argument arrays directly, preserving argument boundaries without re-quoting.

**Argument Extraction**: `VerifiedCommand` provides typed extraction methods — `get_string()`, `require_string()`, `get_string_normalized()`, `require_string_normalized()`, `get_integer()`, `require_integer()`, `get_float()`, `require_float()`, `get_boolean()`, `require_boolean()`, `get_path()`, `require_path()`, `get_list()`, `require_list()`, `has_argument()`, and `get_value()` — eliminating manual `Value` enum matching in command routines.

**Static Registry**: `StaticCommandMap` provides O(1) lookups via `get()`, `contains_key()`, `keys()`, `entries()`, `values()`, `len()`, and `is_empty()`. Created by the build script and integrated via `StaticCommandRegistry::from_commands()`. Supports indexing syntax with `Index<&str>` (panics if key not found).

**Configuration Utilities** (requires `json_parser` feature): Typed extraction functions support configuration parsing from `ConfigMap<S>` — a `HashMap<String, (JsonValue, S)>` typed alias. Available for u8, u16, u32, u64, i32, i64, f64, bool, String, and string arrays.

**Help Generation**: `HelpGenerator::with_verbosity()` creates a generator at a specific verbosity level. `set_verbosity()` updates the level dynamically. `verbosity()` queries the current level. Levels 0–4 range from Minimal to Comprehensive; default is Level 2 (Standard). `CommandDefinition::with_show_version_in_help(false)` (or `show_version_in_help: false` on `StaticCommandDefinition`) hides a specific command's version line from both `HelpGenerator` and `.command.help` output. `HelpGenerator::with_display_options()` (or the `UNILANG_HELP_HIDE_VERSION` environment variable, via `HelpDisplayOptions::with_env_overrides()`) provides the registry-wide default toggle for version, status, aliases, and tags; a command's own `show_version_in_help` and the registry-wide `HelpDisplayOptions.show_version` are AND-composed — either one suppressing the version line is enough to hide it.

### Error Handling

All API errors are returned as `unilang::Error` wrapping an `ErrorData` struct with a typed `ErrorCode` enum and a human-readable message. See [002_error_codes.md](002_error_codes.md) for the complete error code reference and stability guarantees.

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
| [007_kind_description_language.md](../invariant/007_kind_description_language.md) | `Kind`'s flat-string grammar and the Serialize/Deserialize asymmetry hazard |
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
| `src/registry/` | Registry types: CommandRegistry, StaticCommandMap |
| `src/pipeline/` | Pipeline types: PipelineResult |

### Tests

| File | Relationship |
|------|--------------|
| `tests/data/` | Data model and type validation tests |
| `tests/api/` | Public API contract tests |

### Guides

| File | Relationship |
|------|--------------|
| [phf_reexport.md](../phf_reexport.md) | Usage and migration guide for the public `unilang::phf` re-export |
