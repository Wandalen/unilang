# Build Helpers

Type analysis and hint generation for the multi-YAML aggregator (`MultiYamlAggregator::analyze_command_types`). The build-time generator, `unilang_build`, doesn't use these: it emits its own type hints for the manifests it reads (`module/unilang_build/src/type_hints.rs`).

## Files

| File | Responsibility |
|------|----------------|
| `type_analyzer.rs` | Detect type mismatches in YAML argument definitions |
| `hint_generator.rs` | Print hints for detected issues to stderr |
