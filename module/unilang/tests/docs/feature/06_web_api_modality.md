# Feature Spec: Web API Modality — Output Schema

### Scope

- **Purpose:** Verify the implemented FR-SCHEMA requirements: mandatory output schema, well-formedness, typed output, and the conformance check
- **Responsibility:** Test cases covering omission rejection on every authoring path, strict build-time kinds, YAML defaults, well-formedness at registration and build time, `CommandOutput` impls and derive, and `check_output()` rules
- **In Scope:** FR-SCHEMA-1 (mandatory output schema), FR-SCHEMA-5 (well-formedness), FR-SCHEMA-6 (typed output), FR-SCHEMA-7 (output conformance check)
- **Out of Scope:** FR-SCHEMA-2..4, FR-WEBAPI-*, FR-MCP-* (not implemented); typed routine registration (FR-REG-14, see `01_command_registry.md` FT-30)

### FT-1: Runtime YAML and JSON without an output schema fail to load, naming the command

- **Given:** A YAML command list where `.ok` declares `output_schema: { kind: String }` and `.missing` declares none; the same list with `.missing` declaring `output_schema: null`; and the JSON equivalents
- **When:** Each is passed to `load_command_definitions_from_yaml_str` / `load_command_definitions_from_json_str`
- **Then:** Every call returns `Err` whose message names `.missing` and `output_schema`; a list where every command declares a schema loads, and `output_schema()` returns the declared kind

### FT-2: The smallest YAML declaration is a bare kind

- **Given:** A YAML command declaring `output_schema: { kind: Integer }` with no `fields` or `description`, and an `Object` schema whose single field gives only `name` and `kind`
- **When:** Both are loaded at runtime
- **Then:** Both load; the first has empty `fields` and `description`; the field has an empty description and `optional == false`

### FT-3: Builder and static literal without a schema don't compile

- **Given:** `tests/compile_fail/t60_builder_missing_output_schema.rs` (a `former()` chain with name and description but no `.output_schema()`, ending in `.end()`) and `t61_static_literal_missing_output_schema.rs` (a `StaticCommandDefinition` struct literal without the field)
- **When:** trybuild compiles them
- **Then:** Both fail: the first because `end()` doesn't exist while the schema typestate is `NotSet`, the second with a missing-field error naming `output_schema`

### FT-4: A build-time manifest without a schema, or with an unparseable kind, fails the build

- **Given:** Build-time manifests in `tests/test_data/build_time/`: one command with no `output_schema`, one with `kind: Strng`, one with a field whose kind is `Strng`, one `Object` schema with no fields, and a valid one declaring `kind: List(Object)` with fields plus a field of kind `Enum(low,high)`
- **When:** Each manifest goes through `unilang_build`, the generator every crate's build script calls (`tests/build/codegen_harness.rs`)
- **Then:** The first four fail the build, the message naming the file, the command and the problem; the valid one generates its list of records as `StaticKind::List( &StaticKind::Record( … ), None )` with the field as `StaticKind::Enum( &[ "low", "high" ] )`, and no `StaticKind::String` anywhere

### FT-5: Malformed schemas are rejected at registration

- **Given:** Definitions whose schema is `Object` with no fields, `String` with one field, `List(Object)` with no fields, `Object` with two fields of the same name, and `Object` with an empty field name
- **When:** Each is passed to `CommandRegistry::register()` and `register_with_routine()`
- **Then:** Every call returns `Err` naming the command and the specific problem; `Object` with one field and `List(String)` with none register

### FT-6: Scalar and `Vec` impls produce the declared schema and matching output

- **Given:** Values of `String`, `&'static str`, each integer type, `f64`, `bool`, `PathBuf`, `Vec<String>`, and `Vec<i64>`
- **When:** `output_schema()` and `into_output()` are called
- **Then:** Scalars report their kind with empty fields and produce format `"text"` with the display form; `Vec<T>` reports `List(T's kind)` and produces a JSON array; every produced output passes `check_output()` against its own schema

### FT-7: `check_output()` accepts conforming output and names each kind of mismatch

- **Given:** A record schema (`name: String`, `count: Integer`, `note: String` optional), a record-list schema with the same fields, and scalar schemas `Integer`, `Boolean`, `Enum(a,b)`, `String`
- **When:** `check_output()` runs against conforming outputs, against text where a record is declared, against JSON with a missing required field, an undeclared field, a wrong field kind, a non-integral `Integer`, and against text `"abc"` for `Integer`
- **Then:** Conforming outputs return `Ok`; each mismatch returns `Err` whose message names the offending field or kind

### FT-8: The interpreter reports a non-conforming routine in debug builds

- **Given:** A registry where `.lies` declares `Kind::Object` with one field but its routine returns plain text, and `.honest` declares `Kind::String` returning text
- **When:** Both are executed through `Pipeline::process_command_simple()` in a test build (`debug_assertions` on)
- **Then:** `.honest` succeeds; `.lies` fails with `ErrorCode::InternalError` whose message names `.lies` and the declared kind
