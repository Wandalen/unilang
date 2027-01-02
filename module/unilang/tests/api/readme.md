# API Domain

Public API contract tests covering all 17 public types and compatibility guarantees defined in `docs/api/001_public_types.md`.

<!-- BUG-156 task/unilang/bug/156_spec_mirrors_describe_nonexistent_api.md — says 17 public types, where docs/api/001_public_types.md lists 34 -->

### Responsibility Table

| File | Responsibility |
|------|----------------|
| `public_types.rs` | AP-1..19 spec cases — builder API, round-trip, type coverage, private fields, static/dynamic conversions, env vars, typed extraction |
| `error_codes.rs` | AP-1..17 spec cases — error code variants, string forms, derives, non-exhaustive wildcard, `Custom` round trip |
