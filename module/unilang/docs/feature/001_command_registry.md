# Feature: Command Registry

### Scope

- **Purpose:** Define behavioral requirements for command registration and lookup
- **Responsibility:** FR-REG-1 through FR-REG-17: registration, naming, validation, parity, opt-in default-command routing, unregistration, replacement, concurrency, typed routines, versioned lookup, namespace scope, schema fingerprints
- **In Scope:** Static/runtime registration requirements, naming rules, validation behavior, feature parity
- **Out of Scope:** Implementation details, data structure internals, performance benchmarks

### Design

The command registry uses a two-tier architecture. The first tier is a static map generated at compile time from YAML or JSON manifests and embedded in the binary as an optimized, zero-allocation lookup structure. The second tier is a dynamic map populated at runtime through the registration API. Lookups check the static tier first and fall back to the dynamic tier, making static commands both faster and invisible to dynamic-registration code.

All command identifiers use a dot-prefixed addressing scheme (e.g., `.system.echo`). Commands may be organized into namespaces via dot-separated segments. The registry enforces this naming contract at every registration boundary — runtime API, manifest parsing, and static registry generation — rejecting non-compliant names immediately with a clear error.

The registration lifecycle consists of: definition (building a `CommandDefinition` with metadata and argument declarations), binding (associating a `Routine` closure with the definition), and enrollment (submitting both to the registry with full validation). Auto-help enrollment generates a corresponding `.command.help` command for every registered command, making help consistently discoverable.

Alias resolution maps alternative names to the canonical command at lookup time, so routines always receive a `VerifiedCommand` with the canonical name regardless of which alias was invoked.

### FR-REG-1 (Static Registration)

The framework **must** provide a mechanism, via a `build.rs` script, to register commands at compile-time from a manifest file (e.g., `unilang.commands.yaml`).

**Implementation status:** ✅ Implemented by `unilang_build`: a crate's `build.rs` calls `generate_static_registry()`, which reads the crate's manifests (`unilang.commands.yaml`, `*.commands.yaml|yml|json`) and generates the PHF-backed `STATIC_COMMANDS` that `StaticCommandRegistry::from_commands()` takes, into the crate's own `OUT_DIR`. `tests/build/downstream_static_registry.rs` builds and runs it in a separate crate. Two YAML formats supported. Phase 4 complete (M4.2, M4.3). All tests pass.

### FR-REG-2 (Dynamic Registration)

The framework **must** expose a public API (`CommandRegistry::register_with_routine`) for registering new commands and their routines at runtime.

- **Performance Guidance:** Runtime registration has 10-50x slower performance than compile-time registration (FR-REG-1). Production CLIs **should** prefer compile-time registration.
- **Appropriate Use Cases:** REPL applications, plugin systems, and prototyping workflows **should** use runtime registration for necessary flexibility.
- **Design Decision:** This API is not deprecated and will not be removed. The performance trade-off is intentional to support interactive and plugin-based use cases.

**Implementation status:** ✅ Implemented as `CommandRegistry::register_with_routine()`. Supports dynamic registration with full validation including dot-prefix enforcement, duplicate detection, and parameter validation.

### FR-REG-3 (Declarative Loading)

The framework **must** provide functions (`load_from_yaml_str`, `load_from_json_str`) to load `CommandDefinition`s from structured text at runtime.

**Implementation status:** ✅ Implemented as `CommandRegistry::load_from_yaml_str()` and `load_from_json_str()`. Runtime loading from structured text into `CommandDefinition`s.

### FR-REG-4 (Namespace Support)

The framework **must** support hierarchical command organization through dot-separated namespaces (e.g., `.math.add`).

**Implementation status:** ✅ Dot-separated hierarchical namespaces supported throughout. Manifests, at build time and at run time alike, are qualified by `unilang_types::CommandManifest` (`construct_full_command_name()`). Semantic analyzer resolves fully-qualified names at runtime.

### FR-REG-5 (Alias Resolution)

The framework **must** support command aliases. When an alias is invoked, the framework **must** execute the corresponding canonical command.

