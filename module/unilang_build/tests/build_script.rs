//!
//! # Build Script Tests
//!
//! ## What This Tests
//!
//! `generate_static_registry()` in the build script of a scratch crate, built with cargo: the
//! registry follows every edit of a manifest and every change of the variables choosing it, a
//! manifest that can't be parsed fails the build naming it, and a build with nothing changed
//! doesn't run the build script again.
//!
//! The scratch crates depend only on `unilang_build`; the registry is read back from the
//! crate's `OUT_DIR`, which cargo reports with `--message-format json`.
//!
//! ## Failure Interpretation
//!
//! - A registry that didn't change: an input isn't declared with `cargo:rerun-if-*`.
//! - A build that succeeded on a broken manifest: an error is reported without failing.
//! - The build script running on a second build: a watched path changes on every build —
//!   usually a directory holding the build output.
#![ cfg( feature = "enabled" ) ]

use std::path::{ Path, PathBuf };
use std::process::{ Command, Output };

/// A scratch crate named `name` under the test's scratch directory, whose build script calls
/// `generate_static_registry()`, with `files` written into it.
fn scratch_crate( name : &str, files : &[ ( &str, &str ) ] ) -> PathBuf
{
  let dir = Path::new( env!( "CARGO_TARGET_TMPDIR" ) ).join( name );
  let _ = std::fs::remove_dir_all( &dir );
  write( &dir.join( "Cargo.toml" ), &format!(
    "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n\
     [build-dependencies]\nunilang_build = {{ path = {:?} }}\n\n\
     # Not part of the enclosing workspace: this crate stands for a user's crate.\n[workspace]\n",
    env!( "CARGO_MANIFEST_DIR" ),
  ));
  write( &dir.join( "build.rs" ), "fn main()\n{\n  unilang_build::generate_static_registry().unwrap();\n}\n" );
  write( &dir.join( "src/main.rs" ), "fn main() {}\n" );
  for ( file, content ) in files
  {
    write( &dir.join( file ), content );
  }
  dir
}

fn write( path : &Path, content : &str )
{
  std::fs::create_dir_all( path.parent().expect( "a file path has a parent" ) ).unwrap_or_else( | error | panic!( "can't create {}: {error}", path.display() ) );
  std::fs::write( path, content ).unwrap_or_else( | error | panic!( "can't write {}: {error}", path.display() ) );
}

/// `cargo build` of the crate at `dir` into `target`, with `variables` set and every other
/// variable `unilang_build` reads unset; `extra` adds cargo arguments.
fn cargo_build( dir : &Path, target : &Path, variables : &[ ( &str, &str ) ], extra : &[ &str ] ) -> Output
{
  let mut command = Command::new( "cargo" );
  command.arg( "build" ).args( extra ).current_dir( dir ).env( "CARGO_TARGET_DIR", target );
  for variable in [ unilang_build::STATIC_COMMANDS_PATH, unilang_build::DISCOVERY_PATHS ]
  {
    command.env_remove( variable );
  }
  command.envs( variables.iter().copied() );
  command.output().unwrap_or_else( | error | panic!( "can't run cargo: {error}" ) )
}

/// The full names in the registry the crate `name` at `dir` generated, in map order, after a
/// successful build with `variables`.
fn registry_names( dir : &Path, name : &str, target : &Path, variables : &[ ( &str, &str ) ] ) -> Vec< String >
{
  let output = cargo_build( dir, target, variables, &[ "--message-format", "json" ] );
  assert!( output.status.success(), "the build must succeed; cargo said:\n{}", String::from_utf8_lossy( &output.stderr ) );
  let stdout = String::from_utf8_lossy( &output.stdout );
  let out_dir = stdout.lines()
    .filter_map( | line | serde_json::from_str::< serde_json::Value >( line ).ok() )
    .find( | message | message[ "reason" ] == "build-script-executed" && message[ "package_id" ].as_str().is_some_and( | id | id.contains( name ) ) )
    .and_then( | message | message[ "out_dir" ].as_str().map( PathBuf::from ) )
    .unwrap_or_else( || panic!( "cargo reported no build script run for {name}:\n{stdout}" ) );
  let source = std::fs::read_to_string( out_dir.join( "static_commands.rs" ) ).expect( "the build script wrote the registry" );
  source.lines()
    .filter_map( | line | line.trim_start().strip_prefix( '"' )?.split_once( "\" => &CMD_" ).map( | ( name, _ ) | name.to_string() ) )
    .collect()
}

