# unilang_build Source Directory

## Responsibility

Source code for the `unilang_build` crate — reading a crate's command manifests at build time and generating its static command registry.

## File Responsibility Table

| File | Responsibility |
|------|---------------|
| `lib.rs` | Crate root and the build-script entry points |
| `build_error.rs` | Why the registry couldn't be generated (`BuildError`) |
| `manifest_file.rs` | Reading one manifest file's commands (`Manifest`) |
| `discovery.rs` | Which files are manifests, and which paths cargo watches |
| `registry_check.rs` | Registration's rules and duplicate names, across manifests |
| `codegen.rs` | Rendering checked manifests as the registry's Rust source |
| `type_hints.rs` | Warnings for string arguments that look typed |
