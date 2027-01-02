# Changelog

### Unreleased

Everything in this section is on `master` but not in the published `0.60.0` crate, which predates it even though `Cargo.toml` still reads `0.60.0`.

**Breaking:**
- `ErrorCode` is `#[non_exhaustive]` and gains `ParseError`, `Cancelled`, `DeadlineExceeded`, and `Custom(CustomCode)` for integrators' codes. A custom code is namespaced (`billing.CARD_DECLINED`, with `unilang` reserved), and no built-in code contains a `.`, so a custom code can never shadow a built-in one (BUG-140). `as_str()` now returns `&str` borrowed from `self` (was `&'static str`). `FromStr` reads a built-in spelling as that code and namespaced text as `Custom`, and refuses anything else with `CustomCodeError` (was `Err(())` for any unrecognized string). `Custom` carries a value, so an `as` cast of a code to an integer no longer compiles.
- `ExecutionContext` carries a trace id, a deadline, a `CancellationToken`, the surface, typed extensions and an `OutputSink`, all private: build one with `ExecutionContext::new()` and its `with_*` methods. The zero-field `ExecutionContext {}` no longer compiles, as a literal or as a pattern.
- `ExecutionContext` is no longer `UnwindSafe` or `RefUnwindSafe`: its typed extensions and its `OutputSink` are trait objects, so a closure that captures one is no longer `UnwindSafe` for `std::panic::catch_unwind`.
- `ErrorData` gains `details` and `CommandResult` gains `error_data`, so a struct literal of either needs the new field, and a pattern naming every field needs it or `..`; `ErrorData::new()`, `CommandResult::succeeded()` and `CommandResult::failed()` build them.
- `Kind` and `StaticKind` gain `Bytes`, `Nullable`, `Union` and `Record`, and `Value` gains `Bytes`, `Null` and `Record`. All three enums are exhaustive, so a `match` on any of them needs the new arms.
- `Kind`'s text form round-trips through `Display`/`FromStr` for every kind, nested composites and delimiter slots included, and serde writes and reads that text (`"List(Integer)"`) — 0.60.0 serialized an untagged form it couldn't read back (BUG-139).
- `Kind`'s reader is stricter, in `FromStr`, and so in serde and in every manifest: it refuses an empty `Enum` choice (`Enum(a,b,)`, `Enum(a,,b)`), an unescaped `(` or `)` in a choice (`Enum(a(b),c)`), a delimiter longer than one character (`List(Integer,;;)`) and an extra delimiter slot (`List(Integer,,)`, `Map(String,Integer,,,=)`), all of which 0.60.0 read. `\` escapes the next character, so `Enum(a\,b)` is the one choice `a,b`, where 0.60.0 read `a\` and `b`, and `List(String,\,)` splits at `,`, where 0.60.0 split at `\`. An empty delimiter slot stays empty, so `Map(String,Integer,,=)` sets the key-value delimiter, where 0.60.0 made `=` the entry delimiter. `Display` writes a map's delimiters inside its parentheses (`Map(String,Integer,;,:)`, was `Map(String,Integer),;,:`) and escapes a character the reader would misread (`List(String,\,)`, was `List(String,,)`; `Enum(a\,b,c)`).
- `ValidationRule` serializes as the text its `Deserialize` reads (`"min:1"`); 0.60.0 derived `Serialize`, which wrote a tagged form (`{"Min":1.0}`) that its own `Deserialize` refused.
- `Kind`'s `FromStr` and `TryFrom< String >`, and `ValidationRule`'s `FromStr`, fail with `TextFormError` (was `unilang::Error`), which `unilang::Error` converts from.
- `impl From< Kind > for String` is removed, so `String::from( kind )` and a `kind.into()` that expects a `String` no longer compile; `kind.to_string()` gives the text `Display` writes.
- Every command must declare an output schema (FR-SCHEMA-1), which `CommandDefinition::output_schema()` returns as `&OutputSchema`, and each authoring path rejects omission as early as it can: the builder has no `end()`/`build()` until `.output_schema( … )` is set; `StaticCommandDefinition::new( name, namespace, description, output_schema )` takes it, and a struct literal sets the new `output_schema` field; `CommandRegistryBuilder::command_with_routine( name, description, output_schema, routine )` takes it; YAML/JSON without `output_schema` (or with `null`) fails to load at runtime and fails the build at build time; `#[unilang_meta::command]` takes it from the function's return type, which must implement `CommandOutput`.
- `CommandDefinitionBuilder` takes a seventh type parameter, after `Version`, recording whether `.output_schema( … )` was called, so a type naming the builder needs seven (was six).
- Build-time kinds are parsed with the runtime grammar: a misspelled kind, or a composite one like `List(Integer)` or `Enum(a,b)`, no longer becomes `StaticKind::String` silently. A misspelling fails the build; a composite kind is generated exactly. Argument validation rules and defaults go through the runtime's parsers too, so a rule or default the runtime can't read fails the build instead of vanishing (BUG-123). `MultiYamlAggregator::generate_static_registry_source()` generates each argument's declared kind too, where 0.60.0 gave every list `String` items, every map `String` keys and values, and an `Object` the kind `JsonString`; the source it generates names its types by path, and no longer imports `StaticArgumentDefinition`, `StaticArgumentAttributes` or `StaticKind`.
- Registration rejects a malformed output kind (FR-SCHEMA-5): an `Enum` without choices, a `Union` of fewer than two members, a `Record` without fields or with empty or repeated field names, and an undescribed `Object` where the result's own record belongs — at the top, or as a top-level `List`'s or `Nullable`'s items.
- Registration rejects a malformed argument kind, by `Kind::structure_error()`'s rules: an `Enum` without choices or with an empty choice, a `Union` of fewer than two members, a `Record` without fields or with empty or repeated field names, at the top or inside a `List`, `Map` or `Nullable`. 0.60.0 registered an argument of kind `Kind::Enum( vec![] )`, or with an empty choice.
- A manifest command whose `name` is empty fails to load; 0.60.0 read `name: ""` as `.`, so under `namespace: .test` it registered `.test.`.
- Debug builds check every routine's output against its declared schema (FR-SCHEMA-7) and turn a mismatch into an `InternalError`. Structured kinds (`Record`, `Object`, `List`, `Map`) need format `"json"`; plain text declares `String`, or a scalar kind its text parses as. Release builds skip the check; `OutputSchema::check_output()` runs it on demand.
- Debug builds also check every error a routine returns against the command's `error_schema`: an undeclared custom code, missing details, or details of the wrong kind become an `InternalError`. Built-in codes need no declaration.
- `CommandDefinition::new()` is removed.
- `StaticCommandDefinition` gains `short_desc`, `hidden_from_list`, `priority` and `group` (BUG-143), and `error_schema`, `effect`, `surfaces` and `annotations`, so a hand-written struct literal needs them, as it needs `output_schema`, and a pattern naming every field needs all nine or `..`; code the build script generates already has them.
- Every command accepts a `help` parameter without declaring it (invariant 009, FR-HELP-13). `help::1` renders the command's help page instead of running it, `help::0` changes nothing, and any other value fails `Boolean` coercion, as `ArgumentTypeMismatch`, beside `??` too, where 0.60.0 refused `help` as an `UnknownParameter` and let `??` ignore it. A standalone unquoted `?` is shorthand for it again, like `??`: `.cmd ?` and `.cmd a::1 ?` render help where 0.60.0 passed `?` to the command as a value, or from argv appended it to the value before it (`msg::what ?` read as `what ?`). A quoted `"?"`, and a named `name::?`, stay values. `help::??` renders a detail page for `help` itself, and `hlep::1` suggests `help`.
- `help` is reserved (FR-HELP-14). A parameter or alias named `help` fails registration with `Error::Registration`, fails the build in a YAML/JSON manifest, fails constant evaluation in `StaticArgumentDefinition::new()`/`with_aliases()`, and fails to compile as a `#[unilang_meta::command]` function parameter. Converting a `StaticCommandRegistry` that holds such a command fails, as for any definition `CommandRegistry` refuses.
- `SemanticAnalyzer::with_help_detection()` and `Pipeline::with_help_detection()` are removed (FR-HELP-10): no application can turn help off.
- A crate that includes a static registry generates it in a `build.rs` of its own, with the new `unilang_build` crate: `unilang_build::generate_static_registry()`, then `include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) )`. unilang's build script runs for unilang alone, so in 0.60.0 the registry it generated from `UNILANG_STATIC_COMMANDS_PATH` or `UNILANG_YAML_DISCOVERY_PATHS` landed in unilang's `OUT_DIR`, where no other crate could include it. It now compiles only unilang's own `unilang.commands.yaml`, for unilang's examples and tests, and reads neither variable (BUG-130).
- `CliBuilder::build()` fails, naming the module and its path, when a dynamic module's file is missing, unreadable, or holds YAML the loader refuses; 0.60.0 printed a warning and built without the module. `CliBuilder::detect_conflicts_report()` and `MultiYamlAggregator::detect_conflicts()` return a `Result` for the same reason (BUG-127).
- Every crate in the workspace declares `rust-version = "1.88"`, the oldest toolchain its dependencies build with; the 1.70 unilang declared stopped being buildable as those dependencies moved on (BUG-138).
- `StaticCommandRegistry::register()` returns `Result< (), Error >`: it validates a command as `CommandRegistry::register()` does and refuses a name either tier already holds, where 0.60.0 registered a malformed command and let a duplicate replace the first. `register_with_routine()` runs the same validation and refuses a name that already has a dynamic definition or a routine, while still binding a routine to a static command (BUG-128). `CliBuilder::build_static()` registers each static module's commands through `register_with_routine()`, so it fails on a name two static modules share, or on a command registration refuses, where 0.60.0 built the registry.
- `CommandRegistry` converts from a `StaticCommandRegistry` with `TryFrom` in place of `From`, and `Pipeline::from_static()` returns `Result< Pipeline, Error >`: a static command `CommandRegistry` refuses fails the conversion, named, where 0.60.0 logged a warning and served a pipeline without it (BUG-136). A declared `.help`, or a declared `.x.help` for a command `.x` whose auto-help is on (the default), gives way to the one the registry generates, and fails the conversion when a routine is bound to it; 0.60.0 kept the generated `.help` even over a bound routine, and which `.x.help` survived depended on hash order.
- With feature `json_parser`, a `List(Object)` value whose text starts with `[` is read as one JSON array of objects: `[{"a":1},{"b":2}]` is two objects, where 0.60.0 split the text at each `,` and failed; `[]` is an empty list and `[{"a":1}]` one object, where 0.60.0 read either as one item holding the array; and `[1]`, `["x"]` and `[[1]]` fail.

