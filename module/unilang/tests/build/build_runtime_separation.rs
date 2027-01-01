//! Build-runtime separation invariant tests.
//!
//! Implements IN-1..IN-5 specification cases from
//! `tests/docs/invariant/06_build_runtime_separation.md`.
//!
//! Tests verify that the build-time/runtime separation boundary defined in
//! `docs/invariant/006_build_runtime_separation.md` holds: YAML/JSON parsing
//! crates are absent from the runtime dependency tree, static command data is
//! accessible as compile-time constants, and the name rule `unilang_build` applies
//! (`unilang_types::validate_command_name_core`) is the one the runtime runs.
//!
//! ## Coverage
//!
//! - IN-1: `serde_yaml_ng` absent from runtime dep tree (`--no-default-features --features enabled,static_registry`)
//! - IN-2: `StaticCommandDefinition` fields accessible as compile-time constants (no parsing call)
//! - IN-3: `validate_command_name_core` produces correct results at runtime (shared logic identity)
//! - IN-4: `serde_json` absent from runtime dep tree (`--no-default-features --features enabled,static_registry`)
//! - IN-5: Real `OUT_DIR/static_commands.rs` codegen output (from crate-root `unilang.commands.yaml`)
//!   structurally matches the source YAML manifest
//!
//! ## Approach
//!
//! IN-1 and IN-4 run `cargo tree` as a subprocess with `--no-default-features --features
//! enabled,static_registry --edges=normal` — the configuration invariant 006 names, a static
//! registry without run-time loading — and inspect **stdout content**. `cargo tree` exits 0
//! whether or not a given package is in the tree, so the exit code only proves the tree was
//! resolved (an unknown feature fails it, which would otherwise leave an empty tree that passes);
//! the absence of the package name from stdout is the signal.
//!
//! IN-2 constructs a `StaticCommandDefinition` as a compile-time `const` and reads its fields.
//! No YAML parsing is performed; the `const` construction would fail at compile time if the type
//! were not eligible, confirming zero-cost runtime-only access.
//!
//! IN-3 calls `validate_command_name_core` via the runtime module path, a re-export of the
//! `unilang_types` function `unilang_build` applies to every manifest it reads. Correct runtime
//! results are the build's results too: one function linked into both, not two copies.
//!
//! IN-5 differs from IN-2 in kind: instead of hand-constructing a synthetic `const`, it
//! `include!()`s the ACTUAL file the real build script wrote to `OUT_DIR` for this crate's own
//! `cargo build` (the same mechanism `examples/00_minimal.rs` uses), then asserts the resulting
//! `StaticCommandMap` structurally matches the known contents of the crate-root
//! `unilang.commands.yaml` manifest — proving the real codegen pipeline, not a stand-in, is valid
//! and parsing-free at runtime.

/// unilang's runtime dependency tree in the configuration invariant 006 names:
/// `default-features = false`, features `enabled` and `static_registry`. `--edges=normal` leaves
/// out build-dependencies — `unilang_build` and the parsers it reads manifests with — so only
/// what reaches the binary is listed. Fails unless `cargo tree` resolved the tree, rooted at
/// unilang, so a failed command can't pass as a tree without the package.
//
// Fix(BUG-131): IN-1 and IN-4 read the tree under the features invariant 006 names.
// Root cause: they ran under `--features enabled` alone, a configuration without the static registry the invariant governs, so they passed whatever that configuration linked.
// Pitfall: A test of a guarantee passes vacuously outside the configuration the guarantee governs; take the test's features from the invariant's own scope.
fn runtime_dependency_tree() -> String
{
  let output = std::process::Command::new( env!( "CARGO" ) )
    .args( [ "tree", "-p", "unilang", "--no-default-features", "--features", "enabled,static_registry", "--edges=normal" ] )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute cargo tree" );
  assert!( output.status.success(), "cargo tree failed:\n{}", String::from_utf8_lossy( &output.stderr ) );
  let tree = String::from_utf8_lossy( &output.stdout ).into_owned();
  assert!( tree.starts_with( "unilang v" ), "cargo tree lists unilang at its root:\n{tree}" );
  tree
}

