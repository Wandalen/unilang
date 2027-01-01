# Registry Tests

Tests for command registration, lookup, static/dynamic modes, and validation.

## Files

| File | Responsibility |
|------|----------------|
| `registry_basic.rs` | Core registration and lookup operations |
| `static_registry.rs` | Compile-time static registry behavior |
| `phf_map_functionality.rs` | PHF-based map lookup correctness |
| `duplicate_detection.rs` | Duplicate command registration error handling |
| `registration_error_handling.rs` | Error paths in command registration |
| `validation_enforcement.rs` | Registry-level validation rule enforcement |
| `debug.rs` | Debug output and introspection of registry state |
| `command_loader_yaml.rs` | YAML file loading into command registry |
| `command_loader_json.rs` | JSON file loading into command registry |
| `command_loader_build_time.rs` | Build-time static command loading paths |
| `command_loader_error.rs` | Error handling for malformed command loader input |
| `rust_dsl_inline_closure.rs` | Rust DSL inline closure command registration |
| `static_const_constructor.rs` | Static const constructor approach for commands |
| `feature_parity.rs` | Feature parity between dynamic and static registries |
| `static_registry_conversion.rs` | Conversion from dynamic definitions to static registry |
| `phf_reexport.rs` | PHF map accessible via unilang re-export without direct dep |
| `multi_yaml_conflict_detection.rs` | Conflict detection when merging multiple YAML sources |
| `static_registry_routines.rs` | `into_routines()` and `TryFrom<StaticCommandRegistry>` routine transfer |
| `command_naming_invariant.rs` | IN-1..3 spec cases — dot-prefix enforcement and full-name construction |
| `default_command.rs` | FR-REG-10: default-command getter/setter/builder validation |
| `unregister.rs` | FR-REG-11: command removal, help-companion cleanup, static-tier immutability |
| `register_or_replace.rs` | FR-REG-12: explicit replacement, validate-before-remove atomicity |
| `concurrency.rs` | FR-REG-13: Send + Sync guarantee, shared-pipeline runtime add/remove |
| `shared_registry.rs` | `SharedCommandRegistry`: snapshots, all-or-nothing updates, no blocking |
| `scoped_lookup.rs` | Version-requirement lookup, namespace scope, registry clones |
| `register_typed.rs` | FR-REG-14: typed routines, bind-time schema comparison on both registries |
