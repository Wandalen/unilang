# unilang_schema Test Suite

Integration tests through the public API. Emitted schemas are checked against the draft 2020-12 meta-schema, and against unilang itself: a schema must accept the JSON unilang accepts and refuse what it refuses.

## File Responsibility Table

| File | Responsibility |
|------|---------------|
| `kind_schema_test.rs` | Kind schemas: every variant reads back, record details survive, agreement with `json_to_value`, extensions stripped |
| `command_schema_test.rs` | Input, output and error schemas, `CommandContract`, and refusal of damaged schemas |
