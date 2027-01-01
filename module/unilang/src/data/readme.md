# Data Models

Core domain types for command definitions, arguments, namespaces, and validated values.

The description types — `Kind`, `FieldDefinition`, `ValidationRule`, `OutputSchema`, `CommandStatus`, `ArgumentAttributes`, `ErrorCode`, `CustomCode`, `ErrorSchema`, `ErrorDefinition`, `SchemaFingerprint`, `Effect` — and the reserved `help` parameter rule are defined in the `unilang_types` crate, which the build-time generator `unilang_build` reads manifests with too. `data.rs` re-exports them as part of this module's interface.

## Files

| File | Responsibility |
|------|----------------|
| `command_definition/` | `CommandDefinition` struct, builder, and serde support |
| `argument_types.rs` | `ArgumentDefinition`, configured by `ArgumentAttributes` |
| `output_conformance.rs` | `OutputConformance::check_output()`/`output_json()` — actual output against declared shape |
| `command_output.rs` | `CommandOutput`, `OutputValue` — Rust types that carry their schema |
| `error_types.rs` | `ErrorData` — a failure's code, message, details, and cause |
| `schema_fingerprint.rs` | `CommandDefinition::schema_fingerprint()` — stable identity of a command's interface |
| `value_conformance.rs` | `ValueConformance::check_value()` and `ErrorConformance::check_error()` |
| `namespace.rs` | `Namespace` type for command path organization |
| `command_name.rs` | `CommandName` — validated dot-prefixed command name |
| `namespace_type.rs` | `NamespaceType` — validated empty-or-dot-prefixed namespace |
| `version_type.rs` | `VersionType` — validated non-empty version string |
