# Data Models

Core domain types for command definitions, arguments, namespaces, and validated values.

## Files

| File | Responsibility |
|------|----------------|
| `command_definition/` | `CommandDefinition` struct, builder, and serde support |
| `argument_types.rs` | `ArgumentDefinition`, `ArgumentAttributes`, `ValidationRule` |
| `reserved_parameter.rs` | The `help` parameter name every command accepts |
| `output_schema.rs` | `OutputSchema`, `OutputFieldDefinition` — declared result shape |
| `output_conformance.rs` | `OutputSchema::check_output()` — actual output against declared shape |
| `command_output.rs` | `CommandOutput`, `OutputValue` — Rust types that carry their schema |
| `kind.rs` | `Kind` enum and its parse/conversion/format impls |
| `command_status.rs` | `CommandStatus` enum (active, deprecated, etc.) |
| `error_types.rs` | Domain-specific error variants for data operations |
| `namespace.rs` | `Namespace` type for command path organization |
| `command_name.rs` | `CommandName` — validated dot-prefixed command name |
| `namespace_type.rs` | `NamespaceType` — validated empty-or-dot-prefixed namespace |
| `version_type.rs` | `VersionType` — validated non-empty version string |
