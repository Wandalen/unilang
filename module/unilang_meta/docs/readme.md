# docs/

Documentation for the `unilang_meta` crate.

## File Responsibility Table

| File | Responsibility |
|------|----------------|
| `feature/` | Behavioral requirements for meta crate features |
| `invariant/` | Non-negotiable architectural and correctness constraints |

## Related Crates

| Crate | Relationship |
|-------|--------------|
| [`unilang`](../../unilang/docs/feature/readme.md) | Defines the output schema `#[command]` and `#[derive( CommandOutput )]` produce (`feature/006_web_api_modality.md` FR-SCHEMA-6) and the reserved `help` parameter `#[command]` refuses (`invariant/009_universal_help_parameter.md`) |
