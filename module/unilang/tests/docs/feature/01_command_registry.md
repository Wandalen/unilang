# Feature Spec: Command Registry

### Scope

- **Purpose:** Verify all FR-REG behavioral requirements for the command registry feature
- **Responsibility:** Test cases covering static registration, dynamic registration, namespace resolution, alias resolution, explicit naming enforcement, and feature parity
- **In Scope:** FR-REG-1 (static PHF registration), FR-REG-2 (dynamic runtime registration), FR-REG-3 (declarative YAML/JSON loading), FR-REG-4 (namespace support), FR-REG-5 (alias resolution), FR-REG-6 (explicit naming enforcement), FR-REG-7 (CLI module aggregation), FR-REG-8 (static/dynamic parity), FR-REG-9 (build-time validation), FR-REG-10 (opt-in default-command routing), FR-REG-11 (command unregistration), FR-REG-12 (explicit replacement), FR-REG-13 (concurrency contract), FR-REG-14 (typed routine registration), FR-REG-15 (versioned lookup), FR-REG-16 (namespace scope), FR-REG-17 (schema fingerprints)
- **Out of Scope:** Argument binding (FR-ARG); pipeline orchestration (FR-PIPE); help output formatting (FR-HELP)

### FT-1: Static PHF registry lookup returns registered command

- **Given:** A `StaticCommandRegistry` built from a `StaticCommandMap` containing command `.foo` with a known description
- **When:** `registry.get(".foo")` is called
- **Then:** Returns `Some(def)` where `def.name() == ".foo"` and description matches the registered value

### FT-2: Dynamic runtime registration makes command accessible

- **Given:** A `CommandRegistry` initialized from the static map
- **When:** `register_with_routine(&mut registry, definition_for(".bar"))` is called and then `registry.get(".bar")` is called
- **Then:** Returns `Some(def)` with the dynamically registered definition; `.foo` from static initialization still accessible

### FT-3: Dot prefix is mandatory; command without leading dot is rejected

- **Given:** A `CommandDefinition` being constructed with name `"noDotPrefix"`
- **When:** The definition is validated (either at build time or registration time)
- **Then:** An error is returned or compilation fails with a message indicating that command names must begin with `.`

### FT-4: Alias resolution returns canonical command definition

- **Given:** A registry where alias `".f"` maps to canonical command `".foo"`
- **When:** `registry.get(".f")` is called
- **Then:** Returns `Some(def)` where `def.name() == ".foo"` (the canonical name, not the alias)

### FT-5: Multi-YAML conflict detection returns error for duplicate names

- **Given:** Two YAML sources both defining a command named `".dup"` with different descriptions
- **When:** The declarative loader merges the two sources
- **Then:** Returns an error indicating a conflict on `".dup"`; no partial merge is applied

### FT-6: Namespace-nested command distinguishable from top-level command

- **Given:** A registry containing both `".foo"` and `".foo.bar"` as distinct commands
- **When:** `registry.get(".foo")` and `registry.get(".foo.bar")` are called separately
- **Then:** Each call returns the respective distinct definition; neither lookup returns the other

### FT-7: StaticCommandRegistry and CommandRegistry return identical definitions

- **Given:** The same `StaticCommandMap` used to initialize both a `StaticCommandRegistry` and a `CommandRegistry`
- **When:** `get(name)` is called on both registries for the same command name
- **Then:** Both return equivalent definitions (same name, same argument count, same description)

### FT-8: Declarative YAML loading produces valid CommandDefinition

- **Given:** A YAML string defining command `.greet` with one `String` argument `"name"` and description `"Say hello"`
- **When:** `CommandRegistry::load_from_yaml_str(&yaml)` is called
- **Then:** The registry contains `.greet` with the correct description and one argument named `"name"` of `Kind::String`

### FT-9: Build-time validation rejects manifest with invalid command name

- **Given:** A YAML manifest file containing a command entry with name `"no_dot"` and empty namespace
- **When:** The `build.rs` validation logic processes this manifest
- **Then:** A build error is produced with an actionable message referencing the missing dot prefix; the build does not succeed silently

### FT-10: CliBuilder module registration produces prefixed commands

- **Given:** A `CliBuilder` with module `"db"` registered via `static_module_with_prefix("db_module", ".db", db_commands)` containing `".migrate"` and `".rollback"`
- **When:** `builder.build_static()` is called and the resulting map is queried for `".db.migrate"`
- **Then:** Returns `Some(def)` with the prefix-applied name `".db.migrate"`; `".migrate"` alone is NOT found in the map

### FT-11: CliBuilder conflict detection rejects duplicate command names across modules

