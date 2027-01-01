//!
//! # Manifest Discovery Tests
//!
//! ## What This Tests
//!
//! `discover_manifests()` over a tree shaped like a real crate: it returns the command
//! manifests — by name — and nothing else: no CI workflow, `package.json`, docs data, build
//! output, test fixture or example, and nothing under a hidden directory.
//!
//! ## Failure Interpretation
//!
//! - An extra file: `is_manifest_name()` accepts more than `unilang.commands.yaml` and
//!   `*.commands.{yaml,yml,json}`, or a skipped directory is searched again.
//! - A missing manifest: a directory that should be searched is skipped.
#![ cfg( feature = "enabled" ) ]

use unilang_build::{ discover_manifests, is_manifest_name };

/// Only files named as manifests, outside test, example, build-output and hidden directories,
/// are discovered — in sorted order.
#[ test ]
fn only_command_manifests_are_discovered()
{
  let dir = tempfile::tempdir().expect( "a temporary directory" );
  let files =
  [
    "unilang.commands.yaml",
    "cli/tools.commands.json",
    "cli/more.commands.yml",
    ".github/workflows/ci.yml",
    ".hidden/secret.commands.yaml",
    "package.json",
    "docs/doc_graph.yml",
    "target/debug/.fingerprint/x/output.json",
    "target/debug/leftover.commands.json",
    "tests/fixture.commands.yaml",
    "test_data/fixture.commands.yaml",
    "examples/example.commands.yaml",
    "commands.yaml",
  ];
  for file in files
  {
    let path = dir.path().join( file );
    std::fs::create_dir_all( path.parent().expect( "a file path has a parent" ) ).expect( "the fixture tree is writable" );
    std::fs::write( &path, "[]" ).expect( "the fixture tree is writable" );
  }

  let found = discover_manifests( &[ dir.path().to_path_buf() ] ).expect( "the tree is readable" );
  assert_eq!
  (
    found,
    vec!
    [
      dir.path().join( "cli/more.commands.yml" ),
      dir.path().join( "cli/tools.commands.json" ),
      dir.path().join( "unilang.commands.yaml" ),
    ],
  );
}

/// A root is searched even when its own name is one discovery skips below a root.
#[ test ]
fn a_named_root_is_always_searched()
{
  let dir = tempfile::tempdir().expect( "a temporary directory" );
  let root = dir.path().join( "tests" );
  std::fs::create_dir_all( &root ).expect( "the fixture tree is writable" );
  std::fs::write( root.join( "fixture.commands.yaml" ), "[]" ).expect( "the fixture tree is writable" );

  assert_eq!( discover_manifests( std::slice::from_ref( &root ) ).expect( "the root is readable" ), vec![ root.join( "fixture.commands.yaml" ) ] );
}

/// A root that doesn't exist is an error naming it, not an empty registry.
#[ test ]
fn a_missing_root_is_an_error()
{
  let dir = tempfile::tempdir().expect( "a temporary directory" );
  let root = dir.path().join( "absent" );

  let error = discover_manifests( std::slice::from_ref( &root ) ).expect_err( "a missing root must fail" );
  assert_eq!( error.message(), format!( "Discovery path '{}' doesn't exist", root.display() ) );
}

/// Manifest names need a stem before the suffix.
#[ test ]
fn manifest_names_need_a_stem()
{
  assert!( is_manifest_name( "a.commands.yaml" ) );
  assert!( !is_manifest_name( ".commands.yaml" ) );
  assert!( !is_manifest_name( "commands.yaml" ) );
}
