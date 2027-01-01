# Changelog

### Unreleased

Everything in this section is on `master` but not in the published `0.60.0` crate, which predates it even though `Cargo.toml` still reads `0.60.0`.

**Breaking:**
- `ErrorCode` is `#[non_exhaustive]` and gains `ParseError`, `Cancelled`, `DeadlineExceeded`, and `Custom(CustomCode)` for integrators' codes. A custom code is namespaced (`billing.CARD_DECLINED`, with `unilang` reserved), and no built-in code contains a `.`, so a custom code can never shadow a built-in one (BUG-140). `as_str()` now returns `&str` borrowed from `self` (was `&'static str`). `FromStr` reads a built-in spelling as that code and namespaced text as `Custom`, and refuses anything else with `CustomCodeError` (was `Err(())` for any unrecognized string).
- `ExecutionContext` carries a trace id, a deadline, a `CancellationToken`, the surface, typed extensions and an `OutputSink`, all private: build one with `ExecutionContext::new()` and its `with_*` methods. The zero-field literal `ExecutionContext {}` no longer compiles.
- `ErrorData` gains `details` and `CommandResult` gains `error_data`, so struct literals of either need the new field; `ErrorData::new()`, `CommandResult::succeeded()` and `CommandResult::failed()` build them.
- `Kind` gains `Bytes`, `Nullable`, `Union` and `Record`, and `Value` gains `Bytes`, `Null` and `Record`. Both enums are exhaustive, so a `match` on either needs the new arms.
- `Kind`'s text form round-trips through `Display`/`FromStr` for every kind, nested composites and delimiter slots included, and serde writes and reads that text (`"List(Integer)"`) — 0.60.0 serialized an untagged form it couldn't read back (BUG-139).
- Every command must declare an output schema (FR-SCHEMA-1). `CommandDefinition::output_schema()` returns `&OutputSchema`, never `None`, and each authoring path rejects omission as early as it can: the builder has no `end()`/`build()` until `.output_schema( … )` is set; `StaticCommandDefinition::new( name, namespace, description, output_schema )` takes it and the struct field isn't an `Option`; `CommandRegistryBuilder::command_with_routine( name, description, output_schema, routine )` takes it; YAML/JSON without `output_schema` (or with `null`) fails to load at runtime and fails the build at build time; `#[unilang_meta::command]` takes it from the function's return type, which must implement `CommandOutput`.
- Build-time kinds are parsed with the runtime grammar: a misspelled kind, or a composite one like `List(Integer)` or `Enum(a,b)`, no longer becomes `StaticKind::String` silently. A misspelling fails the build; a composite kind is generated exactly. Argument validation rules and defaults go through the runtime's parsers too, so a rule or default the runtime can't read fails the build instead of vanishing (BUG-123).
- Registration rejects a malformed output kind (FR-SCHEMA-5): an `Enum` without choices, a `Union` of fewer than two members, a `Record` without fields or with empty or repeated field names, and an undescribed `Object` where the result's own record belongs — at the top, or as a top-level `List`'s or `Nullable`'s items.
- Debug builds check every routine's output against its declared schema (FR-SCHEMA-7) and turn a mismatch into an `InternalError`. Structured kinds (`Record`, `Object`, `List`, `Map`) need format `"json"`; plain text declares `String`, or a scalar kind its text parses as. Release builds skip the check; `OutputSchema::check_output()` runs it on demand.
- Debug builds also check every error a routine returns against the command's `error_schema`: an undeclared custom code, missing details, or details of the wrong kind become an `InternalError`. Built-in codes need no declaration.
- `CommandDefinition::new()` and `StaticCommandDefinition::with_output_schema()` are removed.
- `StaticCommandDefinition` gains `short_desc`, `hidden_from_list`, `priority` and `group` (BUG-143), and `error_schema`, `effect`, `surfaces` and `annotations`, so a hand-written struct literal needs them; code the build script generates already has them.
- Every command accepts a `help` parameter without declaring it (invariant 009, FR-HELP-13). `help::1` renders the command's help page instead of running it, `help::0` changes nothing, and any other value fails `Boolean` coercion. A standalone unquoted `?` is shorthand for it again, like `??`: `.cmd ?` and `.cmd a::1 ?` render help where 0.60.0 passed `?` to the command as a value. A quoted `"?"`, and a named `name::?`, stay values. `help::??` renders a detail page for `help` itself, and `hlep::1` suggests `help`.
- `help` is reserved (FR-HELP-14). A parameter or alias named `help` fails registration with `Error::Registration`, fails the build in a YAML/JSON manifest, fails constant evaluation in `StaticArgumentDefinition::new()`/`with_aliases()`, and fails to compile as a `#[unilang_meta::command]` function parameter. Converting a `StaticCommandRegistry` drops such a command, like any other invalid definition.
- `SemanticAnalyzer::with_help_detection()` and `Pipeline::with_help_detection()` are removed (FR-HELP-10): no application can turn help off.