**New API:**
- `OutputSchema` (2026-12-12, mandatory since 2026-12-31): `CommandDefinition::output_schema()` declares the shape of a command's successful result as a `Kind` — a scalar, a `Record`, a list of records, records nested at any depth — with a description and a `sensitive` flag. A record's fields are `FieldDefinition`s inside its `Kind::Record` (`StaticFieldDefinition` in static data); YAML/JSON may spell a record out under `fields:`. `From< Kind >` makes `.output_schema( Kind::String )` enough for text output.
- `CommandOutput` / `OutputValue` and `#[derive( unilang_meta::CommandOutput )]` (FR-SCHEMA-6): a Rust type that knows its own schema and produces matching output — implemented for `String`, `&'static str`, the integer types other than `i128` and `u128`, `f64`, `bool`, `PathBuf`, `Vec< T >`, and derived record structs. A type implementing neither fails to compile with an error saying so and listing the types that do.
- `CommandRegistry::register_typed()` / `StaticCommandRegistry::register_typed()` (FR-REG-14): bind a routine returning a `CommandOutput` type. Registration fails when the type's schema differs from the command's declared one, which keeps a YAML or PHF definition and its Rust routine from drifting apart.
- `OutputSchema::check_output()` (FR-SCHEMA-7) and `output_json()`, which reads a conforming output as the JSON value its kind describes; a sensitive schema's mismatch names the kind, never the content. `Kind::output_kind_error()` and `Kind::structure_error()` (FR-SCHEMA-5). `check_output()` and `output_json()` come with the `OutputConformance` trait, `Kind::check_value()` with `ValueConformance` and `ErrorSchema::check_error()` with `ErrorConformance`, all three in the prelude.
- Declared semantics: `CommandDefinition::effect()` (`Effect::ReadOnly`/`Mutating`/`Destructive`), `surfaces()` with `is_exposed_on()` and the `SURFACE_*` names, and `annotations()`, on every authoring path. Registration refuses an invalid or repeated surface name and an invalid annotation key.
- Declared errors: `ErrorSchema` / `ErrorDefinition` (`CommandDefinition::error_schema()`, `StaticErrorDefinition`), `ErrorData::with_details()`, and `ErrorData::to_json()`, the `{ code, message, details }` envelope adapters report.
- Async routines (feature `async`, no runtime pulled in): `CommandRegistry::register_async()`, `Pipeline::process_command_async()`, `AsyncCommandRoutine` / `CommandFuture`. The sync entry points block on an async routine, so one registration serves both.
- `CancellationToken`, `OutputSink` and `ExecutionContext::check_interrupted()`: cooperative cancellation and deadlines, checked by the interpreter before each command and by a routine between steps, and output streamed while a routine runs (`ExecutionContext::emit()`).
- JSON calls (feature `json_parser`): `Pipeline::process_json_command()` / `process_json_command_async()` and `SemanticAnalyzer::verify_json_call()` run a command from a JSON object of arguments, read by kind through `unilang::types::json_to_value()` (`value_to_json()` converts back). A missing interactive argument is `ArgumentMissing` there, since a JSON call has no one to prompt (FR-WEBAPI-6, FR-MCP-4).
- `SharedCommandRegistry` (copy-on-write snapshots for updating a registry while serving from it), `VersionRequirement` and `CommandRegistry::command_matching()`. `Pipeline::new()` and `Pipeline::with_parser_options()` take `impl Into< Arc< CommandRegistry > >`, so a snapshot runs directly; a call that left the registry's type to inference now names it, in `Pipeline::new( … )` and as `Pipeline::with_parser_options( … )`'s first argument: `Default::default()` becomes `CommandRegistry::default()`, and `config.into()` becomes `config` for a `CommandRegistry` and `CommandRegistry::try_from( config )?` for a `StaticCommandRegistry`.
- `SchemaFingerprint` (FR-REG-17): `Kind::fingerprint()`, `OutputSchema::fingerprint()`, `ErrorSchema::fingerprint()` and `CommandDefinition::schema_fingerprint()` give a schema a stable 64-bit identity — equal for one shape whatever its descriptions and field order, the same in every process and build — for deduplicating schemas and spotting an interface that changed without a version bump.
- Companion crates on the same definitions: `unilang_schema` (JSON Schema for arguments, outputs and errors, read back without loss), `unilang_mcp` (an MCP server: tools, annotations, structured content, over stdio and Streamable HTTP) and `unilang_http` (a REST API on axum: routes, methods, statuses).
- `unilang_build`, the build-script generator: `generate_static_registry()` compiles a crate's manifests into the perfect-hash registry its code includes, and `generate_static_registry_from()` takes the manifests by name instead of discovering them. Each entry is read by the runtime loader's own reader and checked by registration's rules, so a manifest gets the same verdict compiled in or loaded at run time (BUG-122). A manifest it can't read, or a command registration would refuse, fails the build naming the file (BUG-125, BUG-129). Discovery reads only files named `unilang.commands.yaml` or `*.commands.yaml`, `.yml` or `.json`, outside `tests`, `test_data`, `examples`, `target` and hidden directories (BUG-126); a discovery root that doesn't exist is an error. `UNILANG_STATIC_COMMANDS_PATH` names a single manifest to read instead, and `UNILANG_YAML_DISCOVERY_PATHS` the discovery roots, separated like `PATH`, in place of the crate's directory. Cargo reruns it when a manifest or either variable changes (BUG-124).
- `unilang_types`: the description types (`Kind`, `OutputSchema`, `ErrorSchema`, `ErrorCode` and the rest) and the manifest reader, shared by unilang and `unilang_build`. `unilang::data` re-exports the types, so their paths don't change.
- `unilang::VERSION` and `unilang_build::VERSION`: each crate's version, as a dependency requirement pins it.
- `CommandRegistry::unregister()` / `StaticCommandRegistry::unregister()` (FR-REG-11): remove a dynamic command and its routine; `CommandRegistry`'s also removes the `.help` companion it generated for the command. The compile-time static tier stays immutable.
- `CommandRegistry::commands_in()` / `unregister_namespace()` (FR-REG-16): list or remove everything under a namespace, the unit a plugin owns, segment-wise: `.video` holds `.video.play`, not `.videos.list` or `.video` itself. `commands_in()` lists the help companions too, sorted by name; `unregister_namespace()` removes each command with its routine, as `unregister()` does, and returns the removed commands' definitions, without their companions.
- `CommandRegistry::register_or_replace()` (FR-REG-12): explicit overwrite that returns the replaced definition. Validation runs before anything is removed, so an invalid replacement leaves the existing command intact.
- `ExecutionContext::is_deadline_exceeded()` / `is_cancelled()`: signals a routine may check. Clones of a `CancellationToken` share one signal, so the per-command context a routine receives still observes a cancellation by the caller.
- Concurrency contract (FR-REG-13): `CommandRegistry`, `StaticCommandRegistry`, `Pipeline`, and `ExecutionContext` are guaranteed `Send + Sync`. Runtime add/remove while serving goes through `SharedCommandRegistry`, or `Arc<RwLock<Pipeline>>` and `Pipeline::registry_mut()`. No internal locking is added to the lookup path.
- `unilang::data::HELP_PARAMETER` and the `const fn` `is_reserved_parameter()`, and `command_validation::validate_reserved_parameters()` (FR-HELP-14).

