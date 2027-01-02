# API: Error Codes

### Scope

- **Purpose:** Specify the public error code taxonomy as a stable API contract for all integrators
- **Responsibility:** Canonical error code names, their string representations, semantic meaning, and stability guarantees
- **In Scope:** All public `ErrorCode` enum variants, their string forms, when each is produced, and how to detect them
- **Out of Scope:** Internal error wrapping mechanics, logging configuration, panic recovery strategies

### Abstract

The `unilang` framework communicates all recoverable errors through a typed `ErrorCode` enum. Every `ErrorData` value produced by the pipeline carries a variant from this enum, providing compile-time safety when matching errors in integrator code. The enum replaces the former string-based error codes and eliminates typo-prone string comparison at error-handling sites.

Codes come from two disjoint spaces: the built-in catalog below (bare upper-case text such as `UNILANG_COMMAND_NOT_FOUND`) and integrators' own namespaced codes (`billing.CARD_DECLINED`, see [type/005](../type/005_custom_code.md)). A command declares the custom codes it can report, with the kind of each one's structured details, in its `error_schema`.

### Operations

Integrators interact with error codes in two ways:

**Matching on pipeline results:** When a command fails, the `CommandResult` returned by `Pipeline::process_command` (and its siblings) carries the whole `ErrorData` in `result.error_data`; its `ErrorCode` variant is `error_data.code`. Integrators match this variant to distinguish recoverable conditions (such as `ArgumentInteractiveRequired`) from hard failures (such as `CommandNotFound`), and read `error_data.details` for a declared code's structured details. `result.error` keeps the human-readable text.

**Detecting special conditions:** Two error codes represent non-failure conditions that require special handling. `HelpRequested` signals that the user asked for help (`help::1`, or its `?`/`??` shorthand) rather than executing a command — the pipeline converts this to a successful output before returning, so integrators using `Pipeline` normally never see it directly. `ArgumentInteractiveRequired` signals that a mandatory interactive argument was not supplied; REPL implementations intercept this to prompt the user before retrying execution.

**Error code reference:**

