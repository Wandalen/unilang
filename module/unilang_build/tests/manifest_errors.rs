//!
//! # Manifest Error Tests
//!
//! ## What This Tests
//!
//! Every error reading or checking manifests names the file it comes from: a manifest that
//! can't be read or parsed, a command a definition rule rejects — in whichever of several
//! manifests it sits — and a name defined twice, which names both files.
//!
//! ## Failure Interpretation
//!
//! - A message without the expected file: `read_manifest()` or `check_manifests()` stopped
//!   prefixing the path, or the merge lost which file a command came from.
//! - A manifest that reads or generates when it must not: the rule in question stopped running.
#![ cfg( feature = "enabled" ) ]

use std::path::Path;
use unilang_build::{ read_manifest, registry_source, Manifest };

fn write( path : &Path, content : &str )
{
  std::fs::create_dir_all( path.parent().expect( "a file path has a parent" ) ).unwrap_or_else( | error | panic!( "can't create {}: {error}", path.display() ) );
  std::fs::write( path, content ).unwrap_or_else( | error | panic!( "can't write {}: {error}", path.display() ) );
}

/// A manifest that isn't valid YAML fails, naming the file and where parsing stopped.
#[ test ]
fn unparseable_manifest_names_the_file()
{
  let dir = tempfile::tempdir().expect( "a temporary directory" );
  let path = dir.path().join( "broken.commands.yaml" );
  write( &path, "- name: .x\n  description: [unclosed\n" );

  let error = read_manifest( &path ).expect_err( "invalid YAML must not read" );
  assert!( error.message().starts_with( &format!( "In file '{}': ", path.display() ) ), "{error}" );
  assert!( error.message().contains( "line" ), "the message must say where parsing stopped: {error}" );
}

/// A manifest that can't be read fails, naming the file.
#[ test ]
fn unreadable_manifest_names_the_file()
{
  let dir = tempfile::tempdir().expect( "a temporary directory" );
  let path = dir.path().join( "absent.commands.yaml" );

  let error = read_manifest( &path ).expect_err( "a missing file must not read" );
  assert!( error.message().starts_with( &format!( "In file '{}': can't read it", path.display() ) ), "{error}" );
}

/// JSON manifests read like YAML ones; other extensions are refused, naming the file.
#[ test ]
fn manifest_format_follows_the_extension()
{
  let dir = tempfile::tempdir().expect( "a temporary directory" );
  let json = dir.path().join( "tools.commands.json" );
  write( &json, r#"[ { "name": ".lint", "description": "Lints", "output_schema": { "kind": "String" } } ]"# );
  let manifest = read_manifest( &json ).expect( "a JSON manifest reads" );
  assert_eq!( manifest.commands[ 0 ].full_name(), ".lint" );

  let toml = dir.path().join( "tools.toml" );
  write( &toml, "" );
  let error = read_manifest( &toml ).expect_err( "a .toml file isn't a manifest" );
  assert!( error.message().starts_with( &format!( "In file '{}': ", toml.display() ) ), "{error}" );
}

/// Each error names the manifest holding the command, among several — both, for a duplicate.
///
/// ## Root Cause
///
/// Commands from every discovered manifest were merged into one list before checking, and
/// every diagnostic named `unilang.commands.yaml`, whichever file the command came from.
///
/// ## Why Not Caught
///
/// Every build-time fixture was a single file, so the hardcoded name was always right.
///
/// ## Fix Applied
///
/// `read_manifest()` prefixes its errors with the file, and `registry_source()` takes
/// `Manifest`s — commands with their path — so `check_manifests()` names the file holding the
/// command it rejects, and both files for a name defined twice.
///
/// ## Prevention
///
/// This test puts the rejected command in a second manifest, in a subdirectory, behind a valid
/// one, and asserts the message names that file; and defines one name in two files.
///
/// ## Pitfall
///
/// When merging inputs from several files, keep each item's origin until the last diagnostic
/// is written — a merged list can't explain itself.
// test_kind: bug_reproducer(BUG-129)
#[ test ]
fn errors_name_the_manifest_holding_the_command()
{
  let dir = tempfile::tempdir().expect( "a temporary directory" );
  let good = dir.path().join( "unilang.commands.yaml" );
  write( &good, "- { name: .good, description: d, output_schema: { kind: String } }\n" );
  let good = read_manifest( &good ).expect( "the valid manifest reads" );

  // Rejected while reading
  let empty_version = dir.path().join( "extra/versions.commands.yaml" );
  write( &empty_version, "- { name: .lint, description: d, version: '', output_schema: { kind: String } }\n" );
  let error = read_manifest( &empty_version ).expect_err( "an empty version must not read" );
  assert!( error.message().starts_with( &format!( "In file '{}': ", empty_version.display() ) ), "{error}" );
  assert!( error.message().contains( "'.lint'" ), "the message must name the command: {error}" );

  // Rejected by a definition rule, behind a valid manifest
  let tools = dir.path().join( "extra/tools.commands.yaml" );
  write( &tools, "- { name: .lint, description: d, output_schema: { kind: String }, arguments: [ { name: help, kind: String } ] }\n" );
  let tools = read_manifest( &tools ).expect( "the rule runs after reading" );
  let error = registry_source( &[ good.clone(), tools.clone() ] ).expect_err( "an argument named help must not build" );
  assert!( error.message().starts_with( &format!( "In file '{}': Command '.lint' declares an argument named 'help'", tools.path.display() ) ), "{error}" );

  // Defined twice
  let again = Manifest { path : dir.path().join( "again.commands.yaml" ), commands : good.commands.clone() };
  let error = registry_source( &[ good.clone(), again.clone() ] ).expect_err( "a name defined twice must not build" );
  assert_eq!
  (
    error.message(),
    format!
    (
      "Command '.good' is defined twice: command 1 in file '{}' and command 1 in file '{}'. Every command needs its own name.",
      good.path.display(),
      again.path.display(),
    ),
  );
}
