# Feature: `.new` Project Scaffolding Command

### Scope

- **Purpose:** Define requirements for the project scaffolding command that generates a correct unilang project structure
- **Responsibility:** Scaffolded file list, accepted parameters, generation constraints (builds and runs as generated)
- **In Scope:** .new command behavior, generated file set, template options, parameter specifications
- **Out of Scope:** .check command, CLI framework requirements, governing scope constraints

`cargo_unilang` must provide a `.new project::<name>` command that creates a `unilang` CLI project which builds and runs its example command as generated, and that accepts `template::minimal|full`, `author`, `license`, and `verbosity` parameters. The project contains:

- `Cargo.toml` — `unilang` as a dependency and `unilang_build` as a build-dependency, pinned to the versions the tool itself is built against, never to a literal
- `build.rs` — calls `unilang_build::generate_static_registry()`, compiling the manifest into the static command registry (a dependency's build script never runs for the crate depending on it)
- `unilang.commands.yaml` — the commands, named so build-time discovery finds it
- `src/main.rs` — includes the registry, gives each declared command its routine with `register_typed`, and runs the command its arguments name through `Pipeline::from_static`

`tests/scaffold_builds.rs` builds and runs each template's project.

### Cross-References

| Type | File | Responsibility |
|------|------|----------------|
| doc  | [api/001_cli_commands.md](../api/001_cli_commands.md) | CLI command signatures and exit codes for .new |
| doc  | [invariant/001_governing_principles.md](../invariant/001_governing_principles.md) | Scope constraints governing the .new command |
