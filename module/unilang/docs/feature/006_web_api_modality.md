# Feature: Web API Modality

### Scope

- **Purpose:** Define behavioral requirements for self-describing output schemas and the REST (OpenAPI) and MCP server modalities built on top of them
- **Responsibility:** FR-SCHEMA-1..7, FR-WEBAPI-1..7, FR-MCP-1..5: mandatory output schema declaration, schema well-formedness, typed output, output conformance, JSON Schema translation, OpenAPI generation, HTTP request mapping, MCP tool-list generation and call mapping
- **In Scope:** `OutputSchema` authoring and its mandatory presence on every authoring path, `CommandOutput` typed output, the debug-build conformance check, `Kind → JSON Schema` translation contract, OpenAPI document shape, MCP tool-list shape, HTTP/MCP-call-to-command mapping behavior
- **Out of Scope:** The `Kind` description-language grammar itself (see `docs/invariant/007_kind_description_language.md`), the query language (see `docs/feature/007_structured_query.md`), real authentication/authorization, the adapter crates' implementation details (see the readmes of `module/unilang_schema`, `module/unilang_mcp` and `module/unilang_http`)

### Design

Every `unilang` command describes its *inputs* fully (`arguments: Vec<ArgumentDefinition>`, populated on every authoring path). `OutputData { content: String, format: String, .. }` says nothing about the *output's* shape, so `OutputSchema` (FR-SCHEMA-1) plays the role for output that `arguments()` plays for input. It is mandatory: a command that doesn't declare its output can't be published honestly by REST or MCP, so every authoring path (YAML, builder DSL, `#[command]` proc macro, `StaticCommandDefinition`) rejects omission at the earliest point it can — compile time, build time, or load time. The field is `OutputSchema`, not `Option<OutputSchema>`: the type itself can't say "no schema", so no consumer handles absence.

Required isn't correct. Three mechanisms stack on top of the mandatory declaration: well-formedness (FR-SCHEMA-5) rejects kinds no result can honestly have, such as a record with no fields or an undescribed `Object` where the result's record belongs; typed output (FR-SCHEMA-6, FR-REG-14) derives the schema from, or checks it against, the Rust type that produces the output, so typed commands can't drift; and the conformance check (FR-SCHEMA-7) compares untyped routines' actual output with their declaration in debug and test builds.

A shared translation core (FR-SCHEMA-2, the `unilang_schema` crate) turns `Kind`/`ArgumentDefinition`/`OutputSchema`/`ErrorSchema` into JSON Schema (draft 2020-12) `serde_json::Value`s — the one mapping behind MCP's `inputSchema`/`outputSchema` and any OpenAPI generator's parameter/response schemas, so the modalities can never drift apart on what a given `Kind` means. Standard keywords describe each value as precisely as JSON Schema can; what it has no word for — a `Map`'s key kind (JSON object keys are always strings, as `Value::Map`'s are at runtime), a list's delimiter, aliases, argument order — rides in `x-unilang-*` extension keywords, so every schema reads back without loss (FR-SCHEMA-3). `Kind::Object`/`Kind::JsonString` render permissively by design: `Kind::Record` is how a shape gets described precisely.

