# Data Model Tests

Tests for serialization, validation, and consistency of core data structures.

## Files

| File | Responsibility |
|------|----------------|
| `command_definition.rs` | `CommandDefinition` construction, serialization, and accessors |
| `command_output.rs` | Built-in `CommandOutput` impls: schemas, output, conformance |
| `command_semantics.rs` | Declared `effect`, `surfaces` and `annotations`: loading and checks |
| `api_consistency.rs` | Cross-API consistency checks for data model interfaces |
| `error_handling.rs` | Error propagation and error type correctness |
| `error_schema.rs` | Declared errors, structured details and `CommandResult::error_data` |
| `loader.rs` | YAML/JSON loading into `CommandDefinition` structures |
| `static_data.rs` | Static command data compilation and lookup |
| `static_data_auto_help.rs` | Auto-help generation from static command definitions |
| `static_data_category.rs` | Category field handling in static command data |
| `data_model_features.rs` | CLI-level data model field and attribute rendering |
| `get_string_normalized.rs` | String normalization across data model values |
| `json_values.rs` | `value_to_json`/`json_to_value` round trips and the error JSON envelope |
| `types.rs` | Type system correctness and conversions |
| `validated_command_name.rs` | CommandName newtype validation invariants |
| `validated_namespace.rs` | Namespace newtype validation invariants |
| `validated_version_status.rs` | VersionStatus newtype validation invariants |
| `category_field_backward_compat.rs` | Category field backward compatibility guarantees |
| `category_field_codegen.rs` | Category field code generation correctness |
| `category_field_conversion.rs` | Category field type conversion and coercion |
| `category_field_edge_cases.rs` | Edge cases in category field handling |
| `category_field_unit.rs` | Category field unit-level behavior |
| `config_extraction.rs` | Configuration value extraction from command definitions |
| `kind_text_round_trip.rs` | `Kind` text form round-trips through `Display`, `FromStr` and serde |
| `output_schema_field_codegen.rs` | `output_schema` code generation correctness |
| `output_schema_field_conversion.rs` | `output_schema` static-to-dynamic conversion fidelity |
| `output_schema_field_unit.rs` | `OutputSchema` and its record fields, unit-level behavior |
| `output_schema_mandatory.rs` | Missing schemas rejected at load; malformed at registration |
| `output_conformance.rs` | `check_output()` rules and the interpreter's debug-build hook |
| `schema_fingerprint.rs` | `SchemaFingerprint` stability, shape agreement and source parity |