**Fixes:**
- The FR-REG-10 test file `tests/registry/default_command.rs` was never wired into a test harness, so its 8 tests never compiled or ran. It's wired in now, and the compile error it was hiding is fixed.
- Static commands keep `short_desc`, `hidden_from_list`, `priority` and `group` through the build script, the aggregator and the static-to-dynamic conversion (BUG-143).
- The aggregator's generated registry source compiles in a crate depending only on unilang (BUG-145), and keeps argument validation rules (BUG-146).
- `CommandRegistryTrait`'s documentation no longer claims `Pipeline`, `SemanticAnalyzer` and `Interpreter` accept any registry (BUG-144).
- A manifest loaded at run time may leave out an argument's `attributes`, or any one attribute, and its `hint`, `description`, `validation_rules`, `aliases` or `tags`; each takes its default, as the build script always allowed, where 0.60.0 refused the manifest (BUG-122).
- `CliBuilder::detect_conflicts_report()` reports only the commands modules declare: 0.60.0 also counted the `.help` commands the registry generates, so any two dynamic modules conflicted on `.help`.

**Migration:**
- `match` on `ErrorCode` outside `unilang_types` needs a `_` arm; `code as u8` → a `match` on the code
- `let s : &'static str = code.as_str();` → keep the borrow, or `code.as_str().to_string()`
- `"…".parse::< ErrorCode >()` fails with a `CustomCodeError` (was `()`): `Err( () )` → `Err( _ )`, or read the error's `code` and `reason`. Namespaced text such as `"billing.CARD_DECLINED"` now parses, as `ErrorCode::Custom`, where 0.60.0 refused it
- `ExecutionContext {}` → `ExecutionContext::default()`, or `ExecutionContext::new().with_deadline( d )`; as a pattern, `ExecutionContext { .. }`
- `std::panic::catch_unwind( || … )` over a closure capturing an `ExecutionContext` → wrap the closure in `std::panic::AssertUnwindSafe`
- An `ErrorData { code, message, source }` literal → add `details : None`, or `ErrorData::new( code, message )` where `source` is `None` and `ErrorData::with_source( code, message, inner )` where it's `Some( Box::new( inner ) )`; a `CommandResult` literal → add `error_data : None`, or `CommandResult::succeeded( command, outputs )` for a success; a pattern naming every field of either adds `..`
- A routine's own error code is namespaced, `ErrorCode::custom( "billing.CARD_DECLINED" )`, which returns a `Result` (`.expect( … )` on a literal code), and declared in the command's `error_schema`, with the details its `ErrorDefinition` declares, before the routine returns it
- `match` on `Kind`, `StaticKind` or `Value` adds arms for the new variants
- `StaticCommandDefinition` struct literals add the new fields (`short_desc`, `hidden_from_list`, `priority`, `group`, `error_schema`, `effect`, `surfaces`, `annotations`), or start from `new( … )` and its `const` `with_*` methods; a pattern naming every field adds `..`
- Anything reading a serialized `Kind` or `ValidationRule` expects its text form, and anything matching `Kind`'s `Display` output expects what it writes now (`Map(String,Integer,;,:)`, `List(String,\,)`)
- `Kind` text the reader now refuses, or reads differently: drop an empty `Enum` choice (`Enum(a,b,)` → `Enum(a,b)`), escape a parenthesis in a choice (`Enum(a(b),c)` → `Enum(a\(b\),c)`), write a delimiter as one character (`List(Integer,;;)` → `List(Integer,;)`), and drop an empty delimiter slot, which 0.60.0 skipped (`List(Integer,,)` → `List(Integer)`, and `Map(String,Integer,,=)`, where 0.60.0 made `=` the entry delimiter, → `Map(String,Integer,=)`). Write a `\` meant literally, in a choice or as a delimiter, as `\\` (`Enum(a\\b)`, `List(String,\\)`)
- A `Result< Kind, unilang::Error >` or `Result< ValidationRule, unilang::Error >` from `parse()`, or from `Kind::try_from()`, → add `.map_err( unilang::Error::from )`, or use `?` in a function returning `unilang::Error`
- `String::from( kind )`, or a `kind.into()` that expects a `String` → `kind.to_string()`
- Builder chains: add `.output_schema( Kind::String )` for text output, or a schema describing the JSON a routine returns, before `.end()`/`.build()`
- A type naming the builder, `CommandDefinitionBuilder< … >`, adds a seventh parameter: `NotSet` before `.output_schema( … )`, `Set` after
- `CommandDefinition::new( … )` → `CommandDefinition::former()` with `.name()`, `.description()`, `.output_schema()`
- `StaticCommandDefinition::new( name, namespace, description )` → `::new( name, namespace, description, StaticOutputSchema::new( StaticKind::String ) )`; struct literals add `output_schema : StaticOutputSchema::new( … )`
- `CommandRegistryBuilder::command_with_routine( name, description, routine )` → `command_with_routine( name, description, Kind::String, routine )`, or the schema of what the routine returns
- YAML: add `output_schema: { kind: String }` to every command; JSON: `"output_schema": { "kind": "String" }`
- `#[command]` functions return a `CommandOutput` type: `String`, an integer, `f64`, `bool`, `PathBuf`, `Vec< T >`, or a `#[derive( CommandOutput )]` struct. A function that returned nothing returns `String` now
- A routine returning a JSON record declares a `Kind::Record` with its fields (in YAML, `kind: Object` plus `fields:`), or `Kind::JsonString` for JSON whose shape isn't described; returning a record as text no longer passes the debug-build check. A `Record`, `Object`, `List` or `Map` result has format `"json"`; a text result, in any other format such as `"text"`, declares `String`, or a scalar kind its text parses as
- An output kind registration refuses: give an `Enum` its choices, a `Union` two or more members and a `Record` fields with distinct, non-empty names, and describe the result's own record, at the top or as a top-level `List`'s or `Nullable`'s items, as a `Record` with its fields instead of a bare `Object`
- An argument kind registration refuses → give an `Enum` at least one choice, none of them empty (`Kind::Enum( vec![ "a".into() ] )`)
- A manifest command with `name: ""` → give it a name; `name: "."` keeps the `.test.` 0.60.0 registered for it under `namespace: .test`
- An argument named `help` → rename it; an alias `help` → drop it. The same goes for a `#[command]` function parameter named `help`
- `.with_help_detection( false )` → remove the call, and quote a `"?"` or `"??"` meant as data in a command string; from argv, pass it as a named value, `'msg::?'` or `'msg::"??"'` from a shell
- A positional `?` meant as data → `"?"` in a command string; from argv, where a quoted word keeps its quotes, name its argument: `'msg::?'` from a shell
- From argv, a standalone `?` after a named value, which 0.60.0 appended to it, → keep it in that value's word: `'msg::what ?'` from a shell
- A `help` value that isn't a `Boolean` → `help::1` or `help::0`; code that matched `UnknownParameter` for it matches `ArgumentTypeMismatch`
- From a shell or a script, prefer `help::1` to `?`/`??`: shells expand both as glob patterns (FR-HELP-5)
- A `CliBuilder` dynamic module that can't load, a module file missing `output_schema` among them, fails `build()` where 0.60.0 skipped it with a warning: fix or drop the module, and handle the `Result` that `detect_conflicts_report()` and `MultiYamlAggregator::detect_conflicts()` now return
- A crate including `static_commands.rs`: add `unilang_build` to `[build-dependencies]` and a `build.rs` whose `main` calls `unilang_build::generate_static_registry().unwrap()`. Discovery finds `unilang.commands.yaml` and `*.commands.yaml` under the crate; name any other manifest with `UNILANG_STATIC_COMMANDS_PATH`, or pass it to `generate_static_registry_from()`
- Validation rules in a manifest are text: `- min: 1` → `- "min:1"`
- A manifest kind or default the runtime can't read fails the build: spell a kind as `Kind`'s text form reads it (`String`, `List(Integer)`), and write a default as one YAML scalar, since a list or map fails. A default its argument's kind can't parse still builds and loads, and fails when a command runs without the argument; an `Enum` default outside its choices fails registration, as in 0.60.0. A composite kind now reaches the routine as declared, where 0.60.0 generated `StaticKind::String` for it
- A routine reading an argument from source `MultiYamlAggregator::generate_static_registry_source()` generated → read a list, map or `Object` argument as the kind it declares, where 0.60.0 read list items and map entries as `String`s and an `Object` as `JsonString`; code beside the `include!` that names `StaticArgumentDefinition`, `StaticArgumentAttributes` or `StaticKind` imports them itself
- Build with Rust 1.88 or newer
- `Pipeline::from_static( registry )` → `Pipeline::from_static( registry )?`; `static_registry.into()` → `CommandRegistry::try_from( static_registry )?`
- A declared `.help`, or a declared `.x.help` while `.x`'s auto-help is on (the default) → drop it, and any routine bound to it: the registry generates its own
- A `StaticCommandRegistry::register( … )` call handles the `Result`: `?`, or `.expect( … )` where the command is known to be valid and its name free. A name two `CliBuilder` static modules share → rename it, or give a module a prefix with `static_module_with_prefix()`
- A `StaticCommandRegistry::register_with_routine( … )` that rebinds a name → `unregister()` the name first: a name that already has a dynamic definition or a routine is refused with `CommandAlreadyExists`, where 0.60.0 replaced it
- A `List(Object)` value starting with `[` → one JSON array of objects, `[{"a":1},{"b":2}]`; a list holding an array or a scalar item is comma-separated text not starting with `[` (`{"a":1},[1]`)