**New API:**
- `OutputSchema` (2026-12-12, mandatory since 2026-12-31): `CommandDefinition::output_schema()` declares the shape of a command's successful result as a `Kind` — a scalar, a `Record`, a list of records, records nested at any depth — with a description and a `sensitive` flag. A record's fields are `FieldDefinition`s inside its `Kind::Record` (`StaticFieldDefinition` in static data); YAML/JSON may spell a record out under `fields:`. `From< Kind >` makes `.output_schema( Kind::String )` enough for text output.
- `CommandOutput` / `OutputValue` and `#[derive( unilang_meta::CommandOutput )]` (FR-SCHEMA-6): a Rust type that knows its own schema and produces matching output — implemented for `String`, `&'static str`, the integer types, `f64`, `bool`, `PathBuf`, `Vec< T >`, and derived record structs.
- `CommandRegistry::register_typed()` / `StaticCommandRegistry::register_typed()` (FR-REG-14): bind a routine returning a `CommandOutput` type. Registration fails when the type's schema differs from the command's declared one, which keeps a YAML or PHF definition and its Rust routine from drifting apart.
- `OutputSchema::check_output()` (FR-SCHEMA-7) and `output_json()`, which reads a conforming output as the JSON value its kind describes; a sensitive schema's mismatch names the kind, never the content. `Kind::output_kind_error()` and `Kind::structure_error()` (FR-SCHEMA-5).
- Declared semantics: `CommandDefinition::effect()` (`Effect::ReadOnly`/`Mutating`/`Destructive`), `surfaces()` with `is_exposed_on()` and the `SURFACE_*` names, and `annotations()`, on every authoring path. Registration refuses an invalid or repeated surface name and an invalid annotation key.
- Declared errors: `ErrorSchema` / `ErrorDefinition` (`CommandDefinition::error_schema()`, `StaticErrorDefinition`), `ErrorData::with_details()`, and `ErrorData::to_json()`, the `{ code, message, details }` envelope adapters report.
- Async routines (feature `async`, no runtime pulled in): `CommandRegistry::register_async()`, `Pipeline::process_command_async()`, `AsyncCommandRoutine` / `CommandFuture`. The sync entry points block on an async routine, so one registration serves both.
- `CancellationToken`, `OutputSink` and `ExecutionContext::check_interrupted()`: cooperative cancellation and deadlines, checked by the interpreter before each command and by a routine between steps, and output streamed while a routine runs (`ExecutionContext::emit()`).
- JSON calls (feature `json_parser`): `Pipeline::process_json_command()` / `process_json_command_async()` and `SemanticAnalyzer::verify_json_call()` run a command from a JSON object of arguments, read by kind through `unilang::types::json_to_value()` (`value_to_json()` converts back). A missing interactive argument is `ArgumentMissing` there, since a JSON call has no one to prompt (FR-WEBAPI-6, FR-MCP-4).
- `SharedCommandRegistry` (copy-on-write snapshots for updating a registry while serving from it), `VersionRequirement` and `CommandRegistry::command_matching()`. `Pipeline::new()` takes `impl Into< Arc< CommandRegistry > >`, so a snapshot runs directly.
- `SchemaFingerprint` (FR-REG-17): `Kind::fingerprint()`, `OutputSchema::fingerprint()`, `ErrorSchema::fingerprint()` and `CommandDefinition::schema_fingerprint()` give a schema a stable 64-bit identity — equal for one shape whatever its descriptions and field order, the same in every process and build — for deduplicating schemas and spotting an interface that changed without a version bump.
- Companion crates on the same definitions: `unilang_schema` (JSON Schema for arguments, outputs and errors, read back without loss), `unilang_mcp` (an MCP server: tools, annotations, structured content, over stdio and Streamable HTTP) and `unilang_http` (a REST API on axum: routes, methods, statuses).
- Opt-in default command (2026-08-23, FR-REG-10): `CommandRegistry::set_default_command()` / `CommandRegistryBuilder::default_command()` route an empty command path that carries arguments to a configured command. Registries that never opt in behave exactly as before.
- `CommandRegistry::unregister()` / `StaticCommandRegistry::unregister()` (FR-REG-11): remove a dynamic command along with its auto-generated `.help` companion. The compile-time static tier stays immutable.
- `CommandRegistry::register_or_replace()` (FR-REG-12): explicit overwrite that returns the replaced definition. Validation runs before anything is removed, so an invalid replacement leaves the existing command intact.
- `ExecutionContext::is_deadline_exceeded()` / `is_cancelled()`: signals a routine may check. Clones of a `CancellationToken` share one signal, so the per-command context a routine receives still observes a cancellation by the caller.
- Concurrency contract (FR-REG-13): `CommandRegistry`, `StaticCommandRegistry`, `Pipeline`, and `ExecutionContext` are guaranteed `Send + Sync`. Runtime add/remove while serving goes through `SharedCommandRegistry`, or `Arc<RwLock<Pipeline>>` and `Pipeline::registry_mut()`. No internal locking is added to the lookup path.
- `unilang::data::HELP_PARAMETER` and the `const fn` `is_reserved_parameter()`, and `command_validation::validate_reserved_parameters()` (FR-HELP-14).

