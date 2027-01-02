//! Every source file the docs cite by path exists (BUG-131).

use std::path::{ Path, PathBuf };

// BUG-151 task/unilang/bug/151_doc_citation_check_skips_line_and_test_paths.md — keeps only bare src/ and build/ spans, so line-suffixed and tests/ citations are never resolved
/// The `src/…` and `build/…` Rust files `line` cites in backticks, as paths from the crate root.
fn cited_source_paths( line : &str ) -> Vec< &str >
{
  line.split( '`' ).skip( 1 ).step_by( 2 )
    .filter( | span | ( span.starts_with( "src/" ) || span.starts_with( "build/" ) ) && span.ends_with( ".rs" ) )
    .filter( | span | span.chars().all( | c | c.is_ascii_lowercase() || c.is_ascii_digit() || matches!( c, '_' | '/' | '.' ) ) )
    .collect()
}

/// Every file below `dir`, in name order.
fn files_below( dir : &Path, found : &mut Vec< PathBuf > )
{
  let mut entries : Vec< PathBuf > = std::fs::read_dir( dir )
    .unwrap_or_else( | error | panic!( "can't list {}: {error}", dir.display() ) )
    .map( | entry | entry.unwrap_or_else( | error | panic!( "can't list {}: {error}", dir.display() ) ).path() )
    .collect();
  entries.sort();
  for path in entries
  {
    if path.is_dir()
    {
      files_below( &path, found );
    }
    else
    {
      found.push( path );
    }
  }
}

/// Every `src/…` or `build/…` path the crate's build script, sources and docs cite names a file
/// that exists.
///
/// ## Root Cause
///
/// The build-pipeline docs described an earlier pipeline: `build/main.rs` cited
/// `src/static_data.rs` after it had become `src/static_data/mod.rs` and
/// `src/static_data/private/conversions.rs`, and invariant 006 cited code nothing contained.
/// Nothing resolved a cited path, so every move or rewrite left its references behind.
///
/// ## Why Not Caught
///
/// No test read what the docs cite, and IN-1/IN-4, the tests guarding invariant 006, ran under
/// `--features enabled` alone, a configuration the invariant doesn't govern, so they passed
/// whatever the docs claimed.
///
/// ## Fix Applied
///
/// The docs cite the files that exist, invariant 006 states the guarantee that holds, IN-1/IN-4
/// run under the features the invariant names, and this test resolves every cited path.
///
/// ## Prevention
///
/// A file moved or deleted without updating the docs that cite it fails this test, which names
/// each stale citation by file and line.
///
/// ## Pitfall
///
/// A path in a doc is a claim about the code, and without a check it outlives every move of the
/// file. Cite a file another crate owns from the workspace root
/// (`module/unilang_http/src/route.rs`), so readers, and this test, resolve it where it is.
// test_kind: bug_reproducer(BUG-131)
#[ test ]
fn docs_cite_only_source_files_that_exist()
{
  let crate_root = Path::new( env!( "CARGO_MANIFEST_DIR" ) );
  let mut files = Vec::new();
  for dir in [ "build", "src", "docs" ]
  {
    files_below( &crate_root.join( dir ), &mut files );
  }

  let mut checked = 0;
  let mut missing = Vec::new();
  for file in &files
  {
    let relative = file.strip_prefix( crate_root ).expect( "a listed file is below the crate root" );
    // The roadmap records where each completed milestone landed when it did
    if relative == Path::new( "docs/roadmap.md" )
    {
      continue;
    }
    // A file that isn't text, an image say, cites nothing
    let Ok( text ) = std::fs::read_to_string( file ) else
    {
      continue;
    };
    for ( index, line ) in text.lines().enumerate()
    {
      // `src/main.rs` is the reader's own entry point, which the quick start has them write
      for cited in cited_source_paths( line ).into_iter().filter( | cited | *cited != "src/main.rs" )
      {
        checked += 1;
        if !crate_root.join( cited ).exists()
        {
          missing.push( format!( "{}:{}: `{cited}`", relative.display(), index + 1 ) );
        }
      }
    }
  }

  assert!( checked > 0, "no doc cites a source file, so nothing was checked" );
  assert!( missing.is_empty(), "docs cite source files that don't exist:\n{}", missing.join( "\n" ) );
}
