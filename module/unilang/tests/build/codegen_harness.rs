//! Runs the build script's own codegen on manifests from `tests/test_data/build_time/`.
//!
//! `tests/build.rs` compiles `build/codegen.rs` in unchanged, so build-time tests exercise
//! the real code path rather than a copy of its rules.

// BUG-122 task/unilang/bug/122_build_and_runtime_disagree_on_manifests.md — add a build/runtime parity helper over shared manifest fixtures
// BUG-123 task/unilang/bug/123_build_script_rewrites_unrepresentable_argument_data.md — add a codegen round-trip check for every kind, rule form and typed default
// BUG-125 task/unilang/bug/125_build_script_hides_manifest_load_errors.md — add load-failure cases: unparseable, unreadable, JSON without json_parser
// BUG-129 task/unilang/bug/129_build_errors_name_wrong_manifest_file.md — assert build errors name the manifest that holds the bad command

use std::panic::{ self, AssertUnwindSafe };
use std::path::{ Path, PathBuf };

/// Parses a manifest from `tests/test_data/build_time/` the way the build script does.
pub fn manifest( relative : &str ) -> Vec< serde_yaml_ng::Value >
{
  let path = Path::new( env!( "CARGO_MANIFEST_DIR" ) ).join( "tests/test_data/build_time" ).join( relative );
  let content = std::fs::read_to_string( &path ).unwrap_or_else( | error | panic!( "can't read {}: {error}", path.display() ) );
  serde_yaml_ng::from_str( &content ).unwrap_or_else( | error | panic!( "{} isn't valid YAML: {error}", path.display() ) )
}

/// Where the source generated from `relative` is written; one file per manifest, so tests
/// running in parallel never share one.
pub fn destination( relative : &str ) -> PathBuf
{
  Path::new( env!( "CARGO_TARGET_TMPDIR" ) ).join( format!( "build_time_{}.rs", relative.replace( [ '/', '.' ], "_" ) ) )
}

/// Runs the build script's codegen on `relative` and returns the message it panics with.
pub fn build_failure( relative : &str ) -> String
{
  let commands = manifest( relative );
  let dest = destination( relative );
  // Nothing touched by the panicking call is used afterwards, only its message.
  match panic::catch_unwind( AssertUnwindSafe( || crate::codegen::generate_static_commands( &dest, &commands ) ) )
  {
    Ok( () ) => panic!( "{relative} must fail the build, but it generated {}", dest.display() ),
    Err( payload ) => payload.downcast_ref::< String >().cloned()
      .or_else( || payload.downcast_ref::< &str >().map( | message | ( *message ).to_string() ) )
      .unwrap_or_default(),
  }
}
