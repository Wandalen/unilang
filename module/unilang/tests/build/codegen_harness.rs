//! Runs `unilang_build` — the generator every crate's build script calls, unilang's own
//! included — on manifests from `tests/test_data/build_time/`, so build-time tests exercise the
//! real code path.

use std::path::{ Path, PathBuf };

/// The fixture `relative` under `tests/test_data/build_time/`.
pub fn fixture( relative : &str ) -> PathBuf
{
  Path::new( env!( "CARGO_MANIFEST_DIR" ) ).join( "tests/test_data/build_time" ).join( relative )
}

/// The registry source `unilang_build` generates from the manifest at `path`, or why it can't.
pub fn build( path : &Path ) -> Result< String, unilang_build::BuildError >
{
  unilang_build::read_manifest( path ).and_then( | manifest | unilang_build::registry_source( &[ manifest ] ) )
}

/// The registry source generated from the fixture `relative`, which must build.
pub fn generated_source( relative : &str ) -> String
{
  build( &fixture( relative ) ).unwrap_or_else( | error | panic!( "{relative} must build, but: {error}" ) )
}

/// The message the build fails with on the fixture `relative`, which must fail.
pub fn build_failure( relative : &str ) -> String
{
  match build( &fixture( relative ) )
  {
    Ok( _ ) => panic!( "{relative} must fail the build, but it generated a registry" ),
    Err( error ) => error.message().to_string(),
  }
}