| `ErrorCode` Variant | String Representation | Produced when |
|---------------------|----------------------|---------------|
| `CommandNotFound` | `UNILANG_COMMAND_NOT_FOUND` | Input command path does not match any registered command or alias |
| `ArgumentMissing` | `UNILANG_ARGUMENT_MISSING` | A required argument (non-optional, no default) was not provided |
| `ArgumentTypeMismatch` | `UNILANG_ARGUMENT_TYPE_MISMATCH` | Argument value cannot be coerced to the declared `Kind` |
| `TooManyArguments` | `UNILANG_TOO_MANY_ARGUMENTS` | More positional arguments were supplied than the command declares |
| `UnknownParameter` | `UNILANG_UNKNOWN_PARAMETER` | A named parameter (`name::value`) is not defined in the command (includes typo suggestions when Levenshtein distance ≤ 2) |
| `ValidationRuleFailed` | `UNILANG_VALIDATION_RULE_FAILED` | An argument value violates a declared `ValidationRule` (Min, Max, MinLength, MaxLength, Pattern, MinItems) |
| `ArgumentInteractiveRequired` | `UNILANG_ARGUMENT_INTERACTIVE_REQUIRED` | A mandatory argument has `interactive: true` and was not supplied in command text; the calling modality should prompt the user. A JSON call reports `ArgumentMissing` instead: it has no one to prompt (FR-WEBAPI-6, FR-MCP-4) |
| `CommandAlreadyExists` | `UNILANG_COMMAND_ALREADY_EXISTS` | A duplicate command name was registered (including auto-generated `.command.help` entries) |
| `CommandNotImplemented` | `UNILANG_COMMAND_NOT_IMPLEMENTED` | A command is registered in the registry but has no bound routine |
| `TypeMismatch` | `UNILANG_TYPE_MISMATCH` | A type conversion or internal type mismatch error not covered by `ArgumentTypeMismatch` |
| `HelpRequested` | `HELP_REQUESTED` | A help request (`help::1`, or an unquoted `?` or `??`) triggered help display; the `Pipeline` converts this to a successful `OutputData` before returning to integrators |
| `InternalError` | `UNILANG_INTERNAL_ERROR` | An unexpected system error with no user-actionable recovery path; also, in debug builds, a routine error that doesn't match the command's `error_schema` (the routine's own error is kept as its `source`) |
| `ParseError` | `UNILANG_PARSE_ERROR` | The input text couldn't be parsed into a command |
| `Cancelled` | `UNILANG_CANCELLED` | The execution context's cancellation token was cancelled before the command ran |
| `DeadlineExceeded` | `UNILANG_DEADLINE_EXCEEDED` | The execution context's deadline passed before the command ran |
| `Custom(CustomCode)` | The namespaced code itself, e.g. `billing.CARD_DECLINED` | A routine reports a domain-specific failure; build one with `ErrorCode::custom( "billing.CARD_DECLINED" )`, which rejects bare text and the reserved `unilang` namespace |

`ErrorCode::BUILTIN` lists every built-in variant, in the order `ErrorCode` declares them.

### Error Handling

All errors propagate as `unilang::Error`, which wraps `ErrorData`. The `ErrorData` type exposes:
- `code: ErrorCode` — the typed variant for programmatic matching
- `message: String` — a human-readable description with context (argument name, command name, suggestions)
- `details: Option<Box<Value>>` — structured details, set with `ErrorData::with_details`; a declared code's details have the kind its declaration names. Boxed, so an `ErrorData` stays small enough to travel in every `Result`
- `source: Option<Box<ErrorData>>` — the error this one wraps, if any

`ErrorData::to_json()` (feature `json_parser`) gives the envelope `{ "code", "message", "details" }`, `details` only when present, that JSON projections report: `unilang_mcp` as an `isError` tool result, `unilang_http` as a response body with the code's status. The `source` chain stays out of it, since it explains the failure to the host rather than to the caller.

**Declaring a command's errors:** `error_schema` lists the custom codes a command can report, each with a description and, optionally, the `Kind` of its details (`CommandDefinition::former().error_schema( … )`, or in a manifest):

```yaml
error_schema:
  - code: storage.ETAG_MISMATCH
    description: The stored version changed since it was read
    details: Record(expected:String,actual:String)
```

Built-in codes need no declaration. In debug builds the interpreter checks every error a routine returns against the declaration — an undeclared custom code, missing details, or details of the wrong kind become an `InternalError` naming the mismatch — the failure-side twin of the `output_schema` check. Release builds pass routine errors through unchanged.

The recommended pattern for handling interactive arguments in a REPL loop is to match `ErrorCode::ArgumentInteractiveRequired` on error, prompt the user for the missing argument's value, then re-invoke the pipeline with the argument explicitly supplied.

The `HelpRequested` code is an internal pipeline signal. Integrators using `Pipeline::process_command` receive successful `OutputData` containing formatted help text when help is requested — no special error handling is required at the integrator level.

<!-- BUG-156 task/unilang/bug/156_spec_mirrors_describe_nonexistent_api.md — the first guarantee calls every built-in string UNILANG_*, though HelpRequested's is HELP_REQUESTED -->

### Compatibility Guarantees

- Existing `ErrorCode` variants and their `UNILANG_*` string representations are stable after v1.0 and will not be renamed or removed
- `ErrorCode` is `#[non_exhaustive]` — new named variants may be added in minor releases, and the compiler *requires* a wildcard (`_`) arm in any match written outside `unilang_types`, where it's defined (`unilang`'s own matches included), not merely recommends one
- `Custom(CustomCode)` lets integrators carry a domain-specific code without waiting for a new named variant. Custom codes are namespaced and built-in codes never contain a `.`, so the two spaces can't collide: `as_str()` then `parse()` gives back the same code for every code, and a new built-in code can never take over a custom one. `FromStr` returns `Err(CustomCodeError)` for bare text that names no built-in code
- The `InternalError` string representation (`UNILANG_INTERNAL_ERROR`) is stable; its message field is not guaranteed stable
- The `ErrorCode` enum implements `Display`, `FromStr`, `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`, and serde `Serialize`/`Deserialize` (as its text form)

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](001_public_types.md) | Defines the ErrorCode type referenced in this catalog |

### Types

| File | Relationship |
|------|--------------|
| [005_custom_code.md](../type/005_custom_code.md) | Namespaced custom codes and their validation |

### Features

| File | Relationship |
|------|--------------|
| [001_command_registry.md](../feature/001_command_registry.md) | FR-REG-* produce `CommandAlreadyExists`, `CommandNotFound` |
| [005_repl_interactive.md](../feature/005_repl_interactive.md) | FR-INTERACTIVE-1 produces `ArgumentInteractiveRequired` |

### Invariants

| File | Relationship |
|------|--------------|
| [002_non_functional_requirements.md](../invariant/002_non_functional_requirements.md) | NFR-ROBUST-1 mandates structured `ErrorData` for all user-facing errors |

### Sources

| File | Relationship |
|------|--------------|
| `module/unilang_types/src/error_code.rs` | ErrorCode enum and CustomCode, re-exported by `unilang::data` (`src/error.rs` only consumes the type, it does not define it) |
| `src/data/error_types.rs` | ErrorData definition |
| `module/unilang_types/src/error_schema.rs` | ErrorSchema and ErrorDefinition |
| `src/data/value_conformance.rs` | `ErrorConformance::check_error` and `ValueConformance::check_value`, implemented for `ErrorSchema` and `Kind` |

### Tests

| File | Relationship |
|------|--------------|
| `tests/api/error_codes.rs` | AP-1..17 error code taxonomy, string forms, derives, type-mismatch, catalog match, non-exhaustive wildcard, Custom round-trip |
| `tests/data/error_schema.rs` | Declared errors, details checks, `CommandResult::error_data` |
| `tests/data/error_handling.rs` | Error code construction and matching |
