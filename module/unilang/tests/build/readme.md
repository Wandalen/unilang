# Build Domain

Build-time code generation tests: YAML/JSON extraction, PHF generation, hint generation, type analysis, and compile-time validation.

### Responsibility Table

| File | Responsibility |
|------|----------------|
| `helpers_hint_generator.rs` | `build_helpers::HintGenerator` — hint message formatting for type mismatches |
| `helpers_type_analyzer.rs` | `build_helpers::TypeAnalyzer` — type mismatch detection during build |
| `validation.rs` | Build-time validation of command definitions from YAML/JSON sources |
| `phf_codegen_no_leaked_dep.rs` | Codegen: `generate_static_registry_source()` emits no bare `phf_map!` |
| `dependency_standards.rs` | IN-1..5 spec cases — workspace dep version format rules R1–R5 |
| `build_runtime_separation.rs` | IN-1..4 spec cases — build-runtime separation invariant (serde_yaml_ng/json absent at runtime) |
| `compile_fail_tests.rs` | T40/T50/T60–T63 trybuild runner verifying compile-fail fixtures in `tests/compile_fail/` |
| `codegen_harness.rs` | Runs the build script's own codegen on test manifests |
| `output_schema_build_time.rs` | FT-4: the build script's own codegen rejects malformed output schemas |
| `help_parameter_build_time.rs` | FT-31/IN-4: the build script's own codegen rejects a `help` parameter |
| `consumer_crate.rs` | Compiles and runs generated source in a scratch user crate |
| `generated_source_round_trip.rs` | Both generators' compiled output equals the runtime loader's reading |
