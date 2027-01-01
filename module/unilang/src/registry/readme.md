# Registry Module

Split from `registry.rs`. Manages command registration, lookup, and routing.

## Files

| File | Responsibility |
|------|----------------|
| `mod.rs` | Module entry point and public re-exports |
| `traits.rs` | `CommandRoutine`, `AsyncCommandRoutine`, `RegistryMode`, `CommandRegistryTrait`, help formatting |
| `metrics.rs` | `PerformanceMetrics` for tracking lookup statistics |
| `map.rs` | `DynamicCommandMap` — LRU-cached command storage |
| `builder.rs` | `CommandRegistryBuilder` — fluent registry construction |
| `dynamic.rs` | `CommandRegistry` — runtime dynamic command registry |
| `help.rs` | Auto-help companions and the mandatory global `.help` command |
| `typed.rs` | Typed routines: schema comparison and `CommandOutput` wrapping |
| `trait_impl.rs` | `CommandRegistryTrait` impl for `CommandRegistry` |
| `static_reg.rs` | `StaticCommandRegistry` — PHF static + dynamic hybrid registry |
| `bridge.rs` | `TryFrom<StaticCommandRegistry> for CommandRegistry` conversion |
| `shared.rs` | `SharedCommandRegistry` — copy-on-write snapshots for concurrent updates |
| `version_requirement.rs` | `VersionRequirement` — which command versions a caller accepts |
