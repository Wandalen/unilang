# unilang_http Test Suite

Integration tests through the public API: requests sent straight to the router, against one registry of commands covering every effect, method hint, output shape and exposure (`inc/`).

## File Responsibility Table

| File | Responsibility |
|------|---------------|
| `inc/` | Shared command registry and request helpers |
| `routes_test.rs` | Paths, methods, which commands are served, nesting |
| `arguments_test.rs` | Query and body arguments, and those a call refuses |
| `calls_test.rs` | Response bodies and statuses, context hook, hang-ups, origins |
