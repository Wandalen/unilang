# Invariant: Build-Runtime Separation

### Scope

- **Purpose:** Guarantee that statically registered commands are read and checked at build time only, and that the build-time generator never reaches the runtime binary
- **Responsibility:** Documents the build-time/runtime boundary, the crate the build shares with the runtime, which features link a parser into the binary, and violation consequences
- **In Scope:** Compile-time-only reading of static commands, the OUT_DIR codegen boundary, the `unilang_types` reader both paths share, parser crates in the runtime dependency tree
- **Out of Scope:** PHF implementation details (see architecture/004), the generator's own steps (see `unilang_build`)

### Invariant Statement

For every command a crate compiles into a static registry from a manifest: the manifest is read, checked and turned into Rust source during `cargo build`, by `unilang_build` in the build script of the crate declaring the command. At run time the command is found by a perfect-hash lookup in the generated `STATIC_COMMANDS`: no manifest is read and nothing is parsed. `unilang_build`, and the YAML and JSON parsers it reads manifests with, are build-dependencies — compiled into the build script, never linked into the binary.

A parser crate reaches the binary only through a feature that parses at run time: `yaml_parser` (`serde_yaml_ng`) and `json_parser` (`serde_json`), which load manifests at run time and which every `approach_*_build` feature enables too, the default included; and `simd` (`simd-json`, used for JSON argument values). With `default-features = false` and `features = [ "enabled", "static_registry" ]`, no YAML or JSON parser is linked.

### Enforcement Mechanism

A crate declaring commands in manifests lists `unilang_build` under `[build-dependencies]` and calls `unilang_build::generate_static_registry()` from its `build.rs`. The generator finds the crate's manifests, reads every entry, checks it by the rules registration applies, and writes `static_commands.rs` to the crate's own `OUT_DIR`; anything it can't read or would reject is a `BuildError` naming the file, which fails the build. The crate `include!`s that file and hands `STATIC_COMMANDS` to `StaticCommandRegistry::from_commands`. The generated source names only unilang's own items — `unilang::static_data`, and `phf` through unilang's re-export — so it compiles in any crate depending on unilang. unilang's own examples and tests include a registry the same way: `build/main.rs` calls `generate_static_registry_from( &[ "unilang.commands.yaml" ] )`, naming its manifest, because cargo hands every build script in a build the same environment and the discovery variables belong to the crate built on top of unilang.

The build and the runtime read manifests with one implementation, not two. `unilang_types` holds the manifest reader (`CommandManifest`, `ArgumentManifest`), the kind and output-schema grammar, the name, namespace and version rules, and registration's definition rules (`storage_problem`, `reserved_parameter_problem`, `argument_kind_problem`, `output_schema_problem`, `enum_default_problem`). unilang links it at run time — `CommandDefinition` and `ArgumentDefinition` deserialize through it, and registration applies its rules — and `unilang_build` links it into the build script. So a manifest gets the same verdict and the same commands whichever path reads it: a build-time `output_schema` goes through the runtime's own grammar and defaults (see [008_mandatory_output_schema.md](008_mandatory_output_schema.md)), and the build reserves the same parameter name registration does (see [009_universal_help_parameter.md](009_universal_help_parameter.md)). The shared piece is a crate, not source compiled into the build script, so the boundary shows in the dependency graph: `unilang_types` depends on `serde` alone, and the parsers come with `unilang_build` on the build side and with `yaml_parser`/`json_parser` on the runtime side.

### Violation Consequences

If the static lookup path read or parsed manifests, every run would pay for it, and the zero-overhead static registry guarantee (NFR-PERF-1) would be lost. If `unilang_build` or its parsers were linked into the binary, a crate using only build-time definitions would carry them (~500KB+ for serde_yaml_ng) for nothing. If the build and the runtime read manifests with separate implementations, one manifest could compile into one command and load as another, or pass one path and fail the other. The default features link `serde_yaml_ng` regardless, for run-time loading; a crate that never loads manifests at run time leaves it out with the configuration above.

### Architectures

| File | Relationship |
|------|--------------|
| [004_implementation_details.md](../architecture/004_implementation_details.md) | PHF codegen that implements the build-time side |

### Features

| File | Relationship |
|------|--------------|
| [001_command_registry.md](../feature/001_command_registry.md) | Static registry that consumes build-time output |

### Invariants

| File | Relationship |
|------|--------------|
| [002_non_functional_requirements.md](002_non_functional_requirements.md) | NFR-PERF-1 zero-overhead guarantee depends on this separation |
| [008_mandatory_output_schema.md](008_mandatory_output_schema.md) | Relies on the shared `unilang_types` reader to parse build-time output schemas as the runtime does |
| [009_universal_help_parameter.md](009_universal_help_parameter.md) | Relies on the shared `unilang_types` rule to reserve the same parameter name at build time as at registration |

### Sources

| File | Relationship |
|------|--------------|
| `module/unilang_build/src/lib.rs` | `generate_static_registry()` and `generate_static_registry_from()`, the build-script entry points |
| `module/unilang_types/src/command_manifest.rs`, `module/unilang_types/src/argument_manifest.rs` | The manifest reader the build and the runtime share |
| `module/unilang_types/src/definition_rules.rs`, `module/unilang_types/src/reserved_parameter.rs` | Registration's rules, which the build applies too |
| `build/main.rs` | unilang's own build script: the registry its examples and tests include |
| `src/static_data/` | The types the generated source is made of (`StaticCommandDefinition`, `StaticCommandMap`) |
| `src/registry/static_reg.rs` | `StaticCommandRegistry`: run-time lookups in the generated map |
| `Cargo.toml` | The features that link a parser: `yaml_parser`, `json_parser`, `simd` |

### Tests

| File | Relationship |
|------|--------------|
| `tests/build/build_runtime_separation.rs` | IN-1..5: no parser in the runtime dependency tree, static data read as constants, the shared name rule at run time, the real generated registry |
| `tests/build/build_runtime_parity.rs` | The build and the runtime give every manifest one verdict and one definition |
| `tests/build/generated_source_round_trip.rs` | The compiled generated source equals the runtime loader's reading |
| `tests/build/downstream_static_registry.rs` | The readme's static-registry example builds and runs in a separate crate |
| `tests/build/output_schema_build_time.rs` | `unilang_build` rejects malformed output schemas as registration does |
| `tests/build/help_parameter_build_time.rs` | `unilang_build` rejects a declared `help` parameter as registration does |
