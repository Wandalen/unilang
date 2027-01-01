//!
//! # Downstream Static Registry Test
//!
//! ## What This Tests
//!
//! The readme's Minimal Example, in a crate of its own. Its manifest, `build.rs` and
//! `src/main.rs` are read out of `readme.md` — not copied — into a scratch crate that depends on
//! this `unilang` (default features, as the readme's installation section has it) and on
//! `unilang_build` by path; the crate is built and run, and must print the greeting.
//!
//! ## Why This Matters
//!
//! unilang's own examples include the registry unilang's build script generates, so they
//! compile whatever a user's crate can do. Only a separate crate shows what users get.
//!
//! ## Failure Interpretation
//!
//! - A panic quoting cargo errors: the readme's snippets no longer build in a user's crate —
//!   read the quoted files.
//! - A snippet not found: the Minimal Example changed shape; its blocks are found by language
//!   (`yaml`) and first line (`// build.rs`, `// src/main.rs`).
//! - Output other than `Hello, Alice!`: the example builds, but its registry or routine is wrong.

use std::path::Path;
use std::process::Command;

/// The fenced code blocks of `readme.md`'s `## Minimal Example` section: info string and body.
fn minimal_example_blocks( readme : &str ) -> Vec< ( String, String ) >
{
  let section = readme.split( "\n## " ).find( | section | section.starts_with( "Minimal Example" ) )
    .expect( "readme.md has a `## Minimal Example` section" );
  let mut blocks = Vec::new();
  let mut lines = section.lines();
  while let Some( line ) = lines.next()
  {
    if let Some( info ) = line.strip_prefix( "```" )
    {
      let body : Vec< &str > = lines.by_ref().take_while( | line | *line != "```" ).collect();
      blocks.push( ( info.to_string(), format!( "{}\n", body.join( "\n" ) ) ) );
    }
  }
  blocks
}

/// The body of the block whose info string starts with `language` and body with `first_line`.
fn snippet( blocks : &[ ( String, String ) ], language : &str, first_line : &str ) -> String
{
  blocks.iter()
    .find( | ( info, body ) | info.starts_with( language ) && body.starts_with( first_line ) )
    .map( | ( _, body ) | body.clone() )
    .unwrap_or_else( || panic!( "the Minimal Example has no `{language}` block starting with {first_line:?}; blocks: {blocks:#?}" ) )
}

fn write( path : &Path, content : &str )
{
  std::fs::write( path, content ).unwrap_or_else( | error | panic!( "can't write {}: {error}", path.display() ) );
}

/// The readme's Minimal Example builds and runs in a crate that only depends on unilang.
///
/// ## Root Cause
///
/// unilang's build script generated the registry into unilang's own `OUT_DIR`, from unilang's
/// package directory: a dependent crate has neither, and had no way to run the generator on its
/// own manifests. The generated file also named `phf::Map`, which resolves only where `phf` is a
/// direct dependency, and the example ran `.greet` with no routine bound to it.
///
/// ## Why Not Caught
///
/// unilang's examples and tests include the registry its own build script generates — they share
/// its `OUT_DIR` — so every in-package check passed; nothing built the readme's snippet in a
/// crate of its own.
///
/// ## Fix Applied
///
/// The generator is a build-dependency crate, `unilang_build`: a crate's own `build.rs` calls
/// `generate_static_registry()`, which writes that crate's `OUT_DIR/static_commands.rs` and
/// names `phf` through unilang's re-export. The readme adds the build-dependency and `build.rs`,
/// binds `.greet`'s routine with `register_typed`, and builds the pipeline with
/// `Pipeline::from_static`.
///
/// ## Prevention
///
/// This test reads the Minimal Example out of `readme.md`, builds it in a scratch crate depending
/// on unilang and `unilang_build` by path, runs it, and checks what it prints.
///
/// ## Pitfall
///
/// Examples and tests inside a crate share its build script's output; anything shown to users
/// must be built and run from a separate crate.
// test_kind: bug_reproducer(BUG-130)
#[ test ]
fn readme_minimal_example_runs_in_a_user_crate()
{
  let unilang = Path::new( env!( "CARGO_MANIFEST_DIR" ) );
  let readme = std::fs::read_to_string( unilang.join( "readme.md" ) ).expect( "readme.md is readable" );
  assert!( readme.contains( "[build-dependencies]\nunilang_build = " ), "the readme's installation section must add unilang_build as a build-dependency" );
  let blocks = minimal_example_blocks( &readme );

  let dir = Path::new( env!( "CARGO_TARGET_TMPDIR" ) ).join( "downstream_static_registry" );
  let src = dir.join( "src" );
  std::fs::create_dir_all( &src ).unwrap_or_else( | error | panic!( "can't create {}: {error}", src.display() ) );
  write( &dir.join( "Cargo.toml" ), &format!(
    "[package]\nname = \"downstream_static_registry\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n\
     [dependencies]\nunilang = {{ path = {:?} }}\n\n\
     [build-dependencies]\nunilang_build = {{ path = {:?} }}\n\n\
     # Not part of the enclosing workspace: this crate stands for a user's crate.\n[workspace]\n",
    unilang,
    unilang.join( "../unilang_build" ),
  ));
  write( &dir.join( "unilang.commands.yaml" ), &snippet( &blocks, "yaml", "- name: " ) );
  write( &dir.join( "build.rs" ), &snippet( &blocks, "rust", "// build.rs" ) );
  write( &src.join( "main.rs" ), &snippet( &blocks, "rust", "// src/main.rs" ) );

  let output = Command::new( "cargo" )
    .args( [ "run", "--quiet" ] )
    .current_dir( &dir )
    .env( "CARGO_TARGET_DIR", std::env::temp_dir().join( "unilang_validation_target" ) )
    .output()
    .unwrap_or_else( | error | panic!( "can't run cargo: {error}" ) );
  assert!
  (
    output.status.success(),
    "the readme's Minimal Example must build and run in a user's crate ({}); cargo said:\n{}",
    dir.display(),
    String::from_utf8_lossy( &output.stderr ),
  );
  assert_eq!( String::from_utf8_lossy( &output.stdout ), "Hello, Alice!\n" );
}
