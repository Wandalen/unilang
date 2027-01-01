# Feature: `#[derive( CommandOutput )]`

### Scope

- **Purpose:** Define the behavioral contract for the derive that makes a record struct a typed command output
- **Responsibility:** Accepted inputs, generated schema, generated JSON output
- **In Scope:** Struct-shape restrictions, field-to-schema mapping, doc comments as descriptions, JSON output format
- **Out of Scope:** The `CommandOutput`/`OutputValue` traits and their built-in impls (`unilang` FR-SCHEMA-6), the output conformance check (`unilang` FR-SCHEMA-7)

The `unilang_meta` crate must provide `#[derive( CommandOutput )]`, implementing `unilang::data::CommandOutput` and `unilang::data::OutputValue` for a struct with named fields, so a `#[command]` function or a `register_typed()` routine can return a record whose declared schema can't drift from its output.

- **Schema:** a `Kind::Record` with one `FieldDefinition` per field, in declaration order: the field's name (a raw identifier without its `r#`), its type's `OutputValue::output_kind()`, its doc comment as the description, optional exactly when the type is `Option<T>`, and sensitive when the field carries `#[ output( sensitive ) ]`. The struct's doc comment becomes the schema's description.
- **Output:** a JSON object with one key per field, in declaration order, with format `"json"`; an absent `Option` field is written as `null`.
- **Field types:** any `OutputValue` — the scalars `unilang` implements it for, `Option<T>`, `Vec<T>`, and other derived records. A nested record is described all the way down; a record that contains itself (a tree) describes its nested occurrences as an undescribed `Object`, since it can't be spelled out by value.
- **Rejected at compile time:** enums, unions, tuple structs, unit structs, structs with no fields, generic structs, and fields whose type doesn't implement `OutputValue`.

### Cross-References

| Type | File | Responsibility |
|------|------|----------------|
| doc  | [feature/001_command_macro.md](001_command_macro.md) | `#[command]` takes its output schema from the derived impl |
| doc  | [invariant/001_macro_mandate.md](../invariant/001_macro_mandate.md) | macro_tools dependency constraint governing macro implementation |
| doc  | [unilang feature/006_web_api_modality.md](../../../unilang/docs/feature/006_web_api_modality.md) | FR-SCHEMA-6: the `CommandOutput`/`OutputValue` traits this derive implements |
