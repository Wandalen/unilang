# module

Workspace crates for the unilang project.

## Responsibility Table

| Crate | Responsibility |
|-------|---------------|
| `unilang/` | Core framework: command registry, execution, multi-modality interface |
| `unilang_types/` | Command description types and the manifest reader both paths share |
| `unilang_build/` | Build-script generator of a crate's static command registry |
| `unilang_parser/` | Parser for Unilang CLI instruction syntax |
| `unilang_help/` | Reusable help-page domain model, verbosity levels, and renderers |
| `unilang_meta/` | Procedural macros for compile-time command registration |
| `cargo_unilang/` | Scaffolding and health check tool for unilang CLI projects |
| `unilang_schema/` | JSON Schema and contracts for command inputs, outputs, errors |
| `unilang_mcp/` | MCP server exposing a command registry as tools |
| `unilang_http/` | REST API serving a command registry over HTTP |
