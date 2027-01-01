# templates

The files `.new` writes into a project, as text.

## Responsibility Table

| File | Responsibility |
|------|----------------|
| `mod.rs` | Exports every template generator |
| `cargo_toml.rs` | `Cargo.toml`, pinning the versions this tool is built against |
| `build_rs.rs` | `build.rs`, compiling the manifest into a static registry |
| `main_rs.rs` | `src/main.rs`, giving each declared command its routine |
| `commands_yaml.rs` | `unilang.commands.yaml`, the commands each template declares |
