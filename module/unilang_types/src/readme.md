# unilang_types Source Directory

## Responsibility

Source code for the `unilang_types` crate — the command description types shared by the runtime and the build-time generator.

## File Responsibility Table

| File | Responsibility |
|------|---------------|
| `lib.rs` | Crate root: module declarations and re-exports |
| `text_form_error.rs` | Parse failure of a `Kind` or `ValidationRule` text (`TextFormError`) |
| `kind.rs` | The kind language and its text form (`Kind`, `FieldDefinition`) |
| `output_schema.rs` | Shape of a command's successful result (`OutputSchema`) |
| `validation_rule.rs` | Argument value constraints and their text form (`ValidationRule`) |
| `error_code.rs` | Built-in and namespaced custom error codes (`ErrorCode`, `CustomCode`) |
| `error_schema.rs` | A command's declared failures (`ErrorSchema`, `ErrorDefinition`) |
| `command_semantics.rs` | Effect, surface names and annotation keys (`Effect`, `check_exposure`) |
| `reserved_parameter.rs` | The parameter name every command shares (`HELP_PARAMETER`) |
| `schema_fingerprint.rs` | Stable shape identity and its encoding (`SchemaFingerprint`, `SchemaEncoding`) |
| `command_status.rs` | Lifecycle status and full-name construction (`CommandStatus`) |
| `validation_core.rs` | Command name, namespace and version rules |
| `argument_manifest.rs` | An argument entry as a manifest declares it (`ArgumentManifest`) |
| `command_manifest.rs` | A command entry as a manifest declares it (`CommandManifest`) |
| `definition_rules.rs` | Registration's definition rules, shared with the build |
