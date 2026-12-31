# Invariant Spec: Mandatory Output Schema

### Scope

- **Purpose:** Verify the property defined in `docs/invariant/008_mandatory_output_schema.md`: every command that exists at runtime carries a well-formed output schema, and typed commands' schemas can't drift from their output
- **Responsibility:** Test cases confirming that each construction path either supplies a schema or is rejected, and that framework-made commands declare one
- **In Scope:** Non-`Option` accessor, framework-made commands, static-to-dynamic conversion, typed-output correctness
- **Out of Scope:** Per-path rejection details (covered by `feature/06_web_api_modality.md` FT-1..FT-5); conformance rules (FT-7)

### IN-1: Every command in a fresh registry, including framework-made ones, declares `Kind::String`

- **Given:** A `CommandRegistry::new()` (which registers the global `.help`) plus one user command `.greet` registered with auto help, so `.greet.help` is generated
- **When:** `output_schema()` is read for `.help`, `.greet.help`, and every command `commands()` returns
- **Then:** `.help` and `.greet.help` declare `Kind::String` with no fields; every command returned has a schema (the accessor returns `&OutputSchema`, so absence can't be expressed)

### IN-2: Static-to-dynamic conversion carries the static schema through unchanged

- **Given:** A `StaticCommandDefinition` built with `StaticCommandDefinition::new( ".s", "", "d", schema )`, where `schema` is a `List(Object)` with two fields, one optional
- **When:** It is converted with `CommandDefinition::from( &STATIC )`
- **Then:** The converted `output_schema()` equals the dynamic equivalent: same kind, same fields in order, same optionality and descriptions

### IN-3: A `#[command]` function's schema matches what it returns

- **Given:** `#[command]` functions returning `String`, `i64`, and a `#[derive( CommandOutput )]` record
- **When:** Each registration function's definition is read and each wrapper is called
- **Then:** Each definition's schema equals `< Ret as CommandOutput >::output_schema()`, and each produced output passes `check_output()` against that schema