### 2026-08-22 - Unified `??` Help System (v0.60.0)

**Breaking:** the parser-level `?` help operator is removed — `?` is now an ordinary value.
A single semantic-level token `??` covers every help surface; position selects scope:

- `??` — global command listing (mirror of bare `.`); `??` with any other argument is NOT help — it fails command lookup instead of silently discarding arguments
- `.cmd ??` — command help page (unquoted, any position)
- `.cmd param::??` — parameter detail page (canonical name or alias; named beats positional; with several named `??`, the first parameter in definition order wins)
- `.cmd unknown::??` — valid-parameter listing, never a dead end
- `.cmd.help` / `.cmd.help <param>` — spelled routes rendering the identical pages
- Quoting opts out: `"??"` is a literal value. `Pipeline::with_help_detection( false )` / `SemanticAnalyzer::with_help_detection( false )` disables detection entirely
- Help interception runs before argument binding: routines never observe an unquoted `??`, and a broken sibling argument cannot mask a help request

**Rendering** delegates to the new `unilang_help` crate (`PlainRenderer` for command pages and listings, `cli_fmt`-backed `CliFmtRenderer` for parameter detail pages). `unilang::help` re-exports `HelpVerbosity`/`HelpDisplayOptions` and exposes `help_command_data`, `help_param_data`, `command_help_text`, `parameter_help_text`, `parameter_help_or_listing`; `HelpGenerator` gains `parameter()`. Command pages now use the full invocable name (`Usage: .ns.cmd`) — fixing un-typeable leaf-name usage lines and the `..cmd` double-dot in unknown-parameter hints.