REST (FR-WEBAPI-*) and MCP (FR-MCP-*) are then two thin, independent consumers of the same translation core and the same `CommandDefinition` semantics (`effect`, `idempotent`, `http_method_hint`, `surfaces`, `permissions`) — each protocol maps them through its own idiom (HTTP method and status codes for REST, with OpenAPI's vendor extension and OAuth2 scopes once a document is generated; `readOnlyHint`/`destructiveHint`/`idempotentHint` annotations for MCP, which has no permissions concept at all). Both run calls as JSON calls (`Pipeline::process_json_command`), each in its own adapter crate (`unilang_http`, `unilang_mcp`) so the core never depends on a network stack, and both share one behavioral rule: the `interactive: true` REPL-prompting protocol has no meaning over a stateless request/response transport, so a missing interactive argument is just a missing-argument error, never a prompt.

### FR-SCHEMA-1 (Mandatory Output Schema)

Every `CommandDefinition` **must** carry an `output_schema: OutputSchema`; there is no undeclared state, and `CommandDefinition::output_schema()` returns `&OutputSchema`. Each authoring path **must** reject omission at the earliest point it allows:

| Authoring path | Rejected at | Mechanism |
|---|---|---|
| Builder DSL (`CommandDefinition::former() … end()` / `build()`) | compile time | `output_schema` is the builder's 7th typestate parameter; `end()` and `build()` exist only once it is `Set` |
| `CommandRegistryBuilder::command_with_routine( name, description, output_schema, routine )` | compile time | required parameter |
| `StaticCommandDefinition` | compile time | non-`Option` field; `StaticCommandDefinition::new()` takes it as a parameter |
| `#[unilang_meta::command]` | compile time | the function's return type must implement `CommandOutput` (FR-SCHEMA-6) |
| Runtime YAML/JSON (`load_command_definitions_from_yaml_str`/`_json_str`, `CommandRegistryBuilder::load_from_*_str`) | load time | a missing or `null` `output_schema` fails deserialization with an error naming the command |
| Build-time YAML/JSON (`unilang_build`, in the crate's `build.rs`) | build time | the build fails, naming the command and its file |
| Framework-made commands (global `.help`, `.command.help` companions, `aggregate_cli_simple`/`aggregate_cli_complex`) | — | each declares `Kind::String`; their output is plain text |

`CommandDefinition::new()` does not exist: a second construction path would be a second place to guard, and it disagreed with the builder's defaults (`idempotent: true` against `false`).

`OutputSchema.kind` is the whole description, and **must** describe any result shape the `Kind` language nests: a bare scalar or collection (`Integer`, `List(String)`), a single record (`Record(id:Integer,name:String)`), a list of records (`List(Record(...))`) — what any "one row per X" command (e.g. a project/session listing) actually returns — and records nested in records at any depth. A record's fields are `FieldDefinition`s inside its `Kind::Record`, each with its own description and `optional`/`sensitive` flags.

- **Strict build-time kinds:** the build script **must** parse each `output_schema` into the runtime's own `OutputSchema`, so each `kind`, and each field's `kind`, goes through the runtime grammar (`Kind::from_str`; the build reads manifests with `unilang_types`, the crate defining `Kind` and `OutputSchema` for the runtime too), generate `StaticKind` recursively for every kind that nests, and fail the build on anything that doesn't parse. A mandatory key whose value is silently replaced by `String` isn't mandatory. Argument kinds go through the same parsers since BUG-123, so a build-time argument can't drift either.
- **Cheap to write correctly:** `OutputSchema`'s `description` and `sensitive`, and each record field's `description`, `optional` and `sensitive`, **must** default when omitted, on the runtime and the build-time path alike, so the smallest declaration is `output_schema: { kind: String }`. In YAML/JSON a record may be spelled out under `fields:`, with `Object` standing where it goes in `kind` (`kind: List(Object)` plus `fields:` is a list of records, and a field may do the same for a nested record); loading folds it into `Kind::Record`.
- **No "no output" marker:** every routine returns text, so `Kind::String` is always truthful. A dedicated marker gets added only when a concrete command needs one.

**Implementation status:** ✅ Implemented (task 121). Non-`Option` field and accessor (`src/data/command_definition/`), 7th builder typestate parameter, hand-written serde rejecting a missing or `null` key with the command's name, `StaticCommandDefinition::new( name, namespace, description, output_schema )`, the build's strict kind parsing and missing-schema build error (`unilang_build`, reading through `unilang_types::CommandManifest`), the aggregator's unconditional schema emission (`src/multi_yaml/aggregator/codegen.rs`), `Kind::String` on every framework-made command, and the `cargo_unilang` scaffolding templates. Covered by `tests/data/output_schema_field_*.rs`, `tests/data/output_schema_mandatory.rs`, the `t60`/`t61` compile-fail fixtures, and `tests/build/output_schema_build_time.rs`, which runs `unilang_build` on the fixtures under `tests/test_data/build_time/`.

**History:** M8.2a introduced the field as `Option<OutputSchema>` and required absence to stay backward compatible. Task 121 reversed that: rejecting `None` at registration couldn't reach the PHF static path, `StaticCommandRegistry::register()` doesn't validate at all, and every consumer would still have had to handle `None`.

**List-of-records clarification (M8.2a follow-up, 2026_12_12):** found while evaluating whether a real listing command (`clg`'s `.projects`) could be schema-described at all — `OutputSchema`'s doc comment only named two interpretations (bare scalar; `Object`+fields record), with no defined meaning for "a list of records." Fixed by documenting the third interpretation (`List(Box::new(Object), _)`+fields = each item's shape) in `OutputSchema`'s doc comments (`module/unilang_types/src/output_schema.rs`), and by fixing two bugs in `src/multi_yaml/aggregator/codegen.rs::generate_kind_string()` that would have silently corrupted it: `Kind::List`/`Kind::Map` discarded their inner item/key/value `Kind` entirely and hardcoded `StaticKind::String`, and `Kind::Object` mismapped to `StaticKind::Object`'s unrelated sibling `StaticKind::JsonString`. Both are now fixed to recurse/map correctly. Covered by the `*_list_of_records*`/`*_object_kind_maps_to_static_object*` tests in `tests/data/output_schema_field_{unit,conversion,codegen}.rs`. The other generator, the build script's, couldn't generate `Enum`/`List`/`Map` for any `Kind`-typed field at the time; task 121 fixed that for output schemas (strict build-time kinds, above), and BUG-123 for argument kinds. Both generators now render kinds with the same `Kind::static_expr()`.

### FR-SCHEMA-2 (Kind-to-JSON-Schema Core)

A shared function **must** translate any `Kind` into a JSON Schema fragment (`serde_json::Value`), covering all 19 variants, and companion functions **must** translate a slice of `ArgumentDefinition` (the arguments object of a JSON call), an `OutputSchema` and an `ErrorSchema` (the `{ code, message, details }` envelope) into full schemas. Both REST and MCP generation **must** consume these functions rather than re-implementing the `Kind` match.

**Implementation status:** ✅ Implemented in the `unilang_schema` crate: `kind_schema`, `input_schema`, `output_schema`, `error_schema`, each with a `*_from_schema` inverse, and `CommandContract` bundling one command's schemas. `unilang_mcp` consumes them. Covered by `module/unilang_schema/tests/`, which validate every generated schema against the draft 2020-12 meta-schema.

### FR-SCHEMA-3 (Lossy Translation Documented)

Where JSON Schema cannot represent a `Kind` precisely (`Map`'s key type, a list's delimiter; `Object`/`JsonString`'s shape), the standard keywords **must** degrade to a documented, permissive fallback rather than failing or silently guessing — `unilang_schema::kind_schema` documents each kind's schema — and the exact kind **must** travel alongside in `x-unilang-*` extension keywords, so reading a schema back gives the kind it was made from. Consumers that read standard JSON Schema only get a copy without the extensions.

**Implementation status:** ✅ Implemented in `unilang_schema`: `x-unilang-kind` holds a kind's text form, `x-unilang-key` a map key's record fields, `x-unilang-sensitive` a secret's mark; `x-unilang-aliases`, `-tags`, `-default`, `-validation`, `-multiple`, `-interactive` and `-order` what arguments add. `strip_extensions` removes them, as `unilang_mcp` does for every schema it lists.

### FR-SCHEMA-4 (Validation Rule Mapping)

Each `ValidationRule` variant **must** map onto the JSON Schema keyword that checks the same thing for the argument's kind: `Min`→`minimum`, `Max`→`maximum`, `Pattern`→`pattern`, `MinLength`/`MaxLength`→`minLength`/`maxLength` on text and `minItems`/`maxItems` on a list, `MinItems`→`minItems`. Every rule also keeps its text form, so none is lost where JSON Schema has no keyword. JSON Schema counts a string's length in characters where unilang counts UTF-8 bytes; the mapping **must** document that rather than hide it.

**Implementation status:** ✅ Implemented in `unilang_schema::input_schema` (rules' text under `x-unilang-validation`).

### FR-SCHEMA-5 (Output Schema Well-Formedness)

An `OutputSchema` whose kind no result can honestly have **must** be rejected:

- the structure every kind needs: each `Enum` **must** have a choice, each `Union` at least two members, each `Record` at least one field, with non-empty, unique field names
- the result **must not** be an undescribed record: `Object` at the top, or as the items of a top-level `List` or `Nullable`, names its fields as a `Record`; a nested `Object` (a field's value, a map's values) stays allowed as the escape hatch for genuinely free-form data

Every `CommandRegistry` registration method (`register`, `register_or_replace`, `register_with_routine`, `register_typed`) **must** apply this check with its other validation, and the build script **must** apply it to build-time YAML/JSON. JSON whose shape isn't described is declared as `Kind::JsonString`, not as an `Object`.

**Implementation status:** ✅ Implemented (task 121) as `validate_output_schema()` (`src/command_validation.rs`), called from `validate_command_for_registration()`, and in `unilang_build`, which checks every manifest command before generating the registry. Both call the same function, `unilang_types::output_schema_problem()`, which applies `Kind::output_kind_error()` (with `Kind::structure_error()`).

### FR-SCHEMA-6 (Typed Output)

The framework **must** provide a `CommandOutput` trait that ties a Rust type to both its schema and its output, so a typed command's schema can't drift from what it returns:

```rust,ignore
pub trait CommandOutput
{
  fn output_schema() -> OutputSchema;
  fn into_output( self ) -> OutputData;
}
```

- **Scalars:** `String` and `&'static str` → `Kind::String`; `i8`, `i16`, `i32`, `i64`, `isize`, `u8`, `u16`, `u32`, `u64`, `usize` → `Kind::Integer`; `f64` → `Kind::Float`; `bool` → `Kind::Boolean`; `PathBuf` → `Kind::Path`. Each produces format `"text"` holding the value's display form.
- **Records:** `#[derive( unilang_meta::CommandOutput )]` on a struct with named fields **must** produce a `Kind::Record` with one `FieldDefinition` per field, in declaration order — the field's doc comment becomes its description, the struct's doc comment the schema's, and `Option<T>` makes a field optional — and **must** serialize the value as a JSON object with format `"json"`. Each field's type implements `OutputValue`: the scalars above, `Option<T>`, `Vec<T>`, and other derived records, so a record nested in a record, or in a list of records, is described all the way down.
- **Lists:** `Vec<T>` for any `T: OutputValue` **must** produce `List(T's kind)` — a list of records when `T` is a derived record, `Nullable` items when `T` is an `Option` — serialized as a JSON array.
- **`#[command]`:** the macro **must** take the definition's schema from `< Ret as CommandOutput >::output_schema()` and convert the function's result with `CommandOutput::into_output()`. A function returning a type without an impl, or returning nothing, fails to compile.
- **Derive restrictions:** the derive **must** reject enums, unions, tuple structs, unit structs, structs with no fields, and generic structs at compile time.
- **Readable errors:** a return type without `CommandOutput`, or a field or list item without `OutputValue`, **must** fail to compile with an error saying so in those words and listing what qualifies, not only rustc's generic unsatisfied bound — through `#[diagnostic::on_unimplemented]` on both traits.

`OutputData` deliberately doesn't implement `CommandOutput`: it carries no schema, so an impl would have to invent one.

**Implementation status:** ✅ Implemented (task 121). `CommandOutput`, `OutputValue`, and their impls in `src/data/command_output.rs`; `#[derive( CommandOutput )]` and the `#[command]` switch in `module/unilang_meta/src/lib.rs`. Typed routine registration is FR-REG-14 (`docs/feature/001_command_registry.md`).

### FR-SCHEMA-7 (Output Conformance Check)

In builds with `debug_assertions` (the dev and test profiles), the `Interpreter` **must** check each successful routine output against its command's declared schema and turn a mismatch into an `ErrorCode::InternalError` naming the command and the mismatch, the same way it reports a panicking routine. Release builds skip the automatic check; `OutputSchema::check_output( &OutputData )` is public so a host can run it explicitly.

| Output format | Declared kind | Requirement |
|---|---|---|
| `"json"` | `String`, `Path`, `File`, `Directory`, `Url`, `DateTime`, `Pattern` | a JSON string |
| `"json"` | `Enum(choices)` | a JSON string among `choices` |
| `"json"` | `Integer` / `Float` / `Boolean` | an integral number / any number / a boolean |
| `"json"` | `List(item)` | an array whose every element matches `item` |
| `"json"` | `Map(_, value)` | an object whose every value matches `value` |
| `"json"` | `Record(fields)` | an object with every non-optional field present, no undeclared field, and every present field matching its kind — all the way down; `null` only where the field is optional or its kind admits `null` (`Nullable`, `JsonString`) |
| `"json"` | `Object` | any object |
| `"json"` | `Nullable(inner)` / `Union(members)` | `null` or what `inner` accepts / what any member accepts |
| `"json"` | `Bytes` | a base64 string |
| `"json"` | `JsonString` | any JSON |
| any other | `Object`, `Record`, `List`, `Map` | always a mismatch: a structured kind needs `"json"` |
| any other | `Integer` / `Float` / `Boolean` / `Enum(choices)` | the trimmed content parses as that kind |
| any other | `Bytes` | base64 content |
| any other | `Nullable(inner)` / `Union(members)` | empty content or `null`, or what `inner` accepts / what any member accepts |
| any other | `JsonString` | the content is valid JSON |
| any other | `String`, `Path`, `File`, `Directory`, `Url`, `DateTime`, `Pattern` | anything |

An `Object` accepts any JSON object and `JsonString` any JSON value; anything more precise is a `Record`, checked all the way down. Parsing JSON needs the `json_parser` feature. Without it, a `"json"` output is checked only at the top level — the first character for strings, arrays and objects, a direct parse for numbers and booleans — and `JsonString` content isn't checked.

A mismatch on a `sensitive` schema **must** name only the kind missed, never the content: the message reaches logs and terminals, and over MCP or HTTP the client. `OutputSchema::output_json()` reads a conforming output as the JSON value its kind describes — what an MCP tool's `structuredContent` and an HTTP response body carry — with the same mismatch rules.

A help response is never checked: `help::1` and its `?`/`??` shorthands are answered during semantic analysis, before the interpreter runs (FR-HELP-3), so the page is framework text, not the routine's output, and the command's schema doesn't describe it (invariant 009).

**Implementation status:** ✅ Implemented (task 121) as `check_output()` and `output_json()`, methods of the `OutputConformance` trait `OutputSchema` implements (`src/data/output_conformance.rs`), the former called from `Interpreter::run()` under `cfg( debug_assertions )`.

### FR-WEBAPI-1 (OpenAPI Generation)

A function **must** generate a valid OpenAPI v3+ document from a `CommandRegistry`, using FR-SCHEMA-2's shared core for every operation's parameter and response schemas.

**Implementation status:** ⚫ Not yet implemented. Its parts exist: each operation's schemas come from `unilang_schema` (FR-SCHEMA-2), its path and method from `unilang_http`'s mapping (FR-WEBAPI-2, FR-WEBAPI-5).

### FR-WEBAPI-2 (HTTP Method Mapping)

A command **must** be served on one HTTP method — the one its OpenAPI operation names once generated: `GET` for a command whose `effect` is `read_only`, `POST` for any other. A non-empty `http_method_hint` naming `GET`, `POST`, `PUT`, `PATCH` or `DELETE` (in any case) **must** be used instead, except that `GET` **must** be honored only for a `read_only` command: GET is safe by definition, browsers send it across sites without asking, and caches and crawlers repeat it, so nothing that changes state may be reachable through it. `idempotent()` doesn't pick the method: an idempotent command (an overwrite, a purge) can still change state.

The rule also makes a manifest-loading quirk harmless: a manifest, read the same way at build time and at run time, defaults an omitted hint to `GET`, while the builder leaves it empty.

**Implementation status:** ✅ Implemented in `unilang_http` (`module/unilang_http/src/route.rs`). Covered by `module/unilang_http/tests/routes_test.rs` (R1.2).

**History:** first specified as the hint used verbatim, else `GET` when idempotent; replaced once `effect` existed, since idempotent isn't safe and the loader's `GET` default would have put every loaded command on GET.

### FR-WEBAPI-3 (Idempotency Annotation)

A command's `idempotent` flag **must** be surfaced on its OpenAPI operation as an `x-idempotent` vendor extension (OpenAPI has no native field for this).

**Implementation status:** ⚫ Not yet implemented.

### FR-WEBAPI-4 (Permissions-as-Scopes)

A command's `permissions` **must** render as OpenAPI OAuth2 scopes: one shared `securityScheme` whose `scopes` map is the union of every `permissions` value seen across the registry, with each operation's `security` listing its own command's permissions. Descriptive only — this requirement does not imply any actual authentication/authorization implementation.

**Implementation status:** ⚫ Not yet implemented.

### FR-WEBAPI-5 (HTTP-to-Command Mapping)

A mapper **must** convert an incoming HTTP request (method, path, query/body parameters) into a `unilang` command invocation against a `CommandRegistry`, and convert the resulting `CommandResult`/`ErrorData` back into an HTTP response:

- **Routes:** each command exposed on the `http` surface and not hidden from listings is served at the path made of its name's parts (`.video.cut` → `/video/cut`), each part percent-decoded on its own, so a command has exactly one path; on its FR-WEBAPI-2 method. A path naming no command served is 404 with the `CommandNotFound` envelope, another method 405 with `Allow`.
- **Arguments:** GET and DELETE take them from the query string — a value read as JSON of its argument's kind where it is one, else as text, repetitions gathered into an array — the other methods from a JSON object body; either way under canonical names, run as a JSON call (`Pipeline::process_json_command`) in an `ExecutionContext` a host hook builds from the request, on the `http` surface.
- **Responses:** success is 200 with the output's JSON value (`OutputSchema::output_json`); failure is the error envelope `{ code, message, details }` with a status per code — 404 `CommandNotFound`, 400 `ParseError`, 422 the argument codes and a command's own codes, 501 `CommandNotImplemented`, 503 `Cancelled`, 504 `DeadlineExceeded`, 500 any other — which a host may override per code.

**Implementation status:** ✅ Implemented as `HttpApi` in the `unilang_http` crate, which also turns away browser pages from other sites by `Origin` and lets a call finish when its client hangs up. Covered by `module/unilang_http/tests/`.

### FR-WEBAPI-6 (Stateless Interactive Behavior)

An `interactive: true` argument missing from an incoming HTTP request **must** be treated as a plain missing-argument error, never the REPL interactive-prompting signal (FR-INTERACTIVE-1) — there is no interactive channel over HTTP.

**Implementation status:** ✅ Implemented in `SemanticAnalyzer::verify_json_call` (`src/semantic/json_call.rs`), which reports `ArgumentMissing` where command text reports `ArgumentInteractiveRequired`, so every surface running JSON calls inherits it. Covered by `tests/pipeline/json_command.rs` and `module/unilang_http/tests/arguments_test.rs` (A2.2).

### FR-WEBAPI-7 (Web API Example)

A runnable example **must** demonstrate serving a real `unilang` registry as a REST API, without the HTTP stack entering the core `unilang` crate's dependency tree.

**Implementation status:** ✅ Implemented as `module/unilang_http/examples/notes_api.rs`: axum and tokio are the adapter crate's dependencies, never `unilang`'s.

**History:** first asked for a standalone application with its own `Cargo.toml` and empty `[workspace]`, mirroring `examples/wasm-repl/`; the adapter crates give the same isolation as workspace members.

### FR-MCP-1 (Tool List Generation)

A function **must** generate an MCP-compliant tool list from a `CommandRegistry`, using FR-SCHEMA-2's shared core for every tool's `inputSchema`/`outputSchema`: a tool per command exposed on the `mcp` surface and not hidden from listings, named after the command without its leading dot; both schemas in standard keywords only; `outputSchema` wrapped as `{ "result": … }` unless the kind is always a JSON object (`Record`, `Object`, `Map`), since MCP's structured content is one.

**Implementation status:** ✅ Implemented as `McpServer::tools()` in the `unilang_mcp` crate. Covered by `module/unilang_mcp/tests/tools_test.rs`.

### FR-MCP-2 (Behavior Annotations)

A tool's MCP annotations **must** be derived only where an honest unilang-side field backs them, from `effect` and `idempotent()`: `read_only` gives `readOnlyHint: true`; `mutating` and `destructive` give `readOnlyHint: false`, `destructiveHint` (true only for `destructive`) and `idempotentHint`; with no effect declared, only `idempotentHint: true` for an idempotent command, leaving MCP's conservative client-side defaults for the rest. `openWorldHint` **must not** be derived — no unilang-side field backs it.

**Implementation status:** ✅ Implemented in `unilang_mcp` (`module/unilang_mcp/src/tool.rs`). Covered by `module/unilang_mcp/tests/tools_test.rs`.

**History:** before `effect` existed, `destructiveHint` had no backing field and was to stay unset, and `readOnlyHint` was to follow FR-WEBAPI-2's then idempotent-based method.

### FR-MCP-3 (Tool-Call Mapping)

A mapper **must** convert an incoming MCP `tools/call` request into a `unilang` command invocation (a JSON call), and convert the result back into an MCP tool result: on success, the command's own output text as a `content: [{type:"text",...}]` block, per the MCP spec's backward-compatibility recommendation, and the output's value (`OutputSchema::output_json`) as `structuredContent`, matching `outputSchema`; on failure, `isError: true` with the error envelope `{ code, message, details }` as text, so a model can read and correct it. An output contradicting its schema is an `InternalError` result; a name that isn't a tool is a JSON-RPC error (-32602).

**Implementation status:** ✅ Implemented in `unilang_mcp` (`module/unilang_mcp/src/server.rs`), over stdio and Streamable HTTP. Covered by `module/unilang_mcp/tests/calls_test.rs`.

### FR-MCP-4 (Stateless Interactive Behavior)

Identical rule to FR-WEBAPI-6, applied to MCP `tools/call`: a missing `interactive: true` argument is a plain missing-argument error, never the REPL prompting signal.

**Implementation status:** ✅ Implemented by the same `verify_json_call` behavior as FR-WEBAPI-6. Covered by `module/unilang_mcp/tests/calls_test.rs` (C2.1).

### FR-MCP-5 (MCP Server Example)

A runnable example **must** demonstrate serving a real `unilang` registry as an MCP server, with the same dependency isolation as FR-WEBAPI-7.

**Implementation status:** ✅ Implemented as `module/unilang_mcp/examples/text_tools.rs`, over stdio or (feature `http`) Streamable HTTP.

### Invariants

| File | Relationship |
|------|--------------|
| [007_kind_description_language.md](../invariant/007_kind_description_language.md) | `Kind` grammar FR-SCHEMA-2/3 translate to JSON Schema |
| [008_mandatory_output_schema.md](../invariant/008_mandatory_output_schema.md) | The no-undeclared-output property FR-SCHEMA-1/5/6/7 enforce |
| [009_universal_help_parameter.md](../invariant/009_universal_help_parameter.md) | Help responses come from the framework, so FR-SCHEMA-7 never checks them |

### Features

| File | Relationship |
|------|--------------|
| [001_command_registry.md](001_command_registry.md) | FR-REG-14: typed routine registration, the registry side of FR-SCHEMA-6 |
| [002_argument_system.md](002_argument_system.md) | `ArgumentDefinition`/`Kind` consumed by FR-SCHEMA-2's input-side translation |
| [005_repl_interactive.md](005_repl_interactive.md) | FR-INTERACTIVE-1, the REPL protocol FR-WEBAPI-6/FR-MCP-4 explicitly do not extend to |
| [007_structured_query.md](007_structured_query.md) | `query::` post-processing, a sibling feature operating on the same `OutputSchema`-typed results |

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | `OutputSchema`/`FieldDefinition` public type definitions |

### Sources

| File | Relationship |
|------|--------------|
| `module/unilang_types/src/output_schema.rs` | `OutputSchema` and its YAML `fields:` spelling |
| `module/unilang_types/src/kind.rs` | `Kind::Record`/`FieldDefinition`, and `Kind::output_kind_error()`, the FR-SCHEMA-5 rule shared with the build |
| `src/data/command_output.rs` | FR-SCHEMA-6: `CommandOutput`, `OutputValue`, and their impls |
| `src/data/output_conformance.rs` | FR-SCHEMA-7: `OutputConformance::check_output()` and `output_json()` |
| `src/semantic/json_call.rs` | FR-WEBAPI-6/FR-MCP-4: JSON calls, a missing interactive argument a plain missing one |
| `src/data/command_definition/` | `output_schema` field plumbing (core, builder typestate, accessors, serde) |
| `src/command_validation.rs` | FR-SCHEMA-5: `validate_output_schema()` at registration |
| `src/interpreter.rs` | FR-SCHEMA-7: debug-build conformance hook |
| `module/unilang_build/src/` | FR-SCHEMA-1 build-time rejection and strict kinds; FR-SCHEMA-5 at build time |
| `module/unilang_meta/src/lib.rs` | FR-SCHEMA-6: `#[derive( CommandOutput )]` and the `#[command]` schema source |
| `module/unilang_schema/src/` | FR-SCHEMA-2/3/4: `Kind`, arguments, outputs and errors as JSON Schema, and back |
| `module/unilang_mcp/src/` | FR-MCP-1..4: tool list, annotations, tool calls, stdio and Streamable HTTP |
| `module/unilang_http/src/` | FR-WEBAPI-2/5: routes, methods, arguments, statuses |

### Tests

| File | Relationship |
|------|--------------|
| `module/unilang_types/tests/output_schema_field_unit.rs` | Builder-pattern unit coverage for `output_schema` |
| `tests/data/output_schema_field_conversion.rs` | Static↔dynamic conversion fidelity |
| `tests/data/output_schema_field_codegen.rs` | Aggregator code generation of output schemas |
| `tests/data/output_schema_mandatory.rs` | FR-SCHEMA-1/5: load-time rejection, serde defaults, well-formedness at registration |
| `tests/data/command_output.rs` | FR-SCHEMA-6: scalar and `Vec` impls, JSON serialization |
| `tests/data/output_conformance.rs` | FR-SCHEMA-7: `check_output()` rules, `output_json()`, sensitive mismatches, the interpreter hook |
| `tests/pipeline/json_command.rs` | FR-WEBAPI-6/FR-MCP-4: JSON calls, interactive arguments among them |
| `tests/build/output_schema_build_time.rs` | FR-SCHEMA-1/5 at build time: missing schema, unparseable kind, malformed fields, `List(Object)` codegen |
| `tests/compile_fail/t60_*.rs`, `t61_*.rs` | FR-SCHEMA-1 compile-time rejection: builder and static literal without a schema |
| `tests/compile_fail/t64_*.rs` | FR-SCHEMA-6 readable errors: a typed routine returning `OutputData`, or a `Vec` of a type without `OutputValue` |
| `module/unilang_meta/tests/ui/` | FR-SCHEMA-6: derive and `#[command]` pass and compile-fail cases |
| `module/unilang_schema/tests/` | FR-SCHEMA-2/3/4: every kind's schema, round trips, meta-schema validity |
| `module/unilang_mcp/tests/` | FR-MCP-1..5: tools, calls, protocol, stdio and HTTP transports |
| `module/unilang_http/tests/` | FR-WEBAPI-2/5/6: routes, arguments, responses, statuses, origins |
