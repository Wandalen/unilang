# Build Script

The `unilang` crate's build script. It generates the static command registry unilang's own examples and tests include, by calling `unilang_build` — the code generator every crate with command manifests calls from its own `build.rs` (`module/unilang_build/`).

## Files

| File | Responsibility |
|------|----------------|
| `main.rs` | Calls `unilang_build`, or writes a stand-in without `static_registry` |