**Registration lints:** an `Enum` parameter whose default is outside its own choices is rejected at registration (`validate_help_conventions`); a `String` parameter whose description embeds an `a|b|c` choice list prints a non-fatal warning steering to `Kind::Enum` (suppress with `UNILANG_NO_LINT_WARNINGS=1`).

**Help-on-error:** a coercion failure of an empty or `?` value appends "Did you mean 'param::??' for parameter help?" (suppressed for sensitive parameters).

**Default command** (FR-REG-10): `CommandRegistry::set_default_command()` / `CommandRegistryBuilder::default_command()` route an empty command path that carries arguments to a configured command. Registries that never opt in behave exactly as before.

**Manual-testing fixes:**
- `unilang_cli` prints the interpreter's returned `OutputData` (demo routines follow a single-printer contract) — the auto-generated `.command.help` routines previously produced no output from the binary; demo command stdout is unchanged
- Global listing footers advertise `'<command> ??' or '<command>.help'` instead of the removed `'<command> help'` wording
- Examples: `help_conventions_demo` registrations un-double-qualified (namespace was embedded in `name` AND set as `namespace`, registering `.cmd2.cmd2.list`); the advanced REPL example no longer swallows `??` with its trailing-`?` completion, exits 0 on quit, and registers `.fs.list` to match its own guidance text

**Migration:**
- `.cmd ?` → `.cmd ??`
- Quoted `"??"` as a help trigger → unquoted `??` (quoted is now a literal value)
- `GenericInstruction.help_requested` (parser field) is gone — detect help by `ErrorCode::HelpRequested`, or rely on the pipeline converting help to a successful result
- Free function `process_single_command` now converts `HelpRequested` to a successful result, matching `Pipeline::process_command`

### 2026-08-11 - Command List Through `cli_fmt` (v0.59.1)

No 0.59.0 was published.

- `HelpGenerator::list_commands_filtered()` lays out the command list with `cli_fmt`'s help template, a group per category, instead of formatting its own columns.
- Dependency: `cli_fmt` ^0.13.

### 2026-08-06 - Help Display Options on `HelpGenerator` (v0.58.2)

- **New API:** `HelpGenerator::with_display_options( HelpDisplayOptions )`.
- Dependencies: former ^2.52, mod_interface ^0.66, unilang_parser =0.39.2; higher minimums for url, regex, memchr, indexmap and walkdir.

### 2026-07-16 - Validation and Name Fixes (v0.58.1)

No 0.58.0 was published.

**Fixes:**
- An empty command path no longer skips named-argument validation.
- A manifest entry may give its full dotted name without a namespace (`name: .git.commit` is namespace `.git`, name `.commit`), and a bare name given a namespace gains its leading dot (`name: commit` with `namespace: .git` is `.git.commit`).

**Dependencies:** phf and phf_codegen ^0.14, error_tools ^0.41, mod_interface ^0.65, unilang_parser =0.39.1.

