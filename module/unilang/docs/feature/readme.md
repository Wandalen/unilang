# Feature Doc Entity

Behavioral feature requirements (FR-*) that define what the unilang framework must do.

### Scope

- **Purpose:** Document functional requirements with FR-* identifiers that the system must satisfy
- **Responsibility:** Answers: what behaviors must the system exhibit, what are the acceptance criteria
- **In Scope:** Functional requirements, FR-* identifiers, behavior specifications, acceptance criteria
- **Out of Scope:** NFRs (see invariant/), design philosophy (see architecture/), public API contracts (see api/), implementation guides (see architecture/)

### Overview Table

| ID | Name | Purpose | Status |
|----|------|---------|--------|
| 001 | [Command Registry](001_command_registry.md) | FR-REG-1 through FR-REG-17: registration requirements | ✅ |
| 002 | [Argument System](002_argument_system.md) | FR-ARG-1 through FR-ARG-8: argument parsing and types | ✅ |
| 003 | [Pipeline](003_pipeline.md) | FR-PIPE-1 through FR-PIPE-7: execution pipeline, execution context, async routines, JSON calls | ✅ |
| 004 | [Help System](004_help_system.md) | FR-HELP-1 through FR-HELP-14: help generation, auto-help, the `help` parameter and its `?`/`??` shorthands, self-exclusion, the reserved `help` name | ✅ |
| 005 | [REPL Interactive](005_repl_interactive.md) | FR-REPL-1, FR-INTERACTIVE-1, FR-MOD-WASM-REPL: modality support | ✅ |
| 006 | [Web API Modality](006_web_api_modality.md) | FR-SCHEMA-1 through FR-SCHEMA-7, FR-WEBAPI-1 through FR-WEBAPI-7, FR-MCP-1 through FR-MCP-5: mandatory output schema, typed output, conformance, JSON Schema, REST, MCP; OpenAPI document generation (FR-WEBAPI-1, -3, -4) not started | ⏳ |
| 007 | [Structured Query](007_structured_query.md) | FR-QUERY-1 through FR-QUERY-4: JMESPath `query::` argument | ⚫ |
