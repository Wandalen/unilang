# Quick Start Guide

This guide will take you from zero to a working CLI application with compile-time command registration in 6 steps (about 5 minutes).

**What you'll create**: A simple greeting CLI with zero runtime overhead and sub-100ns command lookups.

**What you'll write**:
- ✅ A YAML manifest declaring your commands
- ✅ A `build.rs` with one call, `unilang_build::generate_static_registry()`
- ✅ A routine for each command, in `src/main.rs`

**What you WON'T need to write**:
- ❌ YAML parsing code (`unilang_build` reads your manifest at compile-time)
- ❌ Static map generation (`unilang_build` generates it into your crate's `OUT_DIR`)
- ❌ Parser or `phf` dependencies (`unilang_build` brings its own; unilang re-exports `phf`)

---

## Step 1: Create Project

Create a new Rust binary project:

```bash
cargo new my-cli
cd my-cli
```

**Troubleshooting**:
- **"cargo: command not found"** → Install Rust: https://rustup.rs
- **Permission denied** → Check directory permissions or use `sudo` if needed

---

## Step 2: Add Dependencies

Add unilang, and `unilang_build` as a build-dependency, to your `Cargo.toml`:

```toml
[package]
name = "my-cli"
version = "0.1.0"
edition = "2021"

[dependencies]
# Default enables approach_yaml_multi_build (multi-file auto-discovery)
# This includes: static_registry, yaml_parser, multi_file features
unilang = "0.60"

[build-dependencies]
# Turns your command manifests into a static registry, from build.rs
unilang_build = "0.1"
```

**What this does**:
- Adds unilang with default features
- Adds `unilang_build`, the code generator your `build.rs` calls (Step 4)
- Automatically includes required dependencies (you don't add these)
- Enables multi-file YAML auto-discovery

**Troubleshooting**:
- **"failed to download"** → Check internet connection, try `cargo update`
- **Version conflict** → Use `cargo tree` to check dependency conflicts
- **"Cargo.lock is out of date"** → Run `cargo update`

---

## Step 3: Create YAML Commands

Create `unilang.commands.yaml` in your project root:

```yaml
# unilang.commands.yaml - found by unilang_build, which your build.rs runs
- name: ".greet"
  namespace: ""
  description: "Greet someone"
  version: "1.0.0"
  output_schema:
    kind: String
  arguments:
    - name: "name"
      kind: "String"
      description: "Person to greet"
      attributes:
        optional: true
        default: "World"

- name: ".goodbye"
  namespace: ""
  description: "Say goodbye"
  version: "1.0.0"
  output_schema:
    kind: String
  arguments:
    - name: "name"
      kind: "String"
      description: "Person to say goodbye to"
      attributes:
        optional: false
```

**What this does**:
- Defines 2 commands: `.greet` (optional arg) and `.goodbye` (required arg)
- Declares what each returns (`output_schema`) — every command must
- Versions each command (`version` may be left out; it defaults to `"1.0.0"`)
- Will be discovered automatically by `unilang_build` during `cargo build`, through the `build.rs` you add in Step 4
- Parsed and checked at compile-time, not runtime
- Generates optimized static map for O(1) lookups

**Troubleshooting**:
- **YAML syntax error** → The build fails naming the file; use a YAML validator or check indentation (use spaces, not tabs)
- **File not found** → Ensure `unilang.commands.yaml` is in project root (same dir as Cargo.toml)
- **Wrong name** → Must end in `.commands.yaml`, `.commands.yml` or `.commands.json` — a plain `commands.yaml` isn't picked up

---

## Step 4: Write Code

Create `build.rs` in your project root (same dir as Cargo.toml):

```rust
// build.rs
fn main()
{
  unilang_build::generate_static_registry().unwrap();
}
```

Replace `src/main.rs` with:

```rust
use unilang::prelude::*;

// Include compile-time generated commands
// This file is created by your build.rs (unilang_build) during cargo build
include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );

fn main() -> Result< (), unilang::Error >
{
  // Create static registry with zero runtime overhead
  let mut registry = StaticCommandRegistry::from_commands( &STATIC_COMMANDS );

  // Give each declared command its routine
  let greet = registry.command( ".greet" ).expect( "declared in unilang.commands.yaml" );
  registry.register_typed( greet, | command, _context |
  {
    Ok( format!( "Hello, {}!", command.get_string( "name" ).unwrap_or( "World" ) ) )
  })?;
  let goodbye = registry.command( ".goodbye" ).expect( "declared in unilang.commands.yaml" );
  registry.register_typed( goodbye, | command, _context |
  {
    Ok( format!( "Goodbye, {}!", command.get_string( "name" ).unwrap_or_default() ) )
  })?;
  let pipeline = Pipeline::from_static( registry )?;

  // Get command from argv, program name skipped (handles shell quoting correctly)
  let args : Vec< String > = std::env::args().skip( 1 ).collect();
  let result = pipeline.process_command_from_argv_simple( &args );

  for output in &result.outputs
  {
    println!( "{}", output.content );
  }
  if let Some( error ) = result.error
  {
    eprintln!( "Error: {error}" );
    std::process::exit( 1 );
  }

  Ok( () )
}
```

**What this does**:
- `build.rs` → Runs `unilang_build`, which writes the registry to `static_commands.rs` in your crate's `OUT_DIR`
- `include!()` → Brings in compile-time generated command registry
- `register_typed()` → Binds a command's routine; refused if what it returns doesn't match the manifest's `output_schema`
- `StaticCommandRegistry` → Zero overhead, ~80ns lookup time
- `process_command_from_argv_simple()` → Parses command-line arguments correctly
- Handles success and error cases

**Troubleshooting**:
- **"cannot find macro `include`"** → Standard macro, check Rust installation
- **"STATIC_COMMANDS not found"** → Check `build.rs` calls `unilang_build::generate_static_registry()`, then run `cargo build` (creates static_commands.rs)
- **"OUT_DIR not set"** → Cargo sets it only for a package with a build script: check `build.rs` is in the project root, next to Cargo.toml
- **"declared in unilang.commands.yaml" panic** → The name passed to `registry.command()` isn't in any manifest; check its spelling and leading dot

---

## Step 5: Build (See Unilang Work)

Build your project in very verbose mode — cargo shows a build script's output only then, or when the build fails:

```bash
cargo build -vv
```

**Among the output you should see**:

```
[my-cli 0.1.0] unilang_build: 2 command(s) from 1 manifest(s) into /path/to/my-cli/target/debug/build/my-cli-<hash>/out/static_commands.rs
[my-cli 0.1.0]   /path/to/my-cli/unilang.commands.yaml (2 command(s))
```

**This output proves**:
- `unilang_build` discovered your manifest
- Commands were parsed and checked at compile-time
- The static map was generated into your crate's `OUT_DIR`

**To suppress this output** (for CI builds):
```bash
UNILANG_QUIET_BUILD=1 cargo build
```

Type hints (suggestions such as "this `String` argument looks like a `Boolean`") are silenced separately, with `UNILANG_SUPPRESS_TYPE_HINTS=1`.

**Troubleshooting**:
- **No unilang output shown** → Build with `-vv`; the summary is printed only when the build script runs: on the first build, and after a manifest, `build.rs` or one of the `UNILANG_*` variables changes
- **Build fails with "In file '…'"** → That manifest has a YAML syntax error, or a command in it breaks a definition rule; the message says what's wrong, naming the command when one is at fault
- **"0 command(s) from 0 manifest(s)"** → Ensure the file name ends in `.commands.yaml`, `.commands.yml` or `.commands.json`, and it isn't under `tests/`, `test_data/`, `examples/`, `target/` or a hidden directory
- **Build fails** → Check error message, ensure all dependencies resolved

---

## Step 6: Run

Test your CLI:

```bash
# Using default value
$ cargo run -- .greet
Hello, World!

# With argument
$ cargo run -- .greet name::Alice
Hello, Alice!

# Required argument
$ cargo run -- .goodbye name::Bob
Goodbye, Bob!

# Missing required argument (error)
$ cargo run -- .goodbye
Error: Missing required argument: name

# Unknown command (suggestion)
$ cargo run -- .gret name::Alice
Error: Unknown command '.gret'. Did you mean '.greet'?

# Help — every command accepts help::1 and renders its help page
$ cargo run -- .greet help::1
Usage: .greet
  Greet someone
...
```

### Parameter Syntax

All named parameters use `name::value` — **double colon**:

```bash
# ✅ Correct — double colon
cargo run -- .greet name::Alice
cargo run -- .run file::./examples/plan.md        # file paths work
cargo run -- .fetch url::https://example.com/api  # URLs work
cargo run -- .search query::"multi word string"   # spaces → quote the value

# ❌ Wrong — single colon produces a parse error
cargo run -- .greet name:Alice
```

The `::` operator activates value context: everything after it until whitespace is
one value, including `/`, `.`, `#`, `?`, and other special characters. This means
file paths and URLs are fully supported — just use `::`.

For the complete reference, see [parameter_syntax.md](parameter_syntax.md).

**Troubleshooting**:
- **"Unknown command"** → Check command name starts with `.` (dot)
- **"Parse error" or "Unexpected token"** → Missing `::` — use `name::value`, not `name:value`
- **"Missing required argument"** → Provide all non-optional arguments
- **Quotes issues** → Use `process_command_from_argv()` (already in code) to handle shell quoting

---

## What You Did NOT Write

Let's compare your project to a manual implementation:

### ✅ Your Project (5 minutes)

```
my-cli/
├── Cargo.toml              (5 lines + 2 dependencies)
├── build.rs                (5 lines - one call to unilang_build)
├── unilang.commands.yaml   (27 lines)
└── src/main.rs             (40 lines, routines included)
────────────────────────
Total: ~80 lines
Build time: ~5 seconds
Lookup time: ~80ns
```

### ❌ Manual Implementation (4+ hours)

```
manual-cli/
├── Cargo.toml           (20+ lines with build-dependencies)
├── build.rs             (220 lines - YAML discovery, parsing, static map codegen)
├── commands.yaml        (15 lines)
└── src/main.rs          (50+ lines - manual registry, parsing)
────────────────────────
Total: ~300+ lines
Build time: ~10 seconds
Lookup time: ~4,000ns (50x slower if using HashMap instead of static map)
Common mistakes: Lazy static map (OnceLock<HashMap>), duplicate dependencies
```

**Real-world example**: See [`willbe/module/lib/build.rs`](https://github.com/Wandalen/wTools/tree/master/module/willbe/module/lib/build.rs) (220 lines of unnecessary code with 50x performance degradation).

---

## Next Steps

### Add More Commands

Create additional manifests (auto-discovered), organized by module in a directory of their own:

```
my-cli/
├── unilang.commands.yaml
└── commands/
    ├── auth.commands.yaml   (a list of commands, like unilang.commands.yaml)
    └── file.commands.yaml
```

Every file named `*.commands.yaml`, `*.commands.yml` or `*.commands.json` in your project — outside `tests/`, `test_data/`, `examples/`, `target/` and hidden directories — is automatically discovered and combined into one static registry. A command name defined twice fails the build, naming both files.

Cargo rebuilds the registry when a manifest changes, or a new one appears in a directory that already holds one. It doesn't watch the project root itself (it holds `target/`), nor a directory with no manifest yet, so after adding a manifest to the project root, or the first one to a new directory, run `touch build.rs` before building.

### Use Namespaces

Organize commands hierarchically:

```yaml
- name: "list"
  namespace: ".file"
  description: "List files"
  version: "1.0.0"
  output_schema:
    kind: String
  # Usage: my-cli .file.list
```

The compact form, `name: ".file.list"` with no `namespace`, declares the same command. A namespace needs its leading dot: `namespace: "file"` fails the build.

### Add Validation

Add validation rules to arguments:

```yaml
arguments:
  - name: "age"
    kind: "Integer"
    validation_rules:
      - "min:0"
      - "max:150"
```

Each rule is text: `min:`, `max:`, `minlength:`, `maxlength:`, `pattern:` or `minitems:`, followed by its value.

### Enable REPL Mode

Add interactive mode to your CLI:

```rust
use unilang::prelude::*;

include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );

fn main() -> Result< (), Box< dyn std::error::Error > >
{
  let mut registry = StaticCommandRegistry::from_commands( &STATIC_COMMANDS );
  // ... register each command's routine with register_typed, as in Step 4 ...
  let pipeline = Pipeline::from_static( registry )?;

  // REPL loop
  loop
  {
    let mut input = String::new();
    std::io::stdin().read_line( &mut input )?;

    if input.trim() == "exit" { break; }

    let result = pipeline.process_command_simple( &input );
    if result.success
    {
      println!( "{}", result.outputs[ 0 ].content );
    }
  }

  Ok( () )
}
```

### Use cargo_unilang Tool

Scaffold new projects faster:

```bash
cargo install cargo_unilang
cargo_unilang .new project::my-other-cli
cd my-other-cli
cargo run -- .greet name::Alice
```

### Health Check

Verify your project follows best practices:

```bash
cargo install cargo_unilang
cargo_unilang .check
```

Detects:
- A build.rs generating the registry itself instead of calling `unilang_build`
- Duplicate dependencies
- Deprecated API usage

Manifest errors aren't its job: the build itself fails on them, naming the file.

---

## Common Issues

### Issue: "OUT_DIR environment variable not found"

**Causes**:
- The project has no `build.rs` (cargo sets `OUT_DIR` only for a package with a build script)
- Trying to run code outside of cargo build

**Solution**: Add the `build.rs` from Step 4, and always use `cargo build` or `cargo run`, not `rustc` directly

### Issue: "STATIC_COMMANDS not found"

**Cause**: Build hasn't run yet or build failed, or `build.rs` doesn't call `unilang_build::generate_static_registry()`
**Solution**: Check `build.rs`, run `cargo clean && cargo build` and check for build errors

### Issue: "No manifests found during build"

The build summary reads `0 command(s) from 0 manifest(s)`.

**Causes**:
- File name doesn't end in `.commands.yaml`, `.commands.yml` or `.commands.json` (a plain `commands.yaml` isn't picked up)
- File in `tests/`, `test_data/`, `examples/`, `target/` or a hidden directory (excluded automatically)

**Solution**: Name the file `unilang.commands.yaml` (or `<anything>.commands.yaml`) and keep it out of excluded directories

### Issue: "Unknown command" at runtime

**Causes**:
- The manifest declaring it wasn't discovered (see above)
- The manifest was added to the project root, or is the first in a new directory, and the registry wasn't rebuilt yet

**Solution**:
- Check the manifest is listed in the `unilang_build:` summary (`cargo build -vv`)
- Run `touch build.rs && cargo build` to rebuild

### Issue: Build output not showing

**Causes**:
- Cargo shows a build script's output only with `-vv`
- The build script didn't run: no manifest, `build.rs` or `UNILANG_*` variable changed since the last build
- `UNILANG_QUIET_BUILD` environment variable set

**Solution**: Run `touch build.rs && cargo build -vv`, and remove `UNILANG_QUIET_BUILD` if set

---

## Performance Tips

### Optimize for Production

```bash
# Release build with optimizations
cargo build --release

# Binary at target/release/my-cli
./target/release/my-cli .greet name::Alice
```

**Performance improvements** in release mode:
- ~2x faster parsing
- Smaller binary size
- Link-time optimization (LTO)

### Measure Performance

Use the static examples for benchmarking:

```bash
cargo run --example static_03_performance_comparison
```

Expected results:
- Static registry: ~80-100ns per lookup
- Runtime registry: ~4,000-5,000ns per lookup
- **50x performance difference**

---

## Understanding the Build Process

What happens when you run `cargo build`:

```
1. Cargo reads Cargo.toml
   └→ Sees unilang dependency and unilang_build build-dependency

2. Cargo builds unilang and unilang_build

3. Cargo runs your build.rs
   └→ unilang_build::generate_static_registry()
       ├→ Discovers *.commands.yaml files in your project
       ├→ Parses and checks them at compile-time, by the rules unilang's runtime applies
       ├→ Generates static map code
       ├→ Writes static_commands.rs to your crate's OUT_DIR
       └→ Prints build summary (shown with cargo build -vv)

4. Cargo builds your project
   └→ Your code includes static_commands.rs via include!()
       └→ Static map compiled into your binary

5. Result: Zero runtime overhead
   └→ O(1) command lookup (~80ns)
```

**Key insight**: All YAML processing happens at compile-time, not runtime — no manifest is read or parsed when your program runs. Default features still link a YAML parser, for loading commands at run time; [invariant 006](invariant/006_build_runtime_separation.md) gives the configuration that links none.

---

## Further Reading

- [Full Documentation](https://docs.rs/unilang)
- [CLI Definition Approaches](cli_definition_approaches.md) - 21 ways to define commands
- [Examples](../examples/) - Comprehensive examples
- [Optimization Guide](optimization_guide.md) - Performance tuning
- [Requirements](feature/001_command_registry.md) - Core framework requirements

---

## Summary

**You've learned**:
- ✅ How to create a zero-overhead CLI in 5 minutes
- ✅ What `unilang_build` does from a one-call build.rs (manifest discovery, YAML parsing and checking, static map generation)
- ✅ What you DON'T need to write (220 lines of boilerplate)
- ✅ How to avoid common mistakes (a build.rs generating the registry itself, duplicate deps)
- ✅ How to verify everything works (build output, testing, health check)

**Next**: Build your CLI! Start simple, add features as needed. Unilang scales from 1 command to 1,000+ with the same ~80ns lookup performance.