### 2026-06-14 - Routine Failures Reported (v0.57.0)

**Fixes:**
- A command whose `routine_link` can't be resolved fails when called, with `ErrorCode::CommandNotImplemented`, instead of returning empty output as if it had run.
- A routine that panics fails its call with `ErrorCode::InternalError` instead of unwinding through the interpreter.
- A validation error for a `sensitive` argument shows `[REDACTED]` instead of the value.

### 2026-06-14 - Placeholder Features Removed, Accessors Renamed (v0.56.0)

**Breaking:**
- 22 features that enabled no code are removed, with the optional dependencies only they pulled in (async-graphql, bincode, libloading, prost, ron, toml, utoipa): `approach_binary`, `approach_graphql`, `approach_inline_literals`, `approach_macro_declarative`, `approach_macro_proc`, `approach_openapi`, `approach_plugin`, `approach_protobuf`, `approach_ron_multi_build`, `approach_ron_runtime`, `approach_ron_single_build`, `approach_toml_multi_build`, `approach_toml_runtime`, `approach_toml_single_build`, `binary_serialization`, `const_parsing`, `graphql_support`, `openapi_support`, `plugin_system`, `protobuf_support`, `ron_parser`, `toml_parser`.
- Renamed:
  - `CommandRegistry::command_add_runtime()` → `register_with_routine()`
  - `CommandRegistry::set_registry_mode()` → `set_mode()`
  - `get_routine()` → `routine()` and `get_help_for_command()` → `help_for_command()`, on `CommandRegistry` and `StaticCommandRegistry`
  - `DynamicCommandMap::get_readonly()` → `lookup()`
  - `CliBuilder::get_mode()` → `aggregation_mode()`, `get_config()` → `config()`
  - `HelpGenerator::auto_categorize_for_test()` → `auto_categorize()`, `format_category_name_for_test()` → `format_category_name()`

**New API:** `CommandStatus::from_str_lossy()`.

**Dependency:** unilang_parser =0.38.0.

**Migration:** drop the removed features from `Cargo.toml`, and rename the calls listed above.

### 2026-06-11 - YAML Through `serde_yaml_ng` (v0.55.0)

**Breaking:** YAML is read with `serde_yaml_ng` instead of `serde_yaml`, which is no longer maintained, so `Error::Yaml` wraps a `serde_yaml_ng::Error`.

### 2026-06-11 - Generated Registry Without `phf_map!` (v0.54.0)

**Fixes:**
- `.help` no longer lists itself (BUG-102).
- The generated static registry is written as `phf_codegen` struct literals instead of the `phf::phf_map!` macro, so downstream crates no longer need `phf` as a direct dependency.

**Dependencies:** requirements are caret (`^`) ranges instead of tilde (`~`); unilang_parser =0.37.0, error_tools ^0.40, mod_interface ^0.64, lru ^0.18.

### 2026-04-19 - Dependency Updates (v0.53.0)

- Dependencies: error_tools ~0.39, former ~2.45, mod_interface ~0.61, unilang_parser ~0.35, lru 0.17.
- No API changes.

### 2026-04-18 - Build Script Split (v0.52.0)

- The build script is split into modules under `build/`.
- Dependency: unilang_parser ~0.34.
- No API changes.

### 2026-03-31 - Dependency Updates (v0.51.0)

- Dependencies: error_tools ~0.38, former ~2.43, mod_interface ~0.59, unilang_parser ~0.33, lru 0.16, simd-json 0.17; the requirements on url, regex, indexmap, memchr, walkdir, phf and phf_codegen accept any compatible release.
- No API changes.

### 2026-03-31 - Normalized String Getters + wTools Dep Upgrades (v0.50.0)

No 0.49.0 was published; this entry was headed v0.49.0 until the changelog was checked against the published crates.

**New API:** `VerifiedCommand::get_string_normalized()` and `require_string_normalized()`
- Added `get_string_normalized< 'a >( &'a self, name : &str ) -> Option< &'a str >` — trims whitespace, returns `Some("")` for whitespace-only (no heap allocation — borrows from self)
- Added `require_string_normalized< 'a >( &'a self, name : &str ) -> Result< &'a str, Error >` — trims required args with same semantics
- Upgraded internal deps: former ~2.42.0 (was ~2.40.0), mod_interface ~0.58.0, strs_tools ~0.43.0, error_tools ~0.37.0

**Migration guide:**
- Old: `cmd.get_string("x").map(|s| s.trim())`
- New: `cmd.get_string_normalized("x")`
- Note: whitespace-only returns `Some("")`; add `.filter(|s| !s.is_empty())` if non-empty value required
- Old (double-trim bug): `cmd.get_string("x").filter(|s| !s.trim().is_empty())`
- New: `cmd.get_string_normalized("x").filter(|s| !s.is_empty())`

**Removed:** the `output` module, deprecated since 0.44.0, with `truncate_width()` and the `output_processing` feature; the 0.44.0 entry lists the replacements.

**Also new:** `StaticCommandRegistry::into_routines()` and `MultiYamlAggregator::yaml_files_mut()`.

**Repository:** the crate moved from `module/core/unilang` to `module/unilang`.

### 2026-02-07 - Conflict Detection Reads Module YAML (v0.48.0)

- `MultiYamlAggregator::detect_conflicts()` compares the commands each module's YAML declares, where it used to compare a placeholder `example` command per module.
- Dependencies: phf and phf_codegen 0.13.1.
- No API changes.

### 2026-01-30 - Pipeline Support for StaticCommandRegistry (v0.47.0)

**New Feature:** Added `Pipeline::from_static()` constructor for direct StaticCommandRegistry support.

**What changed:**
- Added `Pipeline::from_static(StaticCommandRegistry)` constructor method
- Enables direct pipeline creation from static registries without intermediate conversion
- Added comprehensive test coverage (2 new tests in static_registry_conversion_test.rs)

**Why:**
- Simplifies usage pattern for static command registries
- Provides clearer API surface for static vs dynamic registry workflows
- Eliminates need for manual `.into()` conversion in common cases

**Usage:**

**Old pattern (still supported):**
```rust
let static_registry = StaticCommandRegistry::new();
let pipeline = Pipeline::new(static_registry.into());
```

**New pattern (recommended):**
```rust
let static_registry = StaticCommandRegistry::new();
let pipeline = Pipeline::from_static(static_registry);
```

