# Invariant: Build-Runtime Separation

### Scope

- **Purpose:** Guarantee that all YAML/JSON command definition processing occurs at compile time only
- **Responsibility:** Documents the build-time/runtime separation boundary, the source files the build script shares with the runtime, and violation consequences
- **In Scope:** Compile-time-only parsing invariant, OUT_DIR codegen boundary, shared-source `#[path]` modules
- **Out of Scope:** PHF implementation details (see architecture/004), specific build pipeline steps (see build/ source)

### Invariant Statement

For all command definitions loaded via build-time approaches (YAML/JSON single/multi build): all parsing, validation, and code generation occurs during `cargo build` via `build/main.rs`. No YAML or JSON parsing crate is linked into the runtime binary. The runtime binary accesses only the generated static data in `OUT_DIR`.

<!-- BUG-131 task/unilang/bug/131_build_pipeline_docs_cite_nonexistent_code.md — every approach_*_build feature links a runtime parser, so the default build breaks this statement -->
<!-- BUG-130 task/unilang/bug/130_documented_static_registry_unusable_downstream.md — the generated file lives in unilang's OUT_DIR, which a consumer crate can't include -->

### Enforcement Mechanism

The build script (`build/main.rs`) orchestrates: discovery (`build/discovery.rs`) finds YAML/JSON files, parsing uses `serde_yaml_ng`/`serde_json` (build-only deps), validation runs in `build/validation.rs`, and codegen (`build/codegen.rs`) writes Rust source to `OUT_DIR`. The generated file is `include!()`d by `src/static_data/` at compile time. Runtime code never imports `serde_yaml_ng` or `serde_json`.

Where the build script must interpret a definition exactly as the runtime does, it compiles the runtime's own source file into itself as a `#[path]` module: shared source, not shared linkage, so nothing from the build pipeline is linked into the runtime. `src/data/kind.rs` and `src/data/output_schema.rs` are shared this way, so a build-time `output_schema` goes through the runtime's own grammar and defaults (see [008_mandatory_output_schema.md](008_mandatory_output_schema.md)). `src/data/reserved_parameter.rs` is too, so the build reserves the same parameter name registration does (see [009_universal_help_parameter.md](009_universal_help_parameter.md)). A shared file can reach only what the build script compiles in: `std`, `serde`, its fellow shared files, and `build/error.rs`, which stands in for the one `unilang::error::Error` variant `kind.rs` reports with.

### Violation Consequences

If YAML/JSON parsing crates leak into runtime: binary size increases (~500KB+ for serde_yaml_ng), startup latency increases, and the zero-overhead static registry guarantee (NFR-PERF-1) is compromised. Users who only need build-time command definitions would pay for unused runtime parsing capability.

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
| [008_mandatory_output_schema.md](008_mandatory_output_schema.md) | Relies on the shared-source modules to parse build-time output schemas as the runtime does |
| [009_universal_help_parameter.md](009_universal_help_parameter.md) | Relies on a shared-source module to reserve the same parameter name at build time as at registration |

### Sources

| File | Relationship |
|------|--------------|
| `build/main.rs` | Build-time orchestration; declares the shared-source modules |
| `src/static_data/` | Runtime include!() of generated code |
| `src/data/kind.rs`, `src/data/output_schema.rs`, `src/data/reserved_parameter.rs` | Runtime source compiled into the build script unchanged |
| `build/error.rs` | Build-time stand-in for the `Error` variant `kind.rs` uses |

### Tests

| File | Relationship |
|------|--------------|
| `tests/build/build_runtime_separation.rs` | IN-1..4: serde_yaml_ng/serde_json absent at runtime, static const access, validation identity |
| `tests/build/output_schema_build_time.rs` | Runs the build script's own codegen, shared modules included, on output schema manifests |
| `tests/build/help_parameter_build_time.rs` | Runs the same codegen on manifests declaring the reserved `help` parameter |