- **Given:** Two modules both producing a command with the final name `".shared.run"` (via different prefix+name combinations)
- **When:** Both modules are registered in the same `CliBuilder`
- **Then:** Returns an error indicating a naming conflict on `".shared.run"`; the builder does not produce a partial map

### FT-12: CliBuilder build_hybrid produces registry supporting both static and dynamic commands

- **Given:** A `CliBuilder` with one static module containing `".db.migrate"` and `build_hybrid()` called to produce a `CommandRegistry`
- **When:** `register_with_routine(&mut registry, definition_for(".dynamic.cmd"))` is called, then both `".db.migrate"` and `".dynamic.cmd"` are queried
- **Then:** Both lookups succeed; static commands from the builder coexist with dynamically registered commands

<!-- BUG-156 task/unilang/bug/156_spec_mirrors_describe_nonexistent_api.md — a case declares Kind::I32 or Kind::I64, which Kind doesn't have -->

### FT-13: Declarative JSON loading produces valid CommandDefinition

- **Given:** A JSON string defining command `.calc` with one `I64` argument `"value"` and description `"Calculate"`
- **When:** `CommandRegistry::load_from_json_str(&json)` is called
- **Then:** The registry contains `.calc` with the correct description and one argument named `"value"` of `Kind::I64`

### FT-14: Runtime API does not transform command names

- **Given:** A `CommandDefinition` with explicit name `.chat` and empty namespace, registered via `CommandRegistry::register_with_routine`
- **When:** The registry is queried for `.chat`
- **Then:** The command is found under exactly `.chat` with no added, removed, or transformed segments; no alternate spelling (e.g., `.Chat`, `.chat.` ) is created

### FT-15: YAML Format 1, Format 2, and omitted-namespace form all produce the identical resulting full command name

- **Given:** Three YAML command definitions describing the same logical command: Format 1 (`name: ".session.list"`, `namespace: ""` — explicit empty), Format 2 (`name: "list"`, `namespace: ".session"`), and the omitted-namespace compact form (`name: ".session.list"` with no `namespace` field at all)
- **When:** All three are loaded via `CommandRegistry::load_from_yaml_str` into separate registries
- **Then:** All three registries expose the command under the identical full name `.session.list`; Format 2 and the omitted-namespace form additionally agree on `namespace() == ".session"` and `name() == ".list"`, but Format 1's explicit empty namespace does NOT re-derive those fields — `namespace()` remains `""` and `name()` remains `".session.list"` verbatim, differing internally from the other two even though `full_name()` agrees

### FT-16: Build-time validation rejects manifest with duplicate command names

- **Given:** A YAML manifest file containing two command entries that both resolve to full name `.dup.command`
- **When:** The `build.rs` validation logic processes this manifest
- **Then:** A build error is produced showing both occurrences of `.dup.command`; the build does not silently keep only one definition

### FT-17: Registration rejects `multiple:true` argument with non-List storage type

- **Given:** A `CommandDefinition` with one argument having `attributes.multiple == true` and `kind == Kind::String` (not `Kind::List`)
- **When:** `CommandRegistry::register` is called with this definition
- **Then:** Returns `Err(Error::Registration(_))` with a message explaining that `multiple:true` requires `Kind::List` storage to prevent silent data loss; the command is not registered

### FT-18: Build-time validation rejects empty version string

- **Given:** A YAML manifest entry for a valid dot-prefixed command name but with `version: ""`
- **When:** The `build.rs` validation logic processes this manifest
- **Then:** A build error is produced stating the version string cannot be empty; the build does not succeed silently

### FT-19: StaticCommandRegistry auto-generates help companion for registered command

- **Given:** A `StaticCommandRegistry` with a command `.report` registered via `register_with_routine` with `auto_help_enabled` true
- **When:** The registry (or its `CommandRegistry` conversion via `.into()`) is queried for `.report.help`
- **Then:** Returns `Some(def)` for the generated help command, matching the auto-help behavior documented for `CommandRegistry::register()`

### FT-20: Registering static commands also registers the global `.help` command

- **Given:** A fresh `StaticCommandRegistry` converted into a `CommandRegistry` via `TryFrom<StaticCommandRegistry>`
- **When:** The resulting `CommandRegistry` is queried for `.help`
- **Then:** Returns `Some(def)` for the global help command, present even though no command explicitly registered `.help` itself

### FT-21: Duplicate registration via `register()` and `register_with_routine()` return different error variants

- **Given:** A `CommandRegistry` with `.dup` already registered
- **When:** `register()` is called again with a `CommandDefinition` named `.dup`, and separately `register_with_routine()` is called again with a `CommandDefinition` named `.dup`
- **Then:** `register()` returns `Err(Error::Registration(_))`; `register_with_routine()` returns `Err(Error::Execution(ErrorData))` carrying `ErrorCode::CommandAlreadyExists`; both reject the duplicate but surface it through distinct error variants

