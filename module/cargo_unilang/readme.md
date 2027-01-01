# Module :: cargo_unilang

[![experimental](https://raster.shields.io/static/v1?label=&message=experimental&color=orange)](https://github.com/emersion/stability-badges#experimental) [![rust-status](https://github.com/Wandalen/unilang/actions/workflows/module_cargo_unilang_push.yml/badge.svg)](https://github.com/Wandalen/unilang/actions/workflows/module_cargo_unilang_push.yml) [![docs.rs](https://img.shields.io/docsrs/cargo_unilang?color=e3e8f0&logo=docs.rs)](https://docs.rs/cargo_unilang) [![discord](https://img.shields.io/discord/872391416519737405?color=eee&logo=discord&logoColor=eee&label=ask)](https://discord.gg/m3YfbXpUUY)

**Scaffolding and health-check tool for unilang projects**

`cargo_unilang` scaffolds new unilang projects that build and run as generated, and detects common anti-patterns in existing ones — duplicate dependencies, a `build.rs` generating the registry by hand, deprecated API calls. It is itself built on unilang and serves as a reference implementation.

## Why This Exists

A real-world project wrote **220 lines of custom `build.rs`** duplicating what `unilang_build` does in one call, resulting in:

- **50× performance degradation** — `OnceLock<HashMap>` at runtime instead of compile-time PHF maps
- **Duplicate dependencies** — `serde_yaml_ng`, `walkdir`, `phf_codegen` already re-exported by unilang
- **4+ hours of wasted development time**

`cargo_unilang` prevents this class of mistake.

## Installation

```bash
# Install from the unilang workspace
cargo install --path module/cargo_unilang

# Or run directly without installing
cargo run --manifest-path module/cargo_unilang/Cargo.toml -- .help
```

## Quick Start

```bash
# Scaffold a new project
cargo_unilang .new project::my-cli

# Validate an existing project
cargo_unilang .check path::./my-project
```

## Commands

### `.new` — Create a project

```bash
cargo_unilang .new project::<name> [template::<type>] [author::<name>] [license::<id>] [verbosity::<0-5>]
```

| Parameter | Required | Default | Description |
|-----------|----------|---------|-------------|
| `project` | yes | — | Package name (valid Rust identifier, max 64 chars) |
| `template` | no | `minimal` | `minimal` or `full` |
| `author` | no | — | Author field in generated `Cargo.toml` |
| `license` | no | `MIT` | License identifier |
| `verbosity` | no | `2` | Output level 0–5 |

**Generated structure** (`minimal`):

```
my-cli/
├── Cargo.toml              ← unilang, and unilang_build as a build-dependency, pinned to this tool's versions
├── build.rs                ← unilang_build::generate_static_registry(): the manifest becomes a static registry
├── src/main.rs             ← a routine for each command, run through Pipeline::from_static
└── unilang.commands.yaml   ← the commands
```

```bash
cd my-cli && cargo run -- .greet name::Alice   # Hello, Alice!
```

A dependency's build script never runs for the crate depending on it, so the project generates its registry in a `build.rs` of its own. To add a command, declare it in `unilang.commands.yaml` and give it a routine in `src/main.rs`.

**Exit codes**: `0` success · `1` any error (invalid parameters, directory already exists, I/O error) · `2` unknown command

### `.check` — Validate a project

```bash
cargo_unilang .check [path::<dir>] [verbosity::<0-5>]
```

| Parameter | Required | Default | Description |
|-----------|----------|---------|-------------|
| `path` | no | `.` | Project directory to check |
| `verbosity` | no | `2` | Output level 0–5 |

Runs three checks:

1. **Custom `build.rs`** — one reading manifests or generating PHF maps itself instead of calling `unilang_build`
2. **Duplicate dependencies** — `serde_yaml_ng`, `walkdir`, `phf` are already provided transitively by unilang
3. **Deprecated API** — `CommandRegistry::new()` replaced by `StaticCommandRegistry::from_commands()`

**Example output** (verbosity 2):

```
Checking unilang project: ./my-project

❌ PROBLEMS DETECTED:

  1. Custom build.rs found
     Location: ./build.rs (220 lines)
     Issue: Duplicates unilang_build's registry generation
     Fix: Replace its body with unilang_build::generate_static_registry().unwrap(), with unilang_build in [build-dependencies]

  2. Duplicate dependencies
     Location: Cargo.toml [dependencies]
     Issue: serde_yaml_ng, walkdir already provided by unilang
     Fix: Remove serde_yaml_ng, walkdir from Cargo.toml

Summary: 2 issue(s) found
```

**Exit codes**: `0` all checks passed · `1` issues found, or any error (invalid parameters, path not accessible) · `2` unknown command

### `.help` / `.`

```bash
cargo_unilang .             # General help
cargo_unilang .help         # General help
cargo_unilang .new.help     # Help for .new
cargo_unilang .check.help   # Help for .check
```

## Verbosity

All commands support `verbosity::<0-5>`:

| Level | Output | Use case |
|-------|--------|----------|
| `0` | Silent — exit code only | CI pipelines |
| `1` | Single line | Shell scripts |
| `2` | Concise multi-line **(default)** | Normal use |
| `3` | + debug info | Troubleshooting |
| `4`–`5` | Maximum debug | Deep diagnostics |

**CI example**:

```bash
cargo_unilang .check verbosity::0
[ $? -eq 0 ] || { echo "unilang project has issues — run .check for details"; exit 1; }
```

## Anti-Patterns Detected

### Custom `build.rs`

```rust
// ❌ Wrong — 220 lines duplicating what unilang_build does
fn main()
{
  let files = discover_yaml_files();
  // ... manual PHF generation ...
}
```

```rust
// ✅ Correct — one call, with unilang_build in [build-dependencies]
fn main()
{
  unilang_build::generate_static_registry().unwrap();
}
```

### Duplicate dependencies

```toml
# ❌ Wrong
[dependencies]
unilang    = "0.60"
serde_yaml_ng = "0.10"  # unilang_build reads the manifests
walkdir    = "2"     # unilang_build finds them

[build-dependencies]
phf_codegen = "0.13" # unilang_build generates the map
```

```toml
# ✅ Correct
[dependencies]
unilang = "0.60"

[build-dependencies]
unilang_build = "0.1"
```

### Deprecated API

```rust
// ❌ Deprecated
let registry = CommandRegistry::new();

// ✅ Current
let registry = StaticCommandRegistry::from_commands( &STATIC_COMMANDS );
```

## Architecture

```
cargo_unilang/
├── src/
│   ├── main.rs                  # Entry point and command dispatcher
│   ├── commands/
│   │   ├── help.rs              # Help strings for all commands
│   │   ├── new.rs               # .new handler — parameter parsing + file generation
│   │   └── check.rs             # .check handler — orchestrates health checks
│   ├── templates/
│   │   ├── cargo_toml.rs        # Cargo.toml template (minimal/full)
│   │   ├── build_rs.rs          # build.rs template
│   │   ├── main_rs.rs           # src/main.rs templates
│   │   └── commands_yaml.rs     # unilang.commands.yaml templates
│   └── checks/
│       ├── build_rs.rs          # Detect a build.rs doing unilang_build's work by hand
│       ├── deps.rs              # Detect duplicate transitive dependencies
│       └── api.rs               # Detect deprecated CommandRegistry::new()
└── tests/
    └── integration_test.rs      # Integration test suite
```

## Testing

```bash
# Full test suite
cargo test

# Integration tests only
cargo test --test integration_test

# Specific test
cargo test test_new_creates_correct_structure
```

## Meta-Compliance

`cargo_unilang` practices what it preaches:

- No `build.rs` — it registers its commands at run time, so it has no manifest to compile
- No duplicate dependencies — only `unilang`, `unilang_build` (whose version it pins), `toml_edit`, `walkdir`
- Uses current API — `StaticCommandRegistry::from_commands()`
- Follows CLI conventions — dot-prefix commands, `param::value` format

## Troubleshooting

**"Unknown command"** — commands require dot-prefix: `.new` not `new`.

**"Invalid parameter format"** — use `key::value` not `--key value`.

**"Project already exists"** — choose a different name or remove the directory first.

**False positive in `.check`** — `deps` check uses TOML parsing, not text matching; file an issue if you hit one.

## Links

- [unilang documentation](https://docs.rs/unilang)
- [unilang repository](https://github.com/Wandalen/unilang)
- [Discord](https://discord.gg/m3yKnHRAGr)

## License

MIT
