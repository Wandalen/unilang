# Build Domain

Build-time code generation tests: YAML/JSON extraction, PHF generation, hint generation, type analysis, and compile-time validation.

<!-- BUG-156 task/unilang/bug/156_spec_mirrors_describe_nonexistent_api.md — the dependency_standards.rs row says IN-1..5, where the file tags IN-1..8 -->

### Responsibility Table

| File | Responsibility |
|------|----------------|
| `helpers_hint_generator.rs` | `build_helpers::HintGenerator` — hint message formatting for type mismatches |
| `helpers_type_analyzer.rs` | `build_helpers::TypeAnalyzer` — type mismatch detection during build |
| `validation.rs` | The build rejects invalid names and versions, naming the file |
| `phf_codegen_no_leaked_dep.rs` | Codegen: `generate_static_registry_source()` emits no bare `phf_map!` |
| `dependency_standards.rs` | IN-1..5 spec cases — workspace dep version format rules R1–R5 |
| `build_runtime_separation.rs` | IN-1..5 spec cases — build-runtime separation invariant (no parser at runtime) |
| `compile_fail_tests.rs` | T40/T50/T50b/T60–T65 trybuild runner verifying compile-fail fixtures in `tests/compile_fail/` |
| `codegen_harness.rs` | Runs `unilang_build` on test manifests |
| `output_schema_build_time.rs` | FT-4: `unilang_build` rejects malformed output schemas |
| `help_parameter_build_time.rs` | FT-31/IN-4: `unilang_build` rejects a `help` parameter |
| `consumer_crate.rs` | Compiles and runs generated source in a scratch user crate |
| `generated_source_round_trip.rs` | Both generators' compiled output equals the runtime loader's reading |
| `build_runtime_parity.rs` | BUG-122: build and runtime give one verdict, one definition |
| `downstream_static_registry.rs` | BUG-130: the readme's Minimal Example runs in a user crate |
