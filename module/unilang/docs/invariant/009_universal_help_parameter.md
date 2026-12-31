# Invariant: Universal Help Parameter

### Scope

- **Purpose:** Guarantee every command answers a help request the same way, so `help::1` and its `?` shorthand work on any command without the command doing anything
- **Responsibility:** States the always-defined, never-shadowed `help` parameter, the shorthands that mean it, and where each authoring path enforces the reserved name
- **In Scope:** The framework-supplied `help` parameter, the reserved name `help`, the equivalence of `?` and `??` to `help::1`, per-path rejection points
- **Out of Scope:** Help page content and verbosity (FR-HELP-2, FR-HELP-7), parameter detail pages (FR-HELP-9), the `.command.help` companions (FR-HELP-4), the parser's tokenization of `?` and `??` (`unilang_parser` Rule 4)

### Invariant Statement

Every command accepts the parameter `help`, of kind `Boolean`, and it means the same thing on all of them: `help::1` renders the command's help page instead of running it, and `help::0` runs the command as if `help` weren't there. No command declares it, because the semantic analyzer supplies it. So no authoring path can leave it out, and no routine ever receives it.

`help` is reserved: no command may declare a parameter, or an alias, named `help`. A parameter by that name could never be reached, because `help::` always reaches the framework first.

An unquoted standalone `?` is shorthand for `help::1`, and so is an unquoted positional `??`. Quoted, both are literal values. So three routes to a command's page always exist and always agree: `.command help::1`, `.command ?` (or `??`), and the `.command.help` companion.

### Enforcement Mechanism

The guarantee has two halves, enforced differently.

**Always defined** is structural. The semantic analyzer handles `help` for every command it resolves, before argument binding (FR-HELP-13). Nothing is stored per command, so nothing per command can be missing, and the guarantee covers commands from every authoring path, framework-made ones included.

**Never shadowed** is checked per authoring path: each one rejects a parameter or alias named `help` at the earliest point it allows. FR-HELP-14's table lists the mechanism per path. The rule, and the rejection message the build and registration share, live in one file, `src/data/reserved_parameter.rs`. `StaticArgumentDefinition`'s `const fn` constructors call it, registration and `unilang_meta`'s `#[command]` call it, and the build script compiles it in as a `#[path]` module the way it does `kind.rs` (see [006_build_runtime_separation.md](006_build_runtime_separation.md)). So no two paths can disagree about which names are reserved.

Two routes skip the check where the definition is written: a `StaticArgumentDefinition` written as a struct literal (its fields are public, so `new()` never runs), and `StaticCommandRegistry::register()`/`register_with_routine()`/`register_typed()`, which run no registration validation of any kind. Neither reaches the semantic analyzer unchecked. The analyzer reads only a `CommandRegistry`, and every way into one — including `CommandRegistry::from( StaticCommandRegistry )`, behind `Pipeline::from_static()`, and `CommandRegistry::from_static_commands()` — runs the registration check. The conversion drops a failing command with a `log::warn!`, the same as for any other invalid definition, and `from_static_commands()` panics. So no command the analyzer can resolve declares `help`.

### Violation Consequences

If a command could lack `help`, `?` would work on some commands and not others, and neither a user nor a tool could rely on it. If a command could shadow it, `help::1` would run that command's routine with `help` set: for a destructive command, the request meant to describe it would execute it instead. And if `?` meant help only sometimes, the same keystroke would sometimes describe a command and sometimes run it.

### Features

| File | Relationship |
|------|--------------|
| [004_help_system.md](../feature/004_help_system.md) | FR-HELP-5 (the `?`/`??` shorthands), FR-HELP-13 (the `help` parameter), FR-HELP-14 (the reserved name, per path) |
| [002_argument_system.md](../feature/002_argument_system.md) | FR-ARG-8: `help` is a known name for every command |
| [001_command_registry.md](../feature/001_command_registry.md) | FR-REG-9: build-time rejection of the reserved name |
| [006_web_api_modality.md](../feature/006_web_api_modality.md) | FR-SCHEMA-7: help responses never reach the interpreter, so no output schema describes them |
| [../../../unilang_meta/docs/feature/001_command_macro.md](../../../unilang_meta/docs/feature/001_command_macro.md) | `#[command]` rejects a function parameter named `help` at compile time |
| [../../../unilang_parser/docs/feature/002_command_path_parsing_rules.md](../../../unilang_parser/docs/feature/002_command_path_parsing_rules.md) | Rule 4: `?` and `??` reach the semantic layer unchanged, including a standalone `?` in argv |

### Invariants

| File | Relationship |
|------|--------------|
| [003_governing_principles.md](003_governing_principles.md) | Consistent help access principle this invariant makes unconditional |
| [006_build_runtime_separation.md](006_build_runtime_separation.md) | Shared-source pattern the build script uses to compile `src/data/reserved_parameter.rs` |
| [008_mandatory_output_schema.md](008_mandatory_output_schema.md) | A command's output schema describes its routine's result, never a help response |

### Architectures

| File | Relationship |
|------|--------------|
| [003_vision_scope.md](../architecture/003_vision_scope.md) | CLI language Rules 4–6: no parser help operator; help handled in the semantic layer |

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | `HELP_PARAMETER`, `is_reserved_parameter()`, and the registration methods and `StaticArgumentDefinition` constructors that reject the reserved name |
| [002_error_codes.md](../api/002_error_codes.md) | `HelpRequested`, the signal every help request produces |

### Sources

| File | Relationship |
|------|--------------|
| `src/data/reserved_parameter.rs` | The reserved name, its `const fn` check, and the rejection message the build and registration share |
| `src/semantic/core.rs` | Handles `help` and the `?`/`??` shorthands before argument binding |
| `src/semantic/validation.rs` | Treats `help` as a known name and offers it as a typo suggestion |
| `src/help/` | The `help` parameter's own detail page (`help::??`) |
| `src/command_validation.rs` | `validate_reserved_parameters()`, run by `validate_command_for_registration()`, rejects the reserved name at registration |
| `src/static_data/private/argument_types.rs` | `StaticArgumentDefinition::new()`/`with_aliases()` reject it during constant evaluation |
| `build/validation.rs` | `check_reserved_parameters()`: build-time rejection for YAML/JSON manifests, called from `build/codegen.rs` |

### Tests

| File | Relationship |
|------|--------------|
| `tests/help/help_parameter.rs` | IN-1, IN-2, IN-3: `help::` on commands from every origin, routines never see it, static routes are checked before the analyzer |
| `tests/help/detection_matrix.rs` | `?` and `??` render what `help::1` renders |
| `tests/semantic/command_validation.rs` | IN-4: registration rejects the reserved name and only that name |
| `tests/build/help_parameter_build_time.rs` | IN-4: the build script rejects the reserved name and only that name |
| `tests/compile_fail/t62_static_argument_named_help.rs` | Constant evaluation rejects `StaticArgumentDefinition::new( "help", … )` |
| `tests/compile_fail/t63_static_argument_alias_help.rs` | Constant evaluation rejects `.with_aliases( &[ "help" ] )` |
| `module/unilang_meta/tests/ui/31_help_param_fails.rs` | `#[command]` rejects a parameter named `help` (tested in the macro's own crate) |