**Benefits:**
- More explicit intent (from_static vs generic into())
- Better discoverability through API naming
- Maintains same performance characteristics (conversion happens once at pipeline creation)

**Feature gate:** Requires `static_registry` feature to be enabled.

---

### 2025-12-19 - Help Display Options (v0.46.0)

Published from the wTools repository (`module/core/unilang`), as was every release before it; 0.47.0 and later are published from this repository.

- **New API:** `HelpDisplayOptions` (`hide_aliases()`, `hide_status()`, `hide_tags()`, `hide_version()`, `with_env_overrides()`); `show_version_in_help` on `CommandDefinition` and `StaticCommandDefinition`, default `true`, set with `CommandDefinition::with_show_version_in_help()` or the builder's `show_version_in_help()`.
- Dependencies: unilang_parser ~0.30, former ~2.40, cli_fmt ~0.3, mod_interface ~0.55, strs_tools ~0.41.

---

### 2025-11-30 - IMPORTANT: Runtime Registration Messaging Update (v0.45.0)

**TL;DR:** Runtime registration is NOT deprecated. It's a performance trade-off with legitimate use cases.

**What changed:**
- Removed misleading `#[deprecated]` attribute from `CommandRegistry::new()` and `register_with_routine()`
- Updated all documentation to emphasize performance trade-offs rather than deprecation
- Clarified appropriate use cases: REPL applications, plugin systems, prototyping

**Why:**
- Runtime registration is REQUIRED by spec (FR-REG-2) and will not be removed
- Has legitimate ongoing use cases (REPL, plugins, prototyping)
- `#[deprecated]` attribute implies future removal, which is incorrect
- Performance penalty (10-50x slower) is the key consideration, not lifecycle status

**For REPL/plugin developers:**
- ✅ Continue using `CommandRegistry::new()` - this is correct for your use case
- ✅ Remove `#[allow(deprecated)]` attributes - no longer needed
- ✅ Understand the performance trade-off (flexibility vs speed)

**For production CLI developers:**
- ⚡ Consider migrating to `StaticCommandRegistry` for 50x speedup
- ⚡ See migration guide: docs/optimization_guide.md
- ⚡ Static registration provides ~80ns lookups vs ~500ns-4μs runtime

**Documentation updates:**
- readme.md: Replaced "deprecation notice" with "performance notice"
- All examples: Updated headers to show appropriate use cases
- Source code: Removed `#[deprecated]` attribute, enhanced doc comments
- spec.md: Added design decision rationale to FR-REG-2

**No breaking changes:** This is a documentation-only update.

---

### 2025-11-29 - Deprecation: Output Processing Module (v0.44.0)

**Deprecation:** The `unilang::output` module is deprecated; 0.50.0 removed it.

**Rationale:**
1. **Architectural Violation**: Output formatting violates FR-SCOPE-2 (framework does not render UI)
2. **Code Duplication**: 90% duplication with `strs_tools::ansi` module (449 duplicate lines)
3. **Single Source of Truth**: String utilities belong in `strs_tools`, not command framework

**Migration Path:** Use `cli_fmt::output` instead.

**Evolution** (as published on crates.io):
1. **v0.43.0**: `unilang::output` added, implemented in unilang (`src/output/truncation.rs`)
2. **v0.44.0**: deprecated, its items re-exported from the dedicated `cli_fmt` crate and `strs_tools`
3. **v0.50.0**: removed

**Old (unilang 0.43.x):**
```rust
use unilang::output::*;
let config = TruncationConfig { head: Some(10), ..Default::default() };
let result = apply_truncation(stdout, stderr, &config);
```

**New (cli_fmt 0.1.0+):**
```rust
use cli_fmt::output::*;
let config = OutputConfig::default().with_head(10);
let result = process_output(stdout, stderr, &config);
```

**API Mapping:**
- `TruncationConfig` → `cli_fmt::output::OutputConfig`
- `apply_truncation()` → `cli_fmt::output::process_output()`
- `TruncatedOutput` → `cli_fmt::output::ProcessedOutput`
- `OutputFilter` → `cli_fmt::output::StreamFilter`
- `truncate_head()` → `strs_tools::string::lines::head()`
- `truncate_tail()` → `strs_tools::string::lines::tail()`
- `truncate_width()` → `strs_tools::ansi::truncate_if_needed()`