### FT-22: `CommandRegistryBuilder::build()` silently ignores registration errors while `build_checked()` propagates them

- **Given:** A `CommandRegistryBuilder` with two `command_with_routine` calls using the same command name (the second registration fails internally)
- **When:** `.build()` is called on one copy of the builder state and `.build_checked()` is called on an equivalent copy
- **Then:** `.build()` returns a `CommandRegistry` containing only the first command, with no error surfaced; `.build_checked()` returns `Err(Error::Registration(_))` whose message references the failed duplicate registration

### FT-23: Generated help companion carries a short alias, is hidden from listings, and disables recursive auto-help

- **Given:** A `CommandDefinition` named `.example` registered with `auto_help_enabled` true
- **When:** The registry generates its `.example.help` companion during registration
- **Then:** The generated companion has alias `.example.h`, `hidden_from_list() == true`, `priority() == 999`, and `auto_help_enabled() == false` (preventing a further `.example.help.help` from being generated)

### FT-24: Builder `status("deprecated")` produces structured deprecation metadata distinct from the active default

- **Given:** A `CommandDefinition` built via `CommandDefinition::former().name(".old").description("Old command").status("deprecated")` with a deprecation message set
- **When:** The resulting command's `status()` is inspected
- **Then:** Returns `CommandStatus::Deprecated { reason, .. }` where `reason` matches the supplied deprecation message, `is_deprecated() == true`, and `is_active() == false` — distinct from a command built without `.status(...)` which defaults to `CommandStatus::Active`

### FT-25: Dynamic module aggregation does not double-register a module's auto-generated `.help` companion

- **Given:** A `CliBuilder` with one dynamic YAML module (loaded via `dynamic_module_with_prefix`) containing a single authored command `.example` under prefix `.util`
- **When:** `builder.build()` is called
- **Then:** Build succeeds with no "already registered" error; `.util.example` and `.util.example.help` are both present, correctly prefixed; no unprefixed `.example.help` entry exists in the resulting registry

### FT-26: Configured default command receives empty-path invocations with arguments; unconfigured registries and explicit paths are unaffected

- **Given:** A `CommandRegistry` with `.report` registered (accepting an optional `dry` boolean argument) and `default_command` set to `.report` via `CommandRegistryBuilder::default_command(".report")`
- **When:** Three invocations are analyzed: an empty-path invocation carrying `dry::true` (no dot-prefixed token in the path), an explicit `.report dry::true` invocation, and the same empty-path invocation replayed against a second registry that never configured a default
- **Then:** The first resolves to `.report` with `dry` bound to `true`; the second resolves identically via its explicit path, completely unaffected by the configured default; the third returns the unchanged `ErrorCode::UnknownParameter` rejection for empty-path invocations (`issue-003` behavior), proving the feature has zero effect on registries that don't opt in

### FT-27: `unregister()` removes a command, cleans up its help companion, and cannot touch the static tier

- **Given:** A `CommandRegistry` with `.withhelp` registered (`auto_help_enabled` true, generating `.withhelp.help`), and separately a `StaticCommandRegistry` built from a `StaticCommandMap` containing compile-time command `.static_only` plus a dynamically-added `.dynadd`
- **When:** `registry.unregister(".withhelp")` is called on the first; `static_registry.unregister(".dynadd")` and `static_registry.unregister(".static_only")` are both called on the second
- **Then:** The first call returns `Some(def)` and both `.withhelp` and `.withhelp.help` become unresolvable; unregistering `.dynadd` returns `Some(def)` and removes it; unregistering `.static_only` returns `None` and the command remains present — the compile-time PHF tier is immutable at runtime regardless of `unregister()`'s existence. Unregistering a name that was never registered, on either registry type, returns `None` as a no-op. Re-registering under a name after `unregister()` succeeds, closing the workflow `register()`'s own duplicate-registration error message already recommends.

### FT-28: `register_or_replace()` swaps a definition, validates before removing, and regenerates the help companion

- **Given:** A `CommandRegistry` with `.keep` registered together with a routine, and `.swap` registered without one
- **When:** `register_or_replace()` is called with a valid replacement for `.swap`, with a fresh name, with an invalid replacement for `.keep` (same full name, but a `multiple: true` argument on a non-List kind), and with a replacement whose `auto_help_enabled` is `false`
- **Then:** The valid replacement returns `Some(old)` and the new definition is stored; the fresh name registers and returns `None`; the invalid replacement returns `Err` and `.keep`, `.keep.help`, and its routine are all still present; the help companion disappears for the opt-out replacement and returns once auto help is re-enabled; a successful replacement of a routine-bound command leaves no routine behind