**Fixes:**
- The FR-REG-10 test file `tests/registry/default_command.rs` was never wired into a test harness, so its 8 tests never compiled or ran. It's wired in now, and the compile error it was hiding is fixed.
- Static commands keep `short_desc`, `hidden_from_list`, `priority` and `group` through the build script, the aggregator and the static-to-dynamic conversion (BUG-143).
- The aggregator's generated registry source compiles in a crate depending only on unilang (BUG-145), and keeps argument validation rules (BUG-146).
- `CommandRegistryTrait`'s documentation no longer claims `Pipeline`, `SemanticAnalyzer` and `Interpreter` accept any registry (BUG-144).

**Migration:**
- `match` on `ErrorCode` outside this crate needs a `_` arm
- `let s : &'static str = code.as_str();` → keep the borrow, or `code.as_str().to_string()`
- `ExecutionContext {}` → `ExecutionContext::default()`, or `ExecutionContext::new().with_deadline( d )`
- `ErrorData { code, message, source }` → `ErrorData::new( code, message )`; a `CommandResult` literal → `CommandResult::succeeded( … )` / `failed( … )`
- A custom error code needs a namespace: `"CARD_DECLINED"` → `"billing.CARD_DECLINED"` (`ErrorCode::custom( … )`), declared in the command's `error_schema` before a routine returns it
- `match` on `Kind` or `Value` adds arms for the new variants
- `StaticCommandDefinition` struct literals add the new fields (`short_desc`, `hidden_from_list`, `priority`, `group`, `error_schema`, `effect`, `surfaces`, `annotations`), or start from `new( … )` and its `const` `with_*` methods
- Anything reading a serialized `Kind` expects its text form
- Builder chains: add `.output_schema( Kind::String )` for text output, or a schema describing the JSON a routine returns, before `.end()`/`.build()`
- `CommandDefinition::new( … )` → `CommandDefinition::former()` with `.name()`, `.description()`, `.output_schema()`
- `StaticCommandDefinition::new( name, namespace, description )` → `::new( name, namespace, description, StaticOutputSchema::new( StaticKind::String ) )`; `.with_output_schema( s )` → pass `s` to `new()`; struct literals add `output_schema : StaticOutputSchema::new( … )`
- YAML: add `output_schema: { kind: String }` to every command; JSON: `"output_schema": { "kind": "String" }`
- `#[command]` functions return a `CommandOutput` type: `String`, an integer, `f64`, `bool`, `PathBuf`, `Vec< T >`, or a `#[derive( CommandOutput )]` struct. A function that returned nothing returns `String` now
- A routine returning a JSON record declares a `Kind::Record` with its fields (in YAML, `kind: Object` plus `fields:`), or `Kind::JsonString` for JSON whose shape isn't described; returning a record as text no longer passes the debug-build check
- `if let Some( schema ) = cmd.output_schema()` → `let schema = cmd.output_schema();`
- An argument named `help` → rename it; an alias `help` → drop it. The same goes for a `#[command]` function parameter named `help`
- `.with_help_detection( false )` → remove the call, and quote a `"?"` or `"??"` meant as data
- A positional `?` meant as data → `"?"`, or `'"?"'` from a shell
- From a shell or a script, prefer `help::1` to `?`/`??`: shells expand both as glob patterns (FR-HELP-5)
- `CliBuilder` dynamic modules log a YAML load error and skip the module, so a module file missing `output_schema` disappears with only a warning: check the warnings after upgrading

