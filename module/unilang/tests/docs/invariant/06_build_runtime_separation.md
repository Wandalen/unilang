# Invariant Spec: Build-Runtime Separation

### Scope

- **Purpose:** Verify the compile-time-only processing invariant defined in `docs/invariant/006_build_runtime_separation.md`
- **Responsibility:** Test cases confirming static commands are read only at build time, and that the configuration the invariant names links no YAML or JSON parser
- **In Scope:** Build-time codegen produces valid static data, static data is read without parsing, the runtime runs the name rule the build applies, parser crates in the runtime dependency tree
- **Out of Scope:** PHF implementation details (see `architecture/`); specific YAML schema rules

### IN-1: Runtime binary does not link serde_yaml_ng

- **Given:** `unilang` with `default-features = false` and `features = [ "enabled", "static_registry" ]` — the static registry, without run-time loading
- **When:** Its runtime dependency tree is inspected (`cargo tree --edges=normal`, which leaves out build-dependencies)
- **Then:** `serde_yaml_ng` does not appear; the build reads YAML through `unilang_build`, a build-dependency

### IN-2: Generated static data is accessible at runtime without parsing

- **Given:** A `StaticCommandDefinition` built as a `const`, the form the generated source takes
- **When:** Runtime code reads its fields
- **Then:** Command definitions are available as compile-time constants; no parsing function is called at runtime

### IN-3: The runtime runs the name rule the build applies

- **Given:** A command name with its dot prefix, and one without
- **When:** Each is checked through `unilang::validation_core::validate_command_name_core`, which re-exports the function `unilang_types` defines and `unilang_build` applies to every manifest
- **Then:** The dotted name is accepted and the other rejected with an error naming it; one function, from one crate, serves both paths rather than two copies

### IN-4: Runtime binary does not link serde_json

- **Given:** `unilang` with `default-features = false` and `features = [ "enabled", "static_registry" ]`
- **When:** Its runtime dependency tree is inspected (`cargo tree --edges=normal`)
- **Then:** `serde_json` does not appear; the build reads JSON through `unilang_build`, a build-dependency

### IN-5: Build-time codegen produces valid static data from a real YAML manifest

- **Given:** A real YAML command manifest turned into `OUT_DIR/static_commands.rs` by `unilang_build`, called from unilang's `build/main.rs` during `cargo build` with the `static_registry` feature active (not a hand-constructed `const` in test code)
- **When:** The generated file is `include!()`d and its resulting static command data is read at runtime
- **Then:** The generated static data structurally matches the source YAML manifest's command definitions; the actual build-time codegen output (not a synthetic stand-in) is valid and accessible without any runtime parsing call