**Implementation status:** ✅ Aliases implemented in `CommandDefinition::aliases: Vec<String>`. Resolved during named argument binding via alias lookup. `TryFrom<StaticCommandRegistry> for CommandRegistry` preserves aliases through conversion.

### FR-REG-6 (Explicit Command Names)

The framework **must** enforce explicit command naming with the following rules:

- All fully-qualified command names **must** start with a dot prefix (e.g., `.chat`, `.session.list`)
- Runtime API (`CommandRegistry::register_with_routine`) **must** reject command registrations lacking a dot prefix with a clear error
- Runtime API **must not** automatically add, remove, or transform command names — commands are registered and executed exactly as specified
- Build-time YAML manifests **may** use two valid formats that both produce dot-prefixed command names:
  - **Format 1 (Compound Names — Recommended for Examples):** `name: ".session.list"`, `namespace: ""` → produces `.session.list`
  - **Format 2 (Separate Namespace — Valid for Production):** `name: "list"`, `namespace: ".session"` → produces `.session.list` (note: namespace field MUST include dot prefix)
- Manifests are read by one reader, `unilang_types::CommandManifest`, at build time (`unilang_build`) and in runtime declarative loading (`CommandRegistryBuilder::load_from_yaml_str()` / `load_from_json_str()`, FR-REG-3, through `CommandDefinition`'s `Deserialize` impl) alike. It applies the following transformations:
  - If `namespace` is omitted and `name` is compound (`.session.list`): the last segment is the name (`.list`), the rest the namespace (`.session`)
  - Any other `name` starting with `.` (a single segment, or `namespace` given, an explicit `""` included): uses `name` as-is
  - If `namespace` is not empty and `name` lacks `.`: concatenates to produce `{namespace}.{name}` (requires namespace to have dot prefix)
  - If `namespace` is empty and `name` lacks `.`: rejects the command, naming it
- The two supported ways of expressing "no namespace" are therefore not equivalent: an *omitted* `namespace` field triggers the compact-form split on a compound dotted `name`, while an *explicit* `namespace: ""` does not and is honored verbatim. See `invariant/005_command_naming.md` for the runtime concatenation algorithm this depends on.
- Documentation and examples **should** use Format 1 to show users the exact command syntax they will type

**Implementation status:** ✅ Implemented with runtime validation and the shared `CommandManifest` transformations. Two YAML formats documented and tested. All tests passing including test data files using both formats. The runtime deserializer's explicit-vs-omitted empty-namespace distinction was fixed in BUG-103 (previously, an explicit `namespace: ""` was silently overridden by the omitted-namespace compact-form split).

### FR-REG-7 (CLI Module Aggregation)

The framework **must** provide a `CliBuilder` API for aggregating multiple CLI modules into a unified command interface. The API **must** support:

- **Module Registration:** `static_module_with_prefix(name, prefix, commands)` to register command modules with namespace prefixes
- **Conflict Detection:** Automatic detection of duplicate command names or conflicting prefixes when enabled
- **Namespace Isolation:** Each module's commands are isolated within its prefix namespace (e.g., `.db.` prefix for database module)
- **Build Modes:** `build_static()` for compile-time registry (`StaticCommandMap` wrapper), `build_hybrid()` for mixed static/dynamic
- **Prefix Application:** Automatic prefix prepending to all commands in a module (e.g., prefix `.db` + command `.migrate` → `.db.migrate`)
- **Dynamic Module Re-registration Safety:** When aggregating dynamic YAML modules, the builder **must not** re-register a module's own auto-generated `.help`/`.h` companion commands a second time — each module's temporary load pass already auto-generates its own help companions, so re-processing them through the aggregation pipeline would collide with the help companion the final registration step generates for the real command

This enables organizations to consolidate multiple CLI tools while maintaining clear separation of concerns and preventing naming conflicts.

**Implementation status:** ✅ Implemented via `CliBuilder` in the multi-YAML aggregation module. Comprehensive test coverage covering module registration, prefix application, conflict detection, namespace isolation, and build modes. Dynamic module aggregation's own auto-generated `.help` companion filtering was fixed in BUG-104 (previously, `register_dynamic_modules` re-registered a loaded module's already-auto-generated `.help` entries a second time, colliding with the real command's own auto-help registration).

### FR-REG-8 (Static Registry Feature Parity)

The `StaticCommandRegistry` **must** have complete feature parity with `CommandRegistry`. Specifically:

- **Validation:** `StaticCommandRegistry::register()` and `register_with_routine()` **must** validate command definitions using the same rules as `CommandRegistry::register()`, and refuse a name already registered; `register_with_routine()` may bind a routine to a static command, once
- **Auto-Help Generation:** Static commands **must** automatically generate `.command.help` counterparts, identical to `CommandRegistry::register_with_auto_help()`
- **Global Help Registration:** When registering static commands, the framework **must** also register the global `.help` command if not already present
- **Alias Resolution:** `StaticCommandRegistry::command()` **must** resolve aliases to canonical command names, not just exact matches
- **Complete Field Set:** `StaticCommandDefinition` **must** include all fields from `CommandDefinition`, including `short_desc`, `hidden_from_list`, `priority`, and `group` (with defaults for backward compatibility)
- **Conversion Bridge:** The framework **must** provide a `TryFrom<StaticCommandRegistry> for CommandRegistry` conversion, the one `Pipeline::from_static()` performs, registering every command under `CommandRegistry`'s rules and failing, naming the command, on the first one they refuse, never dropping it. A declared help command the new registry already has — the global `.help`, or the `.x.help` it generates for `.x` — gives way to the registry's own when no routine is bound to it; one with a routine is registered like any other command
- **Purpose:** This parity ensures the "define once, use everywhere" vision applies equally to static and dynamic command definitions, allowing seamless migration between approaches

**Implementation status:** ✅ Implemented: `TryFrom<StaticCommandRegistry> for CommandRegistry` conversion bridge (`src/registry/bridge.rs`), failing on the first command it can't register; `StaticCommandRegistry::register()` and `register_with_routine()` call `validate_command_for_registration()` and refuse a registered name; auto-help generated during conversion, aliases preserved through conversion.

### FR-REG-9 (Build-Time Validation)

The `build.rs` script **must** validate all command definitions at compile time with actionable error messages:

- **Command Name Validation:** All command names **must** be validated using the same rules as runtime (dot prefix, valid characters)
- **Version Validation:** Version strings **must** be validated as non-empty
- **Duplicate Detection:** Duplicate command names **must** be detected and rejected with clear error showing both occurrences
- **Parameter Storage Validation:** Parameters with `multiple:true` **must** use List storage type to prevent silent data loss
- **Reserved Parameter Name:** A parameter or alias named `help` **must** fail the build, naming the command and the parameter (FR-HELP-14), with the same rule and message registration uses
- **Field Extraction:** All command fields including `validation_rules` **must** be extracted from YAML/JSON manifests
- **Error Handling:** Invalid manifests **must** cause `cargo build` to fail with clear error messages including file path and line number
- **No Silent Failures:** The script **must not** use `unwrap()` on user-provided data; all errors must be actionable
- **Shared Validation:** Validation logic **should** be shared between build.rs and runtime to avoid duplication
- **Compile-Time Guarantee:** If build.rs validates successfully, the `From<StaticCommandDefinition> for CommandDefinition` conversion **must not** panic at runtime

**Implementation status:** ✅ Implemented in `unilang_build`: every manifest is read by `unilang_types::CommandManifest` (names, namespaces, versions, required fields) and checked by registration's own rules from `unilang_types` (`storage_problem`, `reserved_parameter_problem`, `argument_kind_problem`, `output_schema_problem`, `enum_default_problem`); a name defined twice is rejected naming both files, and every error names the manifest holding the command. `tests/build/build_runtime_parity.rs` checks that the build and the runtime give each manifest the same verdict.

### FR-REG-10 (Opt-In Default Command)

The framework **must** provide an opt-in mechanism for a registry to route an empty command path carrying arguments to a configured fallback command, instead of unconditionally rejecting it:

- **Configuration:** `CommandRegistry::set_default_command(name)` and the equivalent `CommandRegistryBuilder::default_command(name)` fluent method **must** accept a command name and validate it using the same rules as `CommandName::new` (dot prefix, non-empty). `CommandRegistry::default_command()` **must** report the currently configured name, or `None` if unconfigured.
- **Activation Condition:** The fallback **must** activate only when an instruction's command path is empty (no dot-prefixed token resolved into `command_path_slices`) AND at least one named or positional argument is present. An empty path with no arguments **must** continue to produce the help listing, unaffected by this feature.
- **No Override of Explicit Paths:** An instruction that resolves any explicit, non-empty command path **must never** be redirected to the default command, regardless of configuration.
- **Strictly Opt-In:** A registry that never calls `set_default_command` (directly or via the builder) **must** exhibit unchanged behavior — the pre-existing unknown-parameter rejection for empty-path-with-arguments invocations (`issue-003`) — with zero observable difference.
- **Full Validation Preserved:** Once routed, the default command **must** undergo identical lookup, help-token, and argument-binding logic as an explicitly-named command, including unknown-parameter detection (FR-ARG-8). The feature changes command *routing* only; it never bypasses or weakens argument *validation*.
- **Deferred Existence Check:** `set_default_command` **must not** require `name` to already be registered — misconfiguration (a default naming a command that is never registered) **must** surface as the ordinary `CommandNotFound` error at analysis time, not at configuration time.

**Implementation status:** ✅ Implemented via `CommandRegistry::default_command()` / `set_default_command()` and `CommandRegistryBuilder::default_command()`. The empty-path branch in `SemanticAnalyzer::analyze_internal` routes to the configured default only when the path is empty and arguments are present, reusing all downstream command lookup, help-detection, and argument-binding logic unchanged. See `invariant/003_governing_principles.md` (Minimum Implicit Magic — Opt-In Default Command Exception) for the bounded-exception rationale.

### FR-REG-11 (Command Unregistration)

The framework **must** provide a mechanism to remove a dynamically-registered command from a registry at runtime.

- **Scope:** `CommandRegistry::unregister(name)` and `StaticCommandRegistry::unregister(name)` **must** remove `name` from the dynamic tier and return its `CommandDefinition`, or return `None` if `name` is not present there.
- **Help Companion Cleanup:** `CommandRegistry::unregister()` **must** also remove the command's auto-generated `.{name}.help` companion when the removed command had `auto_help_enabled() == true`, so unregistering a command never leaves an orphaned help entry behind.
- **Static Tier Immutability:** `StaticCommandRegistry::unregister()` **must not** be able to remove a compile-time (PHF-backed) static command — the static tier is a `&'static` reference with no runtime mutation path. Calling it on a static-only name **must** return `None`, identical to a name that was never registered at all.
- **No Special-Casing of Global Help:** Neither method special-cases the mandatory global `.help` command — it can be unregistered like any other command if a caller explicitly names it.
- **Design Decision:** This closes a gap that `register()`'s own duplicate-registration error message, and `register_with_routine()`'s equivalent, already pointed callers at (`"Use unregister() first or register_or_replace() for explicit overwrite"`) before either method existed.

**Implementation status:** ✅ Implemented as `CommandRegistry::unregister()` (`src/registry/dynamic.rs`) and `StaticCommandRegistry::unregister()` (`src/registry/static_reg.rs`). `register_or_replace()`, the other alternative that error message names, is FR-REG-12.

### FR-REG-12 (Explicit Replacement)

The framework **must** provide an explicit way to overwrite a registered command, so replacing a command never requires a silent-overwrite code path.

- **Scope:** `CommandRegistry::register_or_replace(command)` **must** register `command`, replacing any dynamic command with the same full name, and return the replaced `CommandDefinition`, or `None` if nothing was registered under that name. `StaticCommandRegistry` has no such method: its `register()` refuses a name already registered, and `unregister()` followed by `register()` replaces a dynamic command.
- **Validate Before Remove:** The replacement **must** be validated with the same rules as `register()` before anything is removed. A replacement that fails validation **must** return `Err` and leave the existing command, its help companion, and its routine untouched.
- **Help Companion:** The help companion **must** be regenerated from the replacement — removed if the replacement has `auto_help_enabled() == false`, recreated otherwise.
- **Routine:** A successful replacement **must** drop the replaced command's routine, matching `unregister()`. Replacing a routine-bound command is `unregister()` followed by `register_with_routine()`.

**Implementation status:** ✅ Implemented as `CommandRegistry::register_or_replace()` (`src/registry/dynamic.rs`), sharing its insert-plus-auto-help step with `register()`.

### FR-REG-13 (Concurrency Contract)

The framework **must** support adding and removing commands at runtime while other threads execute commands, without imposing synchronization cost on single-threaded use.

- **Auto Traits:** `CommandRegistry`, `StaticCommandRegistry`, `Pipeline`, and `ExecutionContext` **must** be `Send + Sync`.
- **No Internal Locking:** Lookup and execution take `&self`; registration and removal take `&mut self`. The lookup path **must not** acquire locks, so the zero-overhead static path stays zero-overhead.
- **Shared Registry:** A host that mutates while serving holds a `SharedCommandRegistry`. Readers run commands from a snapshot (`Pipeline::new( shared.load() )`), which never changes; writers call `update( | registry | … )`, which applies the change to a copy and publishes the copy only if the change returns `Ok` (a panic publishes nothing). Every execution observes a consistent registry: a command is either fully present (definition, routine, help companion) or fully absent, and a batch of changes in one `update` appears together.
- **No Waiting on Running Commands:** A running command keeps the snapshot it started with, so an update never waits for commands in flight, and readers wait only for the publishing pointer swap. Updates run one at a time.
- **Cheap Copies:** `CommandRegistry` is `Clone`; routines are shared between copies, definitions are copied. `Pipeline::registry_mut()` on a pipeline made from a snapshot copies first, so its changes stay local.
- **Design Decision:** Copy-on-write snapshots rather than a lock held during execution. With `Arc<RwLock<Pipeline>>` a long-running command holds the read lock and blocks every registration behind it; snapshots make the cost of an update proportional to the registry size, paid by the writer alone, and keep the lookup path lock-free. Single-threaded use keeps the plain `&`/`&mut` API with no synchronization at all.

**Implementation status:** ✅ `SharedCommandRegistry` (`src/registry/shared.rs`); pinned by compile-time `Send + Sync` assertions, the `Arc<RwLock<Pipeline>>` test (`tests/registry/concurrency.rs`), and snapshot, atomicity and no-waiting tests (`tests/registry/shared_registry.rs`).

### FR-REG-14 (Typed Routine Registration)

The framework **must** let a routine return a typed value instead of `OutputData`, and **must** check at registration that the routine's type matches the command's declared output schema (FR-SCHEMA-1, FR-SCHEMA-6 in `006_web_api_modality.md`).

- **Scope:** `CommandRegistry::register_typed( &command, routine )` and `StaticCommandRegistry::register_typed( command, routine )` accept any `Fn( VerifiedCommand, ExecutionContext ) -> Result< T, ErrorData > + Send + Sync + 'static` where `T: CommandOutput`, and convert each result with `CommandOutput::into_output()`.
- **Bind-Time Comparison:** Registration **must** fail with `Error::Registration` naming the command, its declared schema and the routine's schema whenever the two differ in kind, field names, field kinds, or field optionality. Descriptions and field order aren't compared: they don't change what a consumer receives.
- **Same Rules Otherwise:** Validation, duplicate detection, and help-companion generation **must** match each registry's own `register_with_routine()`.
- **Works for Every Definition Source:** The definition can come from the builder, from runtime YAML/JSON, or from a static PHF entry. For YAML and PHF commands, whose schema is written separately from the routine, this comparison is what keeps the two from drifting.

**Implementation status:** ✅ Implemented (task 121) as `register_typed()` on `CommandRegistry` (`src/registry/dynamic.rs`) and `StaticCommandRegistry` (`src/registry/static_reg.rs`). Both share the comparison and routine wrapping in `src/registry/typed.rs`.

### FR-REG-15 (Versioned Lookup)

The framework **must** let a caller state which versions of a command it accepts, and **must not** hand it a command outside them.

- **Requirement Forms:** `VersionRequirement` parses Cargo's forms — `*`, `=VERSION` (exact text), and `^MAJOR[.MINOR[.PATCH]]` or the bare equivalent (same leftmost non-zero part, at or above the given version). A version that isn't numeric `MAJOR[.MINOR[.PATCH]]` matches only `*` and `=` with its exact text.
- **Lookup:** `CommandRegistry::command_matching( name, &requirement )` returns the command only if its version satisfies the requirement; otherwise `None`, so version skew between a caller (an out-of-process plugin, a remote client) and the registry surfaces as a missing command rather than a call into an incompatible one.

**Implementation status:** ✅ `src/registry/version_requirement.rs`, `CommandRegistry::command_matching()`; tested in `tests/registry/scoped_lookup.rs`.

### FR-REG-16 (Namespace Scope)

The framework **must** let a host list and remove everything under a namespace, the unit a plugin owns.

- **Listing:** `CommandRegistry::commands_in( namespace )` returns the commands whose full name lies under the namespace — segment-wise, so `.video` holds `.video.play` but not `.videos.list` or `.video` itself — with their help companions, sorted by name.
- **Removal:** `CommandRegistry::unregister_namespace( namespace )` removes each of them with its routine and help companion, as `unregister()` does, and returns the removed definitions. Combined with `SharedCommandRegistry::update`, unloading a plugin is one atomic change.

**Implementation status:** ✅ `src/registry/dynamic.rs`; tested in `tests/registry/scoped_lookup.rs`.

### FR-REG-17 (Schema Fingerprints)

The framework **must** give every schema a stable fingerprint, so a host can recognize identical schemas — and deduplicate them — across commands, registries and processes without comparing them field by field.

- **Coverage:** `Kind::fingerprint()`, `OutputSchema::fingerprint()`, `ErrorSchema::fingerprint()` and `CommandDefinition::schema_fingerprint()` each return a `SchemaFingerprint`. A command's covers what a caller sends and gets back: its arguments in declaration order (positional binding depends on it), each with its name, kind, attributes, validation rules and aliases; its output schema; its declared errors.
- **Same Shape, Same Fingerprint:** Two kinds share a fingerprint exactly when `Kind::has_same_shape` (FR-REG-14's comparison) calls them the same. Descriptions, hints, tags, examples, and the order of record fields, validation rules, aliases and declared errors don't count; neither do a command's name, version and semantics. Commands with one interface share a fingerprint, and a command whose interface changed without a version bump gets a new one.
- **Stable:** The value depends on nothing but the schema — not the process, platform, Rust version or build — so one written down by a plugin, a client or a cache can be compared with one computed elsewhere. Its text form is 16 lowercase hex digits (`Display`, read back by `FromStr`). The encoding is part of the contract: changing it changes every fingerprint, so it's a breaking change.
- **Identity, Not Authentication:** The hash (FNV-1a, 64-bit) isn't cryptographic, so a matching fingerprint doesn't prove that a schema an adversary supplied is the expected one.
- **Use:** Grouping commands, or their output schemas, by fingerprint deduplicates them, so a projection can emit each shared schema once. A caller built against a command checks `registry.command( name ).filter( | command | command.schema_fingerprint() == expected )` before calling, which catches the skew `command_matching()` (FR-REG-15) can't see when nobody bumped the version.
- **Design Decision:** The registry doesn't intern schemas itself. Deduplication needs an identity, not shared storage; a host that wants shared storage keys it by fingerprint.

**Implementation status:** ✅ `SchemaFingerprint` and its encoding in `unilang_types`, `CommandDefinition::schema_fingerprint()` in `src/data/schema_fingerprint.rs`; tested in `tests/data/schema_fingerprint.rs`, including one command built in Rust, loaded from YAML and compiled into a static PHF entry getting one fingerprint.

### Analyses

| File | Relationship |
|------|--------------|
| [001_api_analysis.md](../analysis/001_api_analysis.md) | Analysis of this registry's boilerplate patterns |
| [002_usability_improvements.md](../analysis/002_usability_improvements.md) | Usability recommendations for this registry API |

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | Public types for registry and commands |
| [002_error_codes.md](../api/002_error_codes.md) | Error codes from registry operations |

### Architectures

| File | Relationship |
|------|--------------|
| [003_vision_scope.md](../architecture/003_vision_scope.md) | Vision that drives registration requirements |
| [004_implementation_details.md](../architecture/004_implementation_details.md) | PHF static registry internals |

### Features

| File | Relationship |
|------|--------------|
| [002_argument_system.md](002_argument_system.md) | Arguments belonging to registered commands |
| [003_pipeline.md](003_pipeline.md) | Pipeline that queries this registry |
| [004_help_system.md](004_help_system.md) | Help system referencing registered commands |

### Invariants

| File | Relationship |
|------|--------------|
| [002_non_functional_requirements.md](../invariant/002_non_functional_requirements.md) | Performance NFRs for registry operations |
| [003_governing_principles.md](../invariant/003_governing_principles.md) | Fail-fast validation principle |
| [005_command_naming.md](../invariant/005_command_naming.md) | Dot-prefix naming invariant for all registered commands |
| [006_build_runtime_separation.md](../invariant/006_build_runtime_separation.md) | Build-runtime separation ensures static registry zero parsing overhead |
| [008_mandatory_output_schema.md](../invariant/008_mandatory_output_schema.md) | Every registered command declares an output schema; FR-REG-14 makes typed ones correct by construction |
| [009_universal_help_parameter.md](../invariant/009_universal_help_parameter.md) | No registered command declares `help`; FR-REG-9 enforces it at build time |

### Types

| File | Relationship |
|------|--------------|
| [001_command_name.md](../type/001_command_name.md) | CommandName validated newtype for registration identifiers |
| [004_command_status.md](../type/004_command_status.md) | CommandStatus lifecycle enum for command metadata |

### Sources

| File | Relationship |
|------|--------------|
| `src/registry/` | Registry module: static, dynamic, builder, bridge, shared (copy-on-write), version requirements |
| `src/data/command_definition/` | CommandDefinition type and builder |
| `src/data/command_definition/serde_impl.rs` | Runtime YAML/JSON `Deserialize` impl — compact-form namespace split |
| `module/unilang_types/src/schema_fingerprint.rs` | FR-REG-17: `SchemaFingerprint` and its canonical encoding (`SchemaEncoding`) |
| `src/data/schema_fingerprint.rs` | FR-REG-17: `CommandDefinition::schema_fingerprint()`, a command's whole interface in that encoding |
| `src/multi_yaml/builder/private/prefixes.rs` | `CliBuilder` dynamic module aggregation and prefix application |

### Tests

| File | Relationship |
|------|--------------|
| `tests/registry/` | Registry integration tests |
| `tests/registry/default_command.rs` | FR-REG-10: default-command getter/setter/builder validation |
| `tests/semantic/default_command_routing.rs` | FR-REG-10: empty-path routing, FR-ARG-8 preservation, explicit-path precedence |
| `tests/data/validated_command_name.rs` | CommandName validation coverage |
| `tests/regression/namespace_split_and_help_qualification.rs` | Explicit-vs-omitted empty namespace regressions (BUG-103) |
| `tests/regression/dynamic_module_double_help_registration.rs` | Dynamic module `.help` double-registration regression (BUG-104) |
| `tests/registry/unregister.rs` | FR-REG-11: command removal, help-companion cleanup, static-tier immutability |
| `tests/registry/register_or_replace.rs` | FR-REG-12: explicit replacement, validate-before-remove atomicity |
| `tests/registry/concurrency.rs` | FR-REG-13: Send + Sync guarantee, shared-pipeline runtime add/remove |
| `tests/registry/shared_registry.rs` | FR-REG-13: `SharedCommandRegistry` snapshots, all-or-nothing updates, no waiting |
| `tests/registry/scoped_lookup.rs` | FR-REG-15, FR-REG-16: version requirements, namespace scope, registry clones |
| `tests/registry/register_typed.rs` | FR-REG-14: typed routines, bind-time schema comparison on both registries |
| `tests/data/schema_fingerprint.rs` | FR-REG-17: pinned values, agreement with `has_same_shape`, parity across definition sources |

### Guides

| File | Relationship |
|------|--------------|
| [cli_aggregation.md](../cli_aggregation.md) | CliBuilder usage guide for FR-REG-7 module aggregation |
| [cli_definition_approaches.md](../cli_definition_approaches.md) | Catalog of command-definition approaches implementing FR-REG-1/3/6 |
