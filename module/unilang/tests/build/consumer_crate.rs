//! Compiles generated registry source in a scratch crate that depends on this `unilang`, runs
//! it, and returns what it prints.
//!
//! A code generator's output is only checked by compiling it: text holding the right
//! expressions can still fail to build (a missing import), and a definition that builds can
//! still have lost a field (one `new()` defaulted). So both generators' tests compile what
//! they generate in a crate that sees `unilang` the way a user's crate does, and compare the
//! definitions it reads back with the ones the generator was given.

use std::path::Path;
use std::process::Command;

/// Builds and runs a binary crate named `name` whose `src/main.rs` includes `generated`
/// (written to `src/generated.rs`) and has `main_body` as its `main`; returns its stdout.
///
/// The crate depends on this `unilang` by path with `static_registry`, as `tests/validation/`
/// does, and shares its target directory, so `unilang` is compiled once for all of them.
/// Panics with cargo's output when the crate doesn't build or the binary fails.
pub fn run( name : &str, generated : &str, main_body : &str ) -> String
{
  let dir = Path::new( env!( "CARGO_TARGET_TMPDIR" ) ).join( name );
  let src = dir.join( "src" );
  std::fs::create_dir_all( &src ).unwrap_or_else( | error | panic!( "can't create {}: {error}", src.display() ) );
  let manifest = format!(
    "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n\
     [dependencies]\nunilang = {{ path = {:?}, features = [ \"static_registry\" ] }}\n\n\
     # Not part of the enclosing workspace: this crate stands for a user's crate.\n[workspace]\n",
    env!( "CARGO_MANIFEST_DIR" ),
  );
  write( &dir.join( "Cargo.toml" ), &manifest );
  write( &src.join( "generated.rs" ), generated );
  write( &src.join( "main.rs" ), &format!( "include!( \"generated.rs\" );\n\nfn main()\n{{\n{main_body}\n}}\n" ) );

  let output = Command::new( "cargo" )
    .args( [ "run", "--quiet" ] )
    .current_dir( &dir )
    .env( "CARGO_TARGET_DIR", std::env::temp_dir().join( "unilang_validation_target" ) )
    .output()
    .unwrap_or_else( | error | panic!( "can't run cargo: {error}" ) );
  assert!
  (
    output.status.success(),
    "the crate including the generated source must build and run; cargo said:\n{}\ngenerated source ({}):\n{generated}",
    String::from_utf8_lossy( &output.stderr ),
    src.join( "generated.rs" ).display(),
  );
  String::from_utf8( output.stdout ).expect( "the scratch binary prints UTF-8" )
}

/// One line per command — name, arguments, output schema — as the scratch binary prints them
/// with `PRINT_DEFINITION`, so a test can compare them with the definitions it started from.
pub fn describe( definition : &unilang::data::CommandDefinition ) -> String
{
  format!( "{}\t{:?}\t{:?}", definition.full_name(), definition.arguments(), definition.output_schema() )
}

/// The `main_body` statement that prints `describe()`'s line for a `&'static
/// StaticCommandDefinition` named `command`.
pub const PRINT_DEFINITION : &str =
  "let definition = ::unilang::data::CommandDefinition::from( command );\n  \
   println!( \"{}\\t{:?}\\t{:?}\", definition.full_name(), definition.arguments(), definition.output_schema() );";

/// Every field of `definition` on one line — its `Debug` form — as the scratch binary prints
/// it with `PRINT_ALL_FIELDS`, so a field either path forgets shows up as a difference.
pub fn describe_all( definition : &unilang::data::CommandDefinition ) -> String
{
  format!( "{definition:?}" )
}

/// The `main_body` statement that prints `describe_all()`'s line for a `&'static
/// StaticCommandDefinition` named `command`.
pub const PRINT_ALL_FIELDS : &str =
  "let definition = ::unilang::data::CommandDefinition::from( command );\n  \
   println!( \"{definition:?}\" );";

fn write( path : &Path, content : &str )
{
  std::fs::write( path, content ).unwrap_or_else( | error | panic!( "can't write {}: {error}", path.display() ) );
}
