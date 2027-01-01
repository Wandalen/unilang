# unilang_build

The build-script code generator for [unilang](https://crates.io/crates/unilang)'s static command registry. A crate that declares its commands in manifests calls it from its own `build.rs`; the registry is written to that crate's `OUT_DIR`, the crate includes it, and command lookup is a perfect-hash probe with no manifest parsed at run time.

## Usage

```toml
[dependencies]
unilang = "0.60"

[build-dependencies]
unilang_build = "0.1"
```

```rust,no_run
// build.rs
fn main()
{
  unilang_build::generate_static_registry().unwrap();
}
```

The crate then includes `OUT_DIR/static_commands.rs`, which defines `STATIC_COMMANDS`, and builds its pipeline with `Pipeline::from_static( StaticCommandRegistry::from_commands( &STATIC_COMMANDS ) )?` — unilang's readme has the complete program.

## Which manifests

| Set | Read |
|-----|------|
| `UNILANG_STATIC_COMMANDS_PATH` | That one file, whatever its name |
| `UNILANG_YAML_DISCOVERY_PATHS` | Manifests under these roots, separated like `PATH` |
| Neither | Manifests under the crate's directory |

A manifest is a file named `unilang.commands.yaml` or `*.commands.yaml`, `*.commands.yml`, `*.commands.json`; discovery skips `tests`, `test_data`, `examples`, `target` and hidden directories. Paths are relative to the crate's directory. A library whose own examples include a registry calls `generate_static_registry_from( &[ "unilang.commands.yaml" ] )` instead: cargo gives every build script in a build the same environment, so those variables belong to the crate built on top of it.

## One reading, registration's rules

Every manifest entry is read by `unilang_types::CommandManifest` — the reading unilang's runtime loader does — and checked by the rules registration applies, so a manifest gets the same verdict and the same commands whether it's compiled in or loaded at run time. Anything unreadable or rejected, and any full name defined twice, fails the build with a message naming the file.

Cargo reruns the build script when a manifest or one of the variables changes, or a manifest appears in a directory already holding one. The directory holding the build output is never watched — the build writes to it every time — so a manifest added directly in the crate root is picked up the next time the build script runs for another reason; keep several manifests in a directory of their own.