/// IN-1: `serde_yaml_ng` is absent from the runtime dependency tree.
///
/// Reads `runtime_dependency_tree()`. `yaml_parser`, which loads manifests at run time and
/// which the `approach_*` features and the default enable, is not active.
// test_kind: in_spec(IN-1)  [invariant/06_build_runtime_separation]
#[ test ]
fn test_in1_runtime_deps_exclude_serde_yaml_ng()
{
  let tree = runtime_dependency_tree();

  assert!(
    !tree.contains( "serde_yaml_ng" ),
    "IN-1 violation: serde_yaml_ng must not appear in the runtime dependency tree \
     (cargo tree --no-default-features --features enabled,static_registry --edges=normal).\n\
     serde_yaml_ng is a build-only dep — it must not leak into the runtime binary.\n\
     cargo tree stdout:\n{}",
    tree
  );
}

/// IN-2: `StaticCommandDefinition` fields are accessible as compile-time constants.
///
/// Constructs a `StaticCommandDefinition` as a `const` value — only possible because
/// the type is fully `const`-eligible (uses `&'static str` and `bool`, no heap types).
/// Reads fields directly with no YAML parsing call in between. This confirms that
/// runtime code accessing the static registry incurs zero parsing overhead; the source
/// `unilang_build` generates during `cargo build` is made of such constants.
// test_kind: in_spec(IN-2)  [invariant/06_build_runtime_separation]
#[ cfg( feature = "static_registry" ) ]
#[ test ]
#[ allow( clippy::assertions_on_constants ) ] // IN-2: asserts const-derived defaults — vacuousness is intentional
fn test_in2_static_data_accessible_without_parsing()
{
  use unilang::static_data::{ StaticCommandDefinition, StaticKind, StaticOutputSchema };

  // `const` construction: would fail at compile time if any parse call were required
  const CMD : StaticCommandDefinition = StaticCommandDefinition::new(
    ".greet",
    "",
    "Greets the user",
    StaticOutputSchema::new( StaticKind::String ),
  );

  // Copy to runtime binding — `const` above proves const-eligibility; assertions verify defaults.
  let cmd = CMD;

  // Read fields directly — no parsing function is invoked
  assert_eq!( cmd.name,             ".greet",            "name must equal the compile-time literal" );
  assert_eq!( cmd.description,      "Greets the user",   "description must equal the compile-time literal" );
  assert_eq!( cmd.namespace,        "",                  "namespace must equal the compile-time literal" );
  assert_eq!( cmd.version,          "1.0.0",             "version default must be 1.0.0" );
  assert!( cmd.auto_help_enabled,                        "auto_help_enabled default must be true" );
  assert!( cmd.arguments.is_empty(),                     "arguments default must be empty slice" );
}

/// IN-3: `validate_command_name_core` produces correct and identical results at runtime.
///
/// Calls the shared validation function via the runtime module path
/// (`unilang::validation_core::validate_command_name_core`), which re-exports
/// `unilang_types::validate_command_name_core` — the function `unilang_build` applies to every
/// manifest it reads. `unilang_types` depends on `serde` alone, so correct results here confirm
/// the build's rule runs at runtime without linking any build-only dependency.
// test_kind: in_spec(IN-3)  [invariant/06_build_runtime_separation]
#[ test ]
fn test_in3_validation_core_identity()
{
  use unilang::validation_core::validate_command_name_core;

  // Valid: dot-prefixed name is accepted
  let valid_result = validate_command_name_core( ".cmd" );
  assert!(
    valid_result.is_ok(),
    "IN-3 violation: validate_command_name_core must accept '.cmd'; got: {:?}",
    valid_result
  );

  // Invalid: no dot prefix is rejected
  let invalid_result = validate_command_name_core( "nodot" );
  assert!(
    invalid_result.is_err(),
    "IN-3 violation: validate_command_name_core must reject 'nodot' (missing dot prefix)"
  );

  // Error message must reference the offending name — matches build-time error format
  let err_msg = invalid_result.unwrap_err();
  assert!(
    err_msg.contains( "nodot" ),
    "IN-3 violation: error message must reference the invalid input 'nodot'; got: {}",
    err_msg
  );
}