### 2026-08-20 - Unified `??` Help System (v0.60.0)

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

**Manual-testing fixes:**
- `unilang_cli` prints the interpreter's returned `OutputData` (demo routines follow a single-printer contract) — the auto-generated `.command.help` routines previously produced no output from the binary; demo command stdout is unchanged
- Global listing footers advertise `'<command> ??' or '<command>.help'` instead of the removed `'<command> help'` wording
- Examples: `help_conventions_demo` registrations un-double-qualified (namespace was embedded in `name` AND set as `namespace`, registering `.cmd2.cmd2.list`); the advanced REPL example no longer swallows `??` with its trailing-`?` completion, exits 0 on quit, and registers `.fs.list` to match its own guidance text

**Migration:**
- `.cmd ?` → `.cmd ??`
- Quoted `"??"` as a help trigger → unquoted `??` (quoted is now a literal value)
- `GenericInstruction.help_requested` (parser field) is gone — detect help by `ErrorCode::HelpRequested`, or rely on the pipeline converting help to a successful result
- Free function `process_single_command` now converts `HelpRequested` to a successful result, matching `Pipeline::process_command`

### 2026-03-31 - Normalized String Getters + wTools Dep Upgrades (v0.49.0)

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

### 2025-11-29 - Deprecation: Output Processing Module (v0.43.0)

**Deprecation:** The `unilang::output` module is deprecated and will be removed in v0.32.0.

**Rationale:**
1. **Architectural Violation**: Output formatting violates FR-SCOPE-2 (framework does not render UI)
2. **Code Duplication**: 90% duplication with `strs_tools::ansi` module (449 duplicate lines)
3. **Single Source of Truth**: String utilities belong in `strs_tools`, not command framework

**Migration Path:** Use `cli_fmt::output` instead.

**Evolution:**
1. **v0.30.x**: Original implementation in `unilang::output` (449 lines)
2. **v0.31.0-0.43.0**: Migrated to `strs_tools::cli_output` (eliminated duplication)
3. **v0.44.0+**: Now in dedicated `cli_fmt` crate (proper architectural separation)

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

**Backward Compatibility:** Deprecated re-exports maintain full backward compatibility in 0.43.x. Update before 0.32.0 release.

**Files Modified:**
- `src/lib.rs` - Made output layer conditional on `output_processing` feature
- `src/output/mod.rs` - Replaced with deprecated re-exports (now point to cli_fmt)
- `src/output/truncation.rs` - Deleted (449 lines)
- `Cargo.toml` - Added `cli_fmt` dependency, deprecated `output_processing` feature
- `tests/output_truncation.rs` - Updated to use `cli_fmt` directly

**Semver:** Minor version (0.43.0) - deprecation with backward compatibility, removal planned for 0.32.0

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