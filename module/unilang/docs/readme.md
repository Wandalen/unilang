# Unilang Documentation

Development knowledge, design decisions, and implementation guidance for the `unilang` crate.

### Doc Entity Collections

| Directory | Responsibility |
|------|----------------|
| `feature/` | Behavioral feature requirements (FR-*) |
| `invariant/` | System invariants: NFRs, vocabulary, governing principles |
| `api/` | Public programmatic interfaces and type definitions |
| `architecture/` | Architectural decisions, mandates, ADRs, migration guides |
| `analysis/` | Codebase analysis and usability findings |
| `type/` | Domain type documentation: validated newtypes and enums |

### Supplementary Guides

| File | Responsibility |
|------|----------------|
| `doc_graph.yml` | Cross-reference graph for all doc instances (nodes + edges) |
| `entity/readme.md` | Registry of all doc entity directories and instances |
| `cli_aggregation.md` | CLI aggregation guide with namespace isolation |
| `cli_definition_approaches.md` | Guide to all command definition approaches |
| `feature_scorecard.md` | Feature prioritization and ROI tracking table |
| `optimization_guide.md` | Performance optimization best practices |
| `parameter_syntax.md` | Parameter syntax reference (`::` operator, quoting) |
| `phf_reexport.md` | PHF re-export usage guide |
| `quick_start.md` | Getting started for new users |
| `roadmap.md` | Future development plans and open questions |
| `troubleshooting.md` | Common errors, type hints, build failure fixes |

### Related Crates

| Crate | Relationship |
|------|--------------|
| [`unilang_meta`](../../unilang_meta/docs/feature/readme.md) | Its `#[command]` and `#[derive( CommandOutput )]` features implement FR-SCHEMA-6 from `feature/006_web_api_modality.md`; `#[command]` enforces `invariant/009_universal_help_parameter.md`'s reserved name at compile time (FR-HELP-14) |
| [`unilang_parser`](../../unilang_parser/docs/feature/readme.md) | Its Rule 4 passes `?` and `??` through unchanged, keeping a standalone one separate in argv, so the semantic layer can treat them as help requests (FR-HELP-5, invariant 009) |