/// IN-4: `serde_json` is absent from the runtime dependency tree.
///
/// Reads `runtime_dependency_tree()`, as IN-1 does. JSON command manifests are read at build
/// time by `unilang_build`, a build-dependency, so `serde_json` must not appear in the runtime
/// binary of a static registry; it enters with `json_parser`, for loading manifests at run time.
// test_kind: in_spec(IN-4)  [invariant/06_build_runtime_separation]
#[ test ]
fn test_in4_runtime_deps_exclude_serde_json()
{
  let tree = runtime_dependency_tree();

  assert!(
    !tree.contains( "serde_json" ),
    "IN-4 violation: serde_json must not appear in the runtime dependency tree \
     (cargo tree --no-default-features --features enabled,static_registry --edges=normal).\n\
     JSON parsing is a build-only operation — it must not be linked into the runtime binary.\n\
     cargo tree stdout:\n{}",
    tree
  );
}

/// IN-5: Build-time codegen produces valid static data from a real YAML manifest.
///
/// Unlike IN-2 (which constructs a synthetic `StaticCommandDefinition` by hand), this test
/// `include!()`s the ACTUAL `OUT_DIR/static_commands.rs` file `unilang_build` generates during
/// this crate's own `cargo build` — the same mechanism used by `examples/00_minimal.rs`.
/// `build/main.rs` names the crate-root `unilang.commands.yaml` manifest
/// (`generate_static_registry_from`) rather than discovering manifests, so no other YAML file
/// contributes, and the generator emits one `StaticCommandDefinition` const per command plus a
/// PHF-backed `pub static STATIC_COMMANDS: StaticCommandMap`.
///
/// The `include!()` is scoped inside a private module so its generated top-level items
/// (`STATIC_COMMANDS`, `CMD_0`..`CMD_N`, `STATIC_COMMANDS_PHF`) cannot collide with the
/// hand-built `CMD` const from `test_in2_static_data_accessible_without_parsing`.
///
/// This confirms the generated static data structurally matches the source manifest
/// (command count, names, namespace, argument count) and is readable via `StaticCommandMap`
/// methods (`len()`, `get()`) with zero runtime parsing calls involved.
///
/// Isolates the real build-time-generated `OUT_DIR/static_commands.rs` `include!()` so its
/// top-level generated consts (`STATIC_COMMANDS`, `CMD_0`..`CMD_N`) do not collide with the
/// hand-constructed `CMD` const used by `test_in2_static_data_accessible_without_parsing`.
///
/// No local `use unilang::static_data::StaticCommandMap;` is added here — the generated
/// file already brings `StaticCommandMap` into scope itself (its own top-level
/// `use ::unilang::static_data::{ … }` names it), matching the pattern in `examples/00_minimal.rs`.
/// Duplicating the import here collides with the generated one (E0252).
// Fix(issue-006): item had both inner (//!) and outer (///) doc attributes on the same
// `mod` item, tripping clippy::mixed_attributes_style.
// Root cause: a module-internals note (import-collision rationale) was written as an
// inner //! block split from the outer /// block documenting the same item's purpose.
// Pitfall: clippy treats doc comments as attributes — splitting one item's docs across
// outer (before) and inner (after the opening brace) forms is flagged even when each
// block is individually well-formed; keep one item's documentation in one contiguous block.
// test_kind: in_spec(IN-5)  [invariant/06_build_runtime_separation]
#[ cfg( feature = "static_registry" ) ]
mod in5_real_codegen_fixture
{
  // Real build-time codegen output — NOT a hand-constructed stand-in. Generated by
  // `unilang_build::generate_static_registry_from()`, which `build/main.rs` calls with the
  // crate-root `unilang.commands.yaml` manifest during this crate's own `cargo build` (same
  // mechanism as `examples/00_minimal.rs`).
  include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );

  /// Exposes the `include!()`d `STATIC_COMMANDS` to the enclosing test function.
  pub fn static_commands() -> &'static StaticCommandMap
  {
    &STATIC_COMMANDS
  }
}