### FT-29: Registries and `Pipeline` are `Send + Sync`, and a shared pipeline supports runtime add/remove while executing

- **Given:** `CommandRegistry`, `StaticCommandRegistry`, `Pipeline`, and `ExecutionContext`, plus a `Pipeline` holding `.stable` (with routine) shared as `Arc<RwLock<Pipeline>>`
- **When:** The four types are checked against a `Send + Sync` bound at compile time; four reader threads each execute `.stable` and `.flaky` 200 times under read locks while one writer thread alternately registers and unregisters `.flaky` 200 times under write locks via `registry_mut()`
- **Then:** All four types satisfy the bound; every `.stable` execution succeeds; every `.flaky` execution either succeeds with its own output or fails with a not-found error, never anything else; no thread panics; and after an even number of rounds `.flaky` is absent while `.stable` remains

### FT-30: `register_typed()` binds a typed routine and rejects one whose type contradicts the declared schema

- **Given:** A `CommandRegistry`, and a `StaticCommandRegistry` built from a `StaticCommandMap`; a record type `Report { name: String, count: i64 }` implementing `CommandOutput` and `OutputValue` by hand, the way `#[derive( CommandOutput )]` would; definitions `.report` declaring `Report::output_schema()`, `.drift` declaring `Kind::String`, and `.renamed` declaring an `Object` whose fields are `title`/`count`
- **When:** `register_typed()` is called on each registry with a routine returning `Report` for `.report`, `.drift` and `.renamed`, and with a routine returning `String` for a definition declaring `Kind::String`; the bound commands are then executed through a `Pipeline`
- **Then:** `.report` and the `String` command register; `.drift` and `.renamed` return `Error::Registration` naming the command and both schemas, and stay unregistered; executing `.report` yields format `"json"` content `{"name":…,"count":…}`; a declared schema differing only in descriptions or field order registers; the `.report.help` companion exists, matching `register_with_routine()`

### FT-31: `command_matching()` returns a command only to a caller whose version requirement it satisfies

- **Given:** A `CommandRegistry` holding `.deploy` at version `2.1.0`, and `VersionRequirement`s parsed from Cargo's forms
- **When:** `command_matching( ".deploy", &requirement )` is called with `^2` and with `^1.4`, and `command_matching( ".missing", &"*" )`; separately, caret, bare, `*` and `=` requirements are matched against sets of versions, and malformed requirement texts are parsed
- **Then:** `^2` gets `.deploy` at `2.1.0`, while `^1.4` and the unknown name get `None`; carets follow Cargo (`^0.4.2` stops before `0.5.0`, `^0.0.2` accepts only `0.0.2`); `=` compares text exactly and a version with a suffix matches only `*` and `=`; each requirement's text round-trips through `Display`, and malformed text fails with "invalid version requirement"

### FT-32: `commands_in()` and `unregister_namespace()` work segment-wise on what a plugin owns

- **Given:** A `CommandRegistry` holding `.video.play`, `.video.cut.fast`, `.videos.list` and `.video`; separately, `.plugin.a` and `.plugin.b` with routines beside `.host`
- **When:** `commands_in( ".video" )` and `commands_in( ".video." )` are called; then `unregister_namespace( ".plugin" )`
- **Then:** Both listings hold exactly `.video.cut.fast`, `.video.play` and their help companions, sorted — not `.videos.list`, `.video` or `.video.help`; `unregister_namespace` returns `.plugin.a` and `.plugin.b`, and their help companions and routines are gone while `.host` and `.help` remain

### FT-33: Schema fingerprints identify a shape across commands, definition sources and processes

- **Given:** Kinds differing in every way `has_same_shape` distinguishes, plus pairs differing only in descriptions or record field order; output and error schemas; `.resize( width : Integer ) -> String` and variants changing one part of its interface each; one command defined three ways — with the builder, in YAML, and as a `StaticCommandDefinition`
- **When:** `fingerprint()` and `schema_fingerprint()` are computed, compared, and written as text
- **Then:** Fingerprint equality agrees with `has_same_shape` for every pair of kinds; descriptions, field order, declared-error order, rule and alias order, and the command's name, version and semantics don't change a fingerprint, while each change to an argument (name, kind, each attribute, rules, aliases), to argument order, or to the output or errors gives a new one; the values for `Kind::String`, `Record(id:Integer,note?:String)`, `OutputSchema::new( Kind::String )` and `.resize` match ones derived from the documented encoding; the text is 16 hex digits that read back in either case, and other text is refused; the three definitions of one command share a fingerprint, and grouping commands by output fingerprint puts those returning one shape together
