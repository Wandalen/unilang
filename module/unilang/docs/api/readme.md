# API Doc Entity

Public programmatic interfaces exposed to external callers of the `unilang` crate.

### Scope

- **Purpose:** Document the public API surface: types, structs, enums, and environment variables
- **Responsibility:** Answers: what types does the public API expose, what are the stability guarantees
- **In Scope:** Public types, structs, enums, environment variables, API compatibility guarantees
- **Out of Scope:** Internal implementation details, vision/scope prose, migration history, and architectural decisions (see architecture/)

### Overview Table

| ID | Name | Purpose | Status |
|----|------|---------|--------|
| 001 | [Public Types](001_public_types.md) | Public data structures, API reference, and environment variables | ✅ |
| 002 | [Error Codes](002_error_codes.md) | Typed ErrorCode enum values and their meaning | ✅ |
| 003 | [Current State Overview](003_current_state_overview.md) | Full enumeration of every public struct/enum/trait/fn in src/, by module | ✅ |
