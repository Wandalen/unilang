# src

| File | Responsibility |
|------|----------------|
| `lib.rs` | Crate root: feature gate and public exports |
| `kind_schema.rs` | A `Kind` as JSON Schema, and back |
| `input_schema.rs` | A command's arguments as one JSON Schema object, and back |
| `output_schema.rs` | A command's output as JSON Schema, and back |
| `error_schema.rs` | A command's declared errors as JSON Schema, and back |
| `extensions.rs` | Removing `x-unilang-*` keywords for standard-only consumers |
| `contract.rs` | `CommandContract`: one command's schemas and semantics as a serde descriptor |
| `error.rs` | `SchemaError`: why a schema couldn't be read back |
