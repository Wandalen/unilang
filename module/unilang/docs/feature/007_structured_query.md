# Feature: Structured Query

### Scope

- **Purpose:** Define behavioral requirements for post-execution, SQL-comparable querying of a command's output
- **Responsibility:** FR-QUERY-1..4: the `query::` argument, its JMESPath-based capability set, its documented aggregation gap, and its opt-in integration model
- **In Scope:** The `query::` argument contract, required query capabilities (filter/project/sort/paginate), the explicit aggregation limitation
- **Out of Scope:** `OutputSchema` itself (see `docs/feature/006_web_api_modality.md` FR-SCHEMA-1), the `Kind` description language (see `docs/invariant/007_kind_description_language.md`), any specific crate's implementation details (see roadmap `M8.7`–`M8.8`)

### Design

The original ask behind this feature was a query capability "comparable by completeness with SQL" for any `unilang` command's output. Three prior-art shapes were considered directly: `google.protobuf.FieldMask` (projection-only, too weak alone), OData's `$filter`/`$select`/`$orderby`/`$top`/`$skip` convention (one named HTTP parameter per capability), and JMESPath (one fully-specified expression language covering filter, projection, sort, and slice/paginate in a single string — the same language AWS CLI's and Azure CLI's `--query` flag already run on, with a mature, spec-tested Rust crate). JMESPath was chosen: it covers the SQL-comparable core (`WHERE`/`SELECT`/`ORDER BY`/`LIMIT`) in one argument rather than four, and needs no bespoke grammar design or parser.

The feature is deliberately a thin, optional layer rather than a core framework change: a `query::` argument is just another string argument a command may declare, and applying it is a post-execution step against the command's already-produced result — a `serde_json::Value` — not a new stage in `Pipeline`/`Interpreter`. This is why it works identically across CLI, REST, and MCP without any per-modality integration work: every transport already knows how to pass a string argument through.

The one capability JMESPath does not have is `GROUP BY`-style aggregation. This is accepted as a named v1 gap rather than chased with a bespoke extension — consistent with this project's preference for adopting an existing, fully-specified language over inventing a new one.

### FR-QUERY-1 (Query Argument)

A command **may** declare a `query::` argument whose value is a JMESPath expression string. When present, the expression **must** be applied against the command's own produced result (its `OutputSchema`-typed, JSON-representable value) after the command's routine has run.

**Implementation status:** ⚫ Not yet implemented (follow-on: `unilang_query` crate).

### FR-QUERY-2 (Filter/Project/Sort/Paginate)

The query layer **must** support, via standard JMESPath syntax: filtering (`[?condition]`), projection (`.field`, multi-select), sorting (`sort_by(@, &field)`), and slicing for pagination (`[start:end]`). These four map onto SQL's `WHERE`/`SELECT`/`ORDER BY`/`LIMIT` respectively and together form the SQL-comparable core this feature exists to provide.

**Implementation status:** ⚫ Not yet implemented.

### FR-QUERY-3 (No Aggregation, Documented)

`GROUP BY`-equivalent aggregation **must not** be silently unsupported — it **must** be documented as an explicit v1 limitation (here, and in the query crate's own user-facing documentation), since JMESPath has no aggregation construct and none is planned.

**Implementation status:** ⚫ Not yet implemented (gap is permanent by design, not a pending feature).

### FR-QUERY-4 (Opt-in, No Core Change)

Query support **must** be opt-in per command, implemented entirely in a satellite crate consuming `unilang`'s public types. The core `Interpreter`/`Pipeline` **must not** require any change to support it.

**Implementation status:** ⚫ Not yet implemented.

### Features

| File | Relationship |
|------|--------------|
| [006_web_api_modality.md](006_web_api_modality.md) | `OutputSchema`, the typed result this feature queries against |

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | `OutputSchema`/`FieldDefinition` public type definitions |

### Sources

| File | Relationship |
|------|--------------|
| `module/unilang_types/src/output_schema.rs` | `OutputSchema`, the typed result this feature's `apply_query` operates on |