/// The registry follows edits of the manifest a variable names, and changes of the variable.
///
/// ## Root Cause
///
/// The build script declared only `build/main.rs` and `unilang.commands.yaml` as inputs, and
/// declaring any input makes cargo rerun the script on the declared ones alone: editing the
/// manifest `UNILANG_STATIC_COMMANDS_PATH` names, or changing that variable or
/// `UNILANG_YAML_DISCOVERY_PATHS`, left the old registry in place.
///
/// ## Why Not Caught
///
/// Build-time tests called the codegen directly, never cargo; nothing built a crate twice.
///
/// ## Fix Applied
///
/// `generate_static_registry()` declares every variable it reads with
/// `cargo:rerun-if-env-changed`, and the manifest a variable names — or each discovered one,
/// and the directories holding them — with `cargo:rerun-if-changed`.
///
/// ## Prevention
///
/// This test builds a scratch crate after each change — manifest edited, variable switched —
/// and reads the generated registry back.
///
/// ## Pitfall
///
/// Every input a build script reads, file or environment variable, must be declared: declaring
/// any one switches cargo from "always rerun" to "rerun only on the declared inputs".
// test_kind: bug_reproducer(BUG-124)
#[ test ]
fn edits_and_variables_regenerate_the_registry()
{
  let name = "registry_follows_inputs";
  let dir = scratch_crate( name, &
  [
    ( "a.yaml", "- { name: .first, description: d, output_schema: { kind: String } }\n" ),
    ( "b.yaml", "- { name: .second, description: d, output_schema: { kind: String } }\n" ),
  ]);
  let target = Path::new( env!( "CARGO_TARGET_TMPDIR" ) ).join( "scratch_target" );

  assert_eq!( registry_names( &dir, name, &target, &[ ( "UNILANG_STATIC_COMMANDS_PATH", "a.yaml" ) ] ), vec![ ".first" ] );
  write( &dir.join( "a.yaml" ), "- { name: .edited, description: d, output_schema: { kind: String } }\n" );
  assert_eq!( registry_names( &dir, name, &target, &[ ( "UNILANG_STATIC_COMMANDS_PATH", "a.yaml" ) ] ), vec![ ".edited" ] );
  assert_eq!( registry_names( &dir, name, &target, &[ ( "UNILANG_STATIC_COMMANDS_PATH", "b.yaml" ) ] ), vec![ ".second" ] );
  write( &dir.join( "cli/tools.commands.yaml" ), "- { name: .found, description: d, output_schema: { kind: String } }\n" );
  assert_eq!( registry_names( &dir, name, &target, &[ ( "UNILANG_YAML_DISCOVERY_PATHS", "cli" ) ] ), vec![ ".found" ] );
}

