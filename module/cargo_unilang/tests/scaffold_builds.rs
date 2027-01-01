//! The projects `.new` creates build and run as generated, for every template.

use assert_fs::prelude::*;
use std::path::Path;
use std::process::{ Command, Output };

/// Runs the scaffolded project at `project` with `arguments`, building it first.
fn cargo_run( project : &Path, arguments : &[ &str ] ) -> Output
{
  Command::new( "cargo" )
    .args( [ "run", "--quiet", "--" ] )
    .args( arguments )
    .current_dir( project )
    // Shared by every project and run, so unilang compiles once
    .env( "CARGO_TARGET_DIR", Path::new( env!( "CARGO_TARGET_TMPDIR" ) ).join( "scaffold_target" ) )
    // unilang_build reads these from whatever environment runs the build
    .env_remove( "UNILANG_STATIC_COMMANDS_PATH" )
    .env_remove( "UNILANG_YAML_DISCOVERY_PATHS" )
    .output()
    .unwrap_or_else( | error | panic!( "can't run cargo: {error}" ) )
}

/// The projects `.new` creates build and run their commands as generated.
///
/// ## Root Cause
///
/// The scaffold was written for a setup unilang never offered a dependent crate: it pinned a
/// literal `unilang = "0.46"` that no release updated, wrote no `build.rs` — trusting unilang's
/// own build script, which runs for unilang and writes to unilang's `OUT_DIR` — named the manifest
/// `commands.yaml`, which discovery doesn't match, and generated a `main.rs` calling
/// `Pipeline::new` with a static registry and `?` on a `CommandResult`.
///
/// ## Why Not Caught
///
/// The tests checked strings in the templates — the pin, a "Do NOT create build.rs" warning —
/// which froze each mistake in place; the one test resolving a scaffolded project's dependencies
/// needs the network and is ignored, and nothing built a scaffolded project.
///
/// ## Fix Applied
///
/// `Cargo.toml` pins `unilang::VERSION` and, as a build-dependency, `unilang_build::VERSION`;
/// `.new` writes a `build.rs` calling `unilang_build::generate_static_registry()` and names the
/// manifest `unilang.commands.yaml`; `main.rs` gives each command its routine with
/// `register_typed` and runs its arguments through `Pipeline::from_static`. The manifests drop
/// `.help`, which every registry has built in, and the full template's prose validation rules,
/// which unilang refuses.
///
/// ## Prevention
///
/// This test scaffolds each template, points the pins at the workspace's crates with
/// `[patch.crates-io]` — which applies only when the pinned versions are theirs — and builds and
/// runs each project's commands, checking what they print and how they exit.
///
/// ## Pitfall
///
/// A scaffolding tool's only meaningful test builds what it scaffolds: string checks on templates
/// pass on projects that don't compile.
// test_kind: bug_reproducer(BUG-133)
#[ test ]
fn scaffolded_projects_build_and_run()
{
  let workspace = Path::new( env!( "CARGO_MANIFEST_DIR" ) ).join( ".." );
  let temp = assert_fs::TempDir::new().unwrap();
  let runs : [ ( &str, &[ &str ], &str ); 5 ] =
  [
    ( "minimal", &[ ".greet", "name::Alice" ], "Hello, Alice!\n" ),
    ( "minimal", &[ ".greet" ], "Hello, World!\n" ),
    ( "full", &[ ".greet", "name::Alice" ], "Hey, Alice!\n" ),
    ( "full", &[ ".greet", "name::Alice", "style::formal" ], "Good day, Alice.\n" ),
    ( "full", &[ ".echo", "message::hi" ], "hi\n" ),
  ];

  for template in [ "minimal", "full" ]
  {
    let name = format!( "scaffold-{template}" );
    assert_cmd::cargo::cargo_bin_cmd!( "cargo_unilang" )
      .arg( ".new" )
      .arg( format!( "project::{name}" ) )
      .arg( format!( "template::{template}" ) )
      .arg( "verbosity::0" )
      .current_dir( &temp )
      .assert()
      .success();

    temp.child( format!( "{name}/Cargo.toml" ) ).write_str( &format!(
      "{}\n# Added by the test: the workspace's crates stand for the published ones the pins name\n\
       [patch.crates-io]\nunilang = {{ path = {:?} }}\nunilang_build = {{ path = {:?} }}\n\n[workspace]\n",
      std::fs::read_to_string( temp.child( format!( "{name}/Cargo.toml" ) ).path() ).expect( "the scaffold has a Cargo.toml" ),
      workspace.join( "unilang" ),
      workspace.join( "unilang_build" ),
    )).unwrap();

    let project = temp.child( &name );
    for ( _, arguments, expected ) in runs.iter().filter( | ( run_template, .. ) | *run_template == template )
    {
      let output = cargo_run( project.path(), arguments );
      assert!
      (
        output.status.success(),
        "the {template} project must build and run {arguments:?}; cargo said:\n{}",
        String::from_utf8_lossy( &output.stderr ),
      );
      assert_eq!( String::from_utf8_lossy( &output.stdout ), *expected, "{template} project, {arguments:?}" );
    }

    // Without a command, the built-in `.help` lists the declared ones
    let listing = cargo_run( project.path(), &[] );
    assert!( listing.status.success(), "{template} project: {}", String::from_utf8_lossy( &listing.stderr ) );
    assert!( String::from_utf8_lossy( &listing.stdout ).contains( ".greet" ), "{template} project lists .greet: {}", String::from_utf8_lossy( &listing.stdout ) );
  }

  // A required argument left out fails the command, and the full template exits 1 saying why
  let missing = cargo_run( temp.child( "scaffold-full" ).path(), &[ ".echo" ] );
  assert_eq!( missing.status.code(), Some( 1 ) );
  assert!( String::from_utf8_lossy( &missing.stderr ).contains( "Error:" ), "{}", String::from_utf8_lossy( &missing.stderr ) );
}