**Improvements in New API:**
- Builder pattern for cleaner configuration
- Configurable truncation suffix (vs hardcoded arrow)
- Proper width boundary detection (doesn't truncate text that fits exactly)
- Two-tier Unicode support (char-based vs grapheme-aware)

**Backward Compatibility:** Deprecated re-exports keep the old paths working from 0.44.0 through 0.48.0; 0.50.0 removed them.

**Files Modified:**
- `src/lib.rs` - Made output layer conditional on `output_processing` feature
- `src/output/mod.rs` - Replaced with deprecated re-exports (now point to cli_fmt)
- `src/output/truncation.rs` - Deleted (449 lines)
- `Cargo.toml` - Added `cli_fmt` dependency, deprecated `output_processing` feature
- `tests/output_truncation.rs` - Updated to use `cli_fmt` directly

**Semver:** Minor version (0.44.0) - deprecation with backward compatibility; removed in 0.50.0

---

### 2025-11-25 - Config Extraction, Core Name Validation, Output Truncation (v0.43.0)

**New API:**
- `config_extraction` (feature `json_parser`): `extract_bool()`, `extract_string()`, `extract_string_array()`, `extract_f64()`, `extract_i32()`, `extract_i64()`, `extract_u8()`, `extract_u16()`, `extract_u32()` and `extract_u64()` read typed values from a `ConfigMap`.
- `validation_core`: `validate_command_name_core()`, `validate_namespace_core()`, `validate_version_core()`, `validate_full_name_core()`, `compute_full_name_core()` and `validate_command_definition_core()`.
- `output`: `TruncationConfig`, `apply_truncation()`, `TruncatedOutput`, `OutputFilter`, `truncate_head()`, `truncate_tail()` and `truncate_width()`; deprecated in 0.44.0, removed in 0.50.0.

**Dependencies:** unilang_parser ~0.29, former ~2.39, mod_interface ~0.54, error_tools ~0.36; unicode-segmentation 1.10 added.

---

### 2025-11-19 - Parser Re-export (v0.42.0)

- **New API:** `unilang::parser` re-exports `unilang_parser`, so `use unilang::parser::{ Parser, UnilangParserOptions };` needs no second dependency.
- Dependency: unilang_parser ~0.28.

---

### 2025-11-15 - Category Field Tests (v0.41.0)

- Tests for the 0.40.0 `category` field, and documentation comments; no API or dependency changes.

---

### 2025-11-13 - Feature: Issue-089 - Category Field for Command Grouping (v0.40.0)

**Feature:** Added `category` field to `StaticCommandDefinition` to enable command grouping in CLI help output.

**Motivation:** CLIs with many commands (e.g., wip with 50 commands) benefit from organizing commands by category. The category field allows commands to be grouped under clear headers (GIT OPERATIONS, GITHUB INTEGRATION, etc.) instead of appearing as a flat list.

**Implementation:**
- Added `category: &'static str` field to `StaticCommandDefinition` (src/static_data.rs:161)
- Added `with_category()` builder method (src/static_data.rs:319-323)
- Updated build script to extract category from YAML (build.rs:584, 649)
- Updated conversion to preserve category value (src/static_data.rs - From trait implementation)
- Updated help display with category name mappings (src/help.rs:730+)

**Backward Compatibility:** 100% backward compatible. Old YAML files without `category:` field default to empty string (uncategorized). No breaking changes.

**Test Coverage:** 38 comprehensive tests across 5 test files:
- Unit tests (10): Struct field and builder pattern
- Conversion tests (5): From trait preservation
- Code generation tests (8): Build script output validation
- Backward compatibility tests (4): CRITICAL - validates old YAML still works
- Edge cases tests (11): Unicode, special chars, long names, injection prevention

**Files Modified:**
- Core: `src/static_data.rs`, `build.rs`, `src/help.rs`
- Tests: 5 new test files, updated existing test/example files (15 total)
- Examples: Updated all static command examples

**Categories Supported (wip CLI):**
- authentication, git_operations, github_integration, help, ignore_management, pull_requests, removal_operations, repository_management, utilities

**Validation:** 600+ tests passing (including 38 new category tests), zero regressions, production-ready

**Semver:** Minor version bump (0.39.0 → 0.40.0) - new feature, fully backward compatible

### 2025-11-06 - Bug Fix: Issue-088 - Auto Help Enabled Field Preservation

**Problem:** Static commands with `auto_help_enabled: true` in YAML were incorrectly converted to `auto_help_enabled: false` at runtime, breaking automatic `.command.help` variant generation.

**Root Cause:** Three-layer data integrity chain was broken:
1. `StaticCommandDefinition` struct was missing `auto_help_enabled` field
2. `build.rs` wasn't extracting the field from YAML definitions
3. `From<&StaticCommandDefinition>` conversion was hardcoding `false`

**Fix Applied:**
- Added `auto_help_enabled: bool` field to `StaticCommandDefinition` (src/static_data.rs:51)
- Updated build script to extract field from YAML and include in PHF generation (build.rs:565, 628)
- Fixed conversion to preserve field value instead of hardcoding false (src/static_data.rs:636)
- Updated 21 test/example instances across 7 files
- Added 3 comprehensive bug reproducer tests with 5-section documentation

**Validation:** 600+ tests passing, zero regressions, production-ready

**Files Modified:**
- Core: `src/static_data.rs`, `build.rs`, `tests/data/static_data.rs`
- Tests: `tests/registry/phf_map_functionality.rs`, `tests/registry/registry_basic.rs`, `tests/registry/static_registry.rs`, `tests/parser/static_data_structures.rs`
- Examples: `examples/static_03_performance_comparison.rs`, `examples/compile_time_aggregation.rs`, `examples/13_static_dynamic_registry.rs`

**Knowledge Preserved:**
- Module documentation with "Silent Field Loss" pitfall and prevention strategies
- Build script documentation with "Three-Layer Data Integrity Chain" warning
- Permanent bug reproducer tests marked with `// test_kind: bug_reproducer(BUG-088)`

### 2025-06-28 - Increment 6: Implement CLI Argument Parsing and Execution
*   **Description:** Integrated the `unilang` core into a basic CLI application (`src/bin/unilang_cli.rs`). Implemented a `main` function to initialize `CommandRegistry`, register sample commands, parse command-line arguments, and use `Lexer`, `Parser`, `SemanticAnalyzer`, and `Interpreter` for execution. Handled errors by printing to `stderr` and exiting with a non-zero status code. Corrected `CommandDefinition` and `ArgumentDefinition` `former` usage. Implemented `as_integer` and `as_path` helper methods on `Value` in `src/types.rs`. Updated `CommandRoutine` signatures and return types in `src/bin/unilang_cli.rs` to align with `Result<OutputData, ErrorData>`. Corrected `Parser`, `SemanticAnalyzer`, and `Interpreter` instantiation and usage. Updated `cli_integration_test.rs` to match new `stderr` output format. Removed unused `std::path::PathBuf` import. Addressed Clippy lints (`unnecessary_wraps`, `needless_pass_by_value`, `uninlined_format_args`).
*   **Verification:** All tests passed, including `cli_integration_test.rs`, and `cargo clippy -p unilang -- -D warnings` passed.
*   [2025-07-23] fix(unilang): Resolved compilation error in `unilang_cli.rs` by correcting the parser method and argument type.
*   [2025-07-23] refactor(unilang): Adapted `SemanticAnalyzer` to use the new parser output and updated data models, including handling default arguments.
*   [2025-07-23] refactor(cli): Migrated `unilang_cli` to use the new parsing pipeline and updated command definitions with full metadata.
* [Increment 1.1 | 2025-07-26 05:54:26 UTC] Fixed `unilang::tests::inc::phase2::help_generation_test::test_cli_specific_command_help_add` by adding `use predicates::Predicate;`, explicitly capturing the lifetime with `+ '_`, and updating the expected output for argument descriptions.
* [2025-07-26] Phase 3: Reconciled data models and created comprehensive test plan.
* [2025-07-26] Phase 3: Refactored SemanticAnalyzer to use unilang_parser::GenericInstruction.
* [2025-07-26] Phase 3: Updated unilang_cli binary and core integration tests.
* [2025-07-26] Phase 3: Updated all call sites to use new data models.
* [2025-07-26] Implemented command alias resolution in CLI.
*   [2025-07-26] Added a comprehensive example (`examples/full_cli_example.rs`) demonstrating full framework usage and updated `Readme.md` to reference it.
- Reviewed and documented the initial structure and dependencies of the `unilang` crate.
- Verified the core architectural refactoring and data model updates in `unilang`.