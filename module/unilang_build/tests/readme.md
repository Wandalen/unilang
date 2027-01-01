# unilang_build Test Suite

Tests of the generator through its public API, and of `generate_static_registry()` in the build script of scratch crates built with cargo. Whether generated registries compile and equal the runtime loader's reading is tested in `unilang`'s `tests/build/`, which has the runtime to compare with.

## File Responsibility Table

| File | Responsibility |
|------|---------------|
| `manifest_errors.rs` | Read and check errors name the file holding the command |
| `discovery.rs` | Only command manifests are discovered, outside skipped directories |
| `build_script.rs` | Scratch-crate builds: reruns on every input, fails on broken manifests |
