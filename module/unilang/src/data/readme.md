# Data Models

Core domain types for command definitions, arguments, namespaces, and validated values.

## Files

| File | Responsibility |
|------|----------------|
| `command_definition/` | `CommandDefinition` struct, builder, and serde support |
| `argument_types.rs` | `ArgumentDefinition`, `ArgumentAttributes` |
| `validation_rule.rs` | `ValidationRule` and its text form (also compiled by the build script) |
| `reserved_parameter.rs` | The `help` parameter name every command accepts |
| `output_schema.rs` | `OutputSchema` — declared result shape, with its `fields:` form |
| `output_conformance.rs` | `OutputSchema::check_output()` — actual output against declared shape |
| `command_output.rs` | `CommandOutput`, `OutputValue` — Rust types that carry their schema |
| `kind.rs` | `Kind`, `FieldDefinition`, and the kind text form's reader and writer |
| `command_status.rs` | `CommandStatus` enum (active, deprecated, etc.) |
| `command_semantics.rs` | `Effect`, surfaces, and annotations — a command's declared behavior |
| `error_types.rs` | `ErrorData` — a failure's code, message, details, and cause |
| `error_code.rs` | `ErrorCode` and the namespaced `CustomCode` |
| `error_schema.rs` | `ErrorSchema`, `ErrorDefinition` — the failures a command declares |
| `schema_fingerprint.rs` | `SchemaFingerprint` — stable identity of a schema's shape |
| `value_conformance.rs` | `Kind::check_value()` and `ErrorSchema::check_error()` |
| `namespace.rs` | `Namespace` type for command path organization |
| `command_name.rs` | `CommandName` — validated dot-prefixed command name |
| `namespace_type.rs` | `NamespaceType` — validated empty-or-dot-prefixed namespace |
| `version_type.rs` | `VersionType` — validated non-empty version string |
