//! Every workspace crate's declared minimum Rust version holds for its dependencies (BUG-138).

use std::collections::{ HashMap, HashSet };
use std::process::Command;

/// `value[ key ]` as text, as cargo metadata gives ids, names and versions.
fn text< 'a >( value : &'a serde_json::Value, key : &str ) -> &'a str
{
  value[ key ].as_str().unwrap_or_else( || panic!( "cargo metadata gives `{key}` as text: {value}" ) )
}

/// A `rust-version` — `1.88` or `1.88.0` — as numbers that compare in version order.
fn version_numbers( version : &str ) -> [ u64; 3 ]
{
  let mut numbers = [ 0; 3 ];
  for ( number, part ) in numbers.iter_mut().zip( version.split( '.' ) )
  {
    *number = part.parse().unwrap_or_else( | _ | panic!( "a rust-version is dotted numbers, not {version:?}" ) );
  }
  numbers
}

/// Every workspace crate declares a minimum Rust version, and none of its dependencies, on any
/// platform or with any feature, declares a newer one.
///
/// ## Root Cause
///
/// unilang's `rust-version = "1.70"` was written once and never checked. The `^` ranges in
/// `[workspace.dependencies]` let every resolve pick newer releases, which raised the real minimum
/// to 1.88 (`home`, `simd-json`) while the declaration stood still; the other crates declared none.
///
/// ## Why Not Caught
///
/// Every build and test ran on the current stable toolchain, which satisfies every dependency, and
/// nothing compared the declared minimum with the dependencies' own.
///
/// ## Fix Applied
///
/// `[workspace.package]` declares `rust-version = "1.88"` once and every crate inherits it.
/// Clippy's `incompatible_msrv` lint checks the code against it; this test checks the dependencies.
///
/// ## Prevention
///
/// This test reads `cargo metadata` for every platform and feature and names each dependency that
/// declares a newer minimum than a crate depending on it, so a resolve that raises the real
/// minimum fails the suite instead of shipping a false claim. A crate that declares none fails it too.
///
/// ## Pitfall
///
/// A `rust-version` nothing checks is documentation, not a guarantee: with floating dependency
/// ranges and no committed `Cargo.lock`, the real minimum moves with every resolve.
// test_kind: bug_reproducer(BUG-138)
#[ test ]
fn declared_rust_version_covers_every_dependency()
{
  let output = Command::new( env!( "CARGO" ) )
    .args( [ "metadata", "--format-version", "1", "--all-features", "--locked" ] )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .unwrap_or_else( | error | panic!( "can't run cargo: {error}" ) );
  assert!( output.status.success(), "cargo metadata failed:\n{}", String::from_utf8_lossy( &output.stderr ) );
  let metadata : serde_json::Value = serde_json::from_slice( &output.stdout ).expect( "cargo metadata prints JSON" );

  let packages : HashMap< &str, &serde_json::Value > = metadata[ "packages" ].as_array().expect( "cargo metadata lists packages" )
    .iter().map( | package | ( text( package, "id" ), package ) ).collect();
  let nodes : HashMap< &str, &serde_json::Value > = metadata[ "resolve" ][ "nodes" ].as_array().expect( "cargo metadata resolves the graph" )
    .iter().map( | node | ( text( node, "id" ), node ) ).collect();

  let mut compared = 0;
  let mut too_new = Vec::new();
  for member in metadata[ "workspace_members" ].as_array().expect( "cargo metadata lists the workspace's crates" )
  {
    let crate_package = packages[ member.as_str().expect( "a workspace member is a package id" ) ];
    let declared = crate_package[ "rust_version" ].as_str()
      .unwrap_or_else( || panic!( "{} declares no rust-version; inherit the workspace's", text( crate_package, "name" ) ) );

    // What building the crate needs, dependencies' dependencies included; its dev-dependencies
    // build only its own tests
    let mut needed = HashSet::new();
    let mut pending = vec![ text( crate_package, "id" ) ];
    while let Some( id ) = pending.pop()
    {
      for dependency in nodes[ id ][ "deps" ].as_array().expect( "a node lists its dependencies" )
      {
        let dev_only = dependency[ "dep_kinds" ].as_array().expect( "a dependency lists its kinds" ).iter().all( | kind | kind[ "kind" ] == "dev" );
        let dependency_id = text( dependency, "pkg" );
        if !dev_only && needed.insert( dependency_id )
        {
          pending.push( dependency_id );
        }
      }
    }

    for id in needed
    {
      let dependency = packages[ id ];
      if let Some( required ) = dependency[ "rust_version" ].as_str()
      {
        compared += 1;
        if version_numbers( required ) > version_numbers( declared )
        {
          too_new.push( format!(
            "{} {} needs Rust {required}, but {} declares {declared}",
            text( dependency, "name" ), text( dependency, "version" ), text( crate_package, "name" ),
          ));
        }
      }
    }
  }

  assert!( compared > 0, "no dependency declares a rust-version, so nothing was compared" );
  too_new.sort();
  assert!( too_new.is_empty(), "a declared minimum Rust version is older than a dependency's:\n{}", too_new.join( "\n" ) );
}
