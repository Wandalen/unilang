# unilang_types Test Suite

Tests of the description types on their own, through the public API only. Behavior that needs the runtime — registration, conformance checks, command fingerprints — is tested in `unilang`.

## File Responsibility Table

| File | Responsibility |
|------|---------------|
| `kind_text_round_trip.rs` | `Kind` text form round-trips through `Display`, `FromStr` and serde |
| `output_schema_field_unit.rs` | `OutputSchema` and its record fields, unit-level behavior |
| `validation_rule_api_format.rs` | Regression: validation rule text format stability (BUG-095) |
| `text_form_error.rs` | Parse failures are `TextFormError`s naming the problem and the text |
| `schema_encoding.rs` | `SchemaEncoding` primitives agree with the types' own fingerprints |
| `command_manifest.rs` | A manifest entry's required fields, defaults, name forms and rejections |