/// A manifest that can't be parsed fails the build, naming the file — in both modes.
///
/// ## Root Cause
///
/// The build script printed each manifest's load error with `eprintln!` and skipped the file,
/// so the build succeeded without its commands and the message stayed in cargo's captured
/// build-script output, which a successful build never shows.
///
/// ## Why Not Caught
///
/// No test built a crate with a broken manifest; the codegen tests only fed it valid ones.
///
/// ## Fix Applied
///
/// `generate_static_registry()` returns a `BuildError` naming the file for any manifest it
/// can't read or parse, and the build script's `unwrap()` fails the build with it.
///
/// ## Prevention
///
/// This test builds a scratch crate holding a manifest with a YAML syntax error, found by
/// discovery and named by the variable, and asserts the build fails with the file's name.
///
/// ## Pitfall
///
/// A build script's stderr is invisible on success; anything the user must see has to fail the
/// build.
// test_kind: bug_reproducer(BUG-125)
#[ test ]
fn an_unparseable_manifest_fails_the_build()
{
  let name = "broken_manifest_fails";
  let broken = "- name: .broken\n  arguments: [ { name: a, kind: String }\n";
  let dir = scratch_crate( name, &[ ( "manifests/broken.commands.yaml", broken ) ] );
  let target = Path::new( env!( "CARGO_TARGET_TMPDIR" ) ).join( "scratch_target" );

  for variables in [ &[][ .. ], &[ ( "UNILANG_STATIC_COMMANDS_PATH", "manifests/broken.commands.yaml" ) ][ .. ] ]
  {
    let output = cargo_build( &dir, &target, variables, &[] );
    let stderr = String::from_utf8_lossy( &output.stderr );
    assert!( !output.status.success(), "a broken manifest must fail the build ({variables:?}); cargo said:\n{stderr}" );
    assert!( stderr.contains( "broken.commands.yaml" ) && stderr.contains( "line" ), "the failure must name the file and the line ({variables:?}):\n{stderr}" );
  }
}

/// A second build with nothing changed doesn't run the build script, though the crate root —
/// a discovery root — holds the build output.
///
/// ## Root Cause
///
/// Discovery parsed every `.yaml`, `.yml` and `.json` file under its root — CI workflows,
/// `package.json`, cargo's own JSON in `target/` — and declared the root itself with
/// `cargo:rerun-if-changed`. The build writes into `target/` under that root, so every build
/// changed a watched path and ran the script, and everything depending on it, again.
///
/// ## Why Not Caught
///
/// No test built a crate twice, or looked at what discovery read.
///
/// ## Fix Applied
///
/// Discovery reads only files named as manifests (`is_manifest_name()`) and skips `target`,
/// test, example and hidden directories; no directory holding `OUT_DIR` is watched.
///
/// ## Prevention
///
/// This test builds a scratch crate whose target directory is inside it, as cargo's default
/// is, twice, and asserts cargo doesn't run its build script the second time.
///
/// ## Pitfall
///
/// Never declare a directory holding your own build output as a `rerun-if-changed` input — the
/// build then invalidates itself.
// test_kind: bug_reproducer(BUG-126)
#[ test ]
fn a_second_build_runs_nothing()
{
  let name = "second_build_is_fresh";
  let dir = scratch_crate( name, &
  [
    ( "unilang.commands.yaml", "- { name: .greet, description: d, output_schema: { kind: String } }\n" ),
    ( ".github/workflows/ci.yml", "on: push\n" ),
    ( "package.json", "{}\n" ),
  ]);
  let target = dir.join( "target" );
  let runs_build_script = | stderr : &str | stderr.lines().any( | line | line.contains( "Running" ) && line.contains( "build-script-build" ) );

  let first = cargo_build( &dir, &target, &[], &[ "-v" ] );
  let stderr = String::from_utf8_lossy( &first.stderr );
  assert!( first.status.success(), "the first build must succeed; cargo said:\n{stderr}" );
  assert!( runs_build_script( &stderr ), "the first build must show the build script running, or a rerun couldn't be seen:\n{stderr}" );
  let second = cargo_build( &dir, &target, &[], &[ "-v" ] );
  let stderr = String::from_utf8_lossy( &second.stderr );
  assert!( second.status.success(), "the second build must succeed; cargo said:\n{stderr}" );
  assert!( !runs_build_script( &stderr ), "nothing changed, so the build script must not run again:\n{stderr}" );
}