#[ cfg( feature = "static_registry" ) ]
#[ test ]
fn test_in5_real_codegen_matches_yaml_manifest()
{
  let commands = in5_real_codegen_fixture::static_commands();

  // `unilang.commands.yaml` (crate root) defines exactly 6 commands: .version, .help,
  // .system.status, .system.info, .performance.stats, .test.search. The build script names
  // this manifest rather than discovering manifests, so it is the only one read.
  assert_eq!(
    commands.len(),
    6,
    "IN-5 violation: real build-time codegen from unilang.commands.yaml must produce exactly \
     6 commands (.version, .help, .system.status, .system.info, .performance.stats, \
     .test.search); got {}",
    commands.len()
  );

  // Structural match: top-level command with no namespace, dot-prefixed name.
  let version_cmd = commands.get( ".version" )
    .expect( "IN-5 violation: '.version' from unilang.commands.yaml must be present in real codegen output" );
  assert_eq!( version_cmd.name, ".version", "IN-5: .version name must match YAML source" );
  assert_eq!( version_cmd.namespace, "", "IN-5: .version namespace must match YAML source (empty)" );
  assert_eq!(
    version_cmd.description, "Show version information",
    "IN-5: .version description must match YAML source verbatim"
  );

  // Structural match: namespaced command (namespace: ".system").
  let status_cmd = commands.get( ".system.status" )
    .expect( "IN-5 violation: '.system.status' from unilang.commands.yaml must be present in real codegen output" );
  assert_eq!( status_cmd.namespace, ".system", "IN-5: .system.status namespace must match YAML source" );
  assert_eq!(
    status_cmd.description, "Show system status",
    "IN-5: .system.status description must match YAML source verbatim"
  );

  // Structural match: command with arguments (namespace: ".test", 2 arguments in YAML).
  let search_cmd = commands.get( ".test.search" )
    .expect( "IN-5 violation: '.test.search' from unilang.commands.yaml must be present in real codegen output" );
  assert_eq!( search_cmd.namespace, ".test", "IN-5: .test.search namespace must match YAML source" );
  assert_eq!(
    search_cmd.arguments.len(), 2,
    "IN-5 violation: .test.search must have exactly 2 arguments (query, title) as defined in \
     unilang.commands.yaml; got {}",
    search_cmd.arguments.len()
  );
  assert_eq!( search_cmd.arguments[ 0 ].name, "query", "IN-5: first argument name must match YAML source" );
  assert!(
    !search_cmd.arguments[ 0 ].attributes.optional,
    "IN-5: 'query' argument must be required (optional: false) per YAML source"
  );
  assert_eq!( search_cmd.arguments[ 1 ].name, "title", "IN-5: second argument name must match YAML source" );
  assert!(
    search_cmd.arguments[ 1 ].attributes.optional,
    "IN-5: 'title' argument must be optional (optional: true) per YAML source"
  );

  // Non-existent command absent — confirms the map is not vacuously accepting everything.
  assert!(
    commands.get( ".nonexistent_command_not_in_yaml" ).is_none(),
    "IN-5 violation: a command absent from unilang.commands.yaml must not appear in real codegen output"
  );
}
