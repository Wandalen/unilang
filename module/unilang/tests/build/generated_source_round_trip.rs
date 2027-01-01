//!
//! # Generated Registry Source Round-Trip Tests
//!
//! ## What This Tests
//!
//! Both code generators — the build script's `generate_static_commands()` (compiled in from
//! `build/codegen.rs`) and `MultiYamlAggregator::generate_static_registry_source()` — run on
//! two fixtures in `tests/test_data/build_time/valid/`: `every_argument_shape.yaml` (every
//! argument and schema shape) and `every_command_field.yaml` (every optional command field off
//! its default). Their output is compiled in a scratch crate that depends on this `unilang`
//! (`consumer_crate.rs`); it converts every generated static command back to a
//! `CommandDefinition` and prints it, and that must equal what the runtime loader reads from
//! the same file — arguments and output schema for the first fixture, every field for the second.
//!
//! ## Why This Matters
//!
//! A static registry is the same manifest read a second way. Each generator used to be
//! checked by grepping its text, which missed a file that couldn't compile (a missing import)
//! and definitions that compiled but had lost data (kinds turned into `String`, validation
//! rules dropped, non-string defaults ignored). Compiling the output and comparing it field
//! by field with the runtime's reading catches both.
//!
//! ## Failure Interpretation
//!
//! - A panic from `consumer_crate::run` quoting cargo errors: a generator wrote code that
//!   doesn't build in a user's crate — read the quoted generated source.
//! - A line mismatch: a generator lost or changed a field; the differing line names the
//!   command, and the `Debug` text shows which argument or schema part differs.

use super::codegen_harness::{ destination, manifest };
use super::consumer_crate::{ self, describe, describe_all, PRINT_DEFINITION, PRINT_ALL_FIELDS };
use unilang::data::CommandDefinition;

const FIXTURE : &str = "valid/every_argument_shape.yaml";
const EVERY_FIELD : &str = "valid/every_command_field.yaml";

fn fixture_text( fixture : &str ) -> String
{
  let path = std::path::Path::new( env!( "CARGO_MANIFEST_DIR" ) ).join( "tests/test_data/build_time" ).join( fixture );
  std::fs::read_to_string( &path ).unwrap_or_else( | error | panic!( "can't read {}: {error}", path.display() ) )
}

/// The runtime loader's reading of `fixture`, one `describe` line per command, sorted.
fn loader_lines( fixture : &str, describe : fn( &CommandDefinition ) -> String ) -> Vec< String >
{
  let commands = unilang::loader::load_command_definitions_from_yaml_str( &fixture_text( fixture ) ).expect( "the fixture loads at runtime" );
  let mut lines : Vec< String > = commands.iter().map( describe ).collect();
  lines.sort();
  lines
}

/// The build script's generated source for `fixture`, ready to include in a scratch crate.
fn build_script_source( fixture : &str ) -> String
{
  let dest = destination( fixture );
  crate::codegen::generate_static_commands( &dest, &manifest( fixture ) );
  let source = std::fs::read_to_string( &dest ).unwrap_or_else( | error | panic!( "can't read {}: {error}", dest.display() ) );
  // The build script's output is compiled inside unilang's own package (its examples), where
  // `phf` — which `phf_map!` and the map's type name — is a direct dependency. Importing
  // unilang's re-export gives the scratch crate that same `phf`.
  format!( "use unilang::phf;\n{source}" )
}

fn sorted_lines( output : &str ) -> Vec< String >
{
  let mut lines : Vec< String > = output.lines().map( String::from ).collect();
  lines.sort();
  lines
}

/// A `main` running `print` for every command of the generated map `map`.
fn print_every_command( map : &str, print : &str ) -> String
{
  format!( "  for command in {map}.values()\n  {{\n  let command = *command;\n  {print}\n  }}" )
}

/// The aggregator's generated source for `fixture`.
#[ cfg( feature = "multi_file" ) ]
fn aggregated_source( fixture : &str ) -> String
{
  use std::collections::HashMap;
  use unilang::multi_yaml::{ AggregationConfig, ConflictResolutionStrategy, ModuleConfig, MultiYamlAggregator, NamespaceIsolation };

  let config = AggregationConfig
  {
    base_dir : std::path::PathBuf::from( "." ),
    modules : vec![ ModuleConfig { name : "shapes".into(), yaml_path : fixture.into(), prefix : None, enabled : true } ],
    global_prefix : None,
    detect_conflicts : true,
    env_overrides : HashMap::new(),
    conflict_resolution : ConflictResolutionStrategy::Fail,
    auto_discovery : false,
    discovery_patterns : vec![],
    namespace_isolation : NamespaceIsolation { enabled : true, separator : ".".into(), strict_mode : false },
  };
  let mut aggregator = MultiYamlAggregator::new( config );
  aggregator.yaml_files_mut().insert( "shapes".into(), fixture_text( fixture ) );
  aggregator.process_yaml_files().expect( "the fixture loads in the aggregator" );
  aggregator.generate_static_registry_source()
}

/// The aggregator's output compiles in a crate that depends only on `unilang`.
///
/// ## Root Cause
///
/// The generated file's one `use` line listed `StaticCommandDefinition`,
/// `StaticArgumentDefinition`, `StaticArgumentAttributes` and `StaticKind`, while the
/// output-schema const it wrote for every command named `StaticOutputSchema` (and
/// `StaticOutputFieldDefinition` for records), so no generated file could compile.
///
/// ## Why Not Caught
///
/// Every aggregator test asserted substrings of the generated text; a missing import leaves
/// the asserted text intact.
///
/// ## Fix Applied
///
/// `src/multi_yaml/aggregator/codegen.rs` writes every type by absolute path
/// (`Kind::static_expr`, `ValidationRule::static_expr`, struct-literal schema consts) and
/// imports only `StaticCommandDefinition`, which the map's type annotation names.
///
/// ## Prevention
///
/// This test compiles the generated source in a scratch crate on a fixture exercising every
/// kind shape, schema form and argument attribute.
///
/// ## Pitfall
///
/// A generator's output is only checked by compiling it; keep no hand-maintained import list
/// that must track the names the generator emits.
// test_kind: bug_reproducer(BUG-145)
#[ cfg( feature = "multi_file" ) ]
#[ test ]
fn aggregator_output_compiles_in_a_user_crate()
{
  let output = consumer_crate::run( "aggregated_registry_compiles", &aggregated_source( FIXTURE ), &print_every_command( "AGGREGATED_COMMANDS", PRINT_DEFINITION ) );

  let names : Vec< String > = sorted_lines( &output ).iter().map( | line | line.split( '\t' ).next().unwrap_or_default().to_string() ).collect();
  assert_eq!( names, vec![ ".plain".to_string(), ".shapes".to_string() ] );
}

/// Every argument field — kind, validation rules, default, attributes, aliases, tags — and
/// the output schema survive the aggregator's generated source.
///
/// ## Root Cause
///
/// `generate_argument_definition` built each argument from `StaticArgumentDefinition::new()`
/// and chained `with_hint`, `with_attributes`, `with_aliases` and `with_tags`, but never
/// `with_validation_rules`, so `new()`'s empty rule list stood in for the declared rules.
///
/// ## Why Not Caught
///
/// No aggregator test manifest declared a validation rule, and no test compared a generated
/// definition field by field with the one it came from.
///
/// ## Fix Applied
///
/// The emitter writes `.with_validation_rules( &[ … ] )` with each rule rendered by
/// `ValidationRule::static_expr`, the renderer the build script uses too.
///
/// ## Prevention
///
/// This test compares every generated command, converted back to `CommandDefinition`, with
/// the runtime loader's reading of the same manifest.
///
/// ## Pitfall
///
/// A builder chain that starts from `new()` silently defaults every field it forgets; compare
/// generated values with their source field by field.
// test_kind: bug_reproducer(BUG-146)
#[ cfg( feature = "multi_file" ) ]
#[ test ]
fn aggregator_output_keeps_every_argument_field()
{
  let output = consumer_crate::run( "aggregated_registry_fields", &aggregated_source( FIXTURE ), &print_every_command( "AGGREGATED_COMMANDS", PRINT_DEFINITION ) );

  assert_eq!( sorted_lines( &output ), loader_lines( FIXTURE, describe ) );
}

/// The build script's output converts back to exactly what the runtime loader reads.
///
/// ## Root Cause
///
/// The build script read each argument field by field with a fallback for anything
/// unexpected: kind text went through an 11-keyword table that turned every other kind into
/// `StaticKind::String`, validation rules were never parsed (`validation_rules: &[]`), and a
/// default was read only when YAML typed it as a string.
///
/// ## Why Not Caught
///
/// Build-time tests checked output schemas and reserved names; none generated an argument
/// with a composite kind, a rule or a typed default and compared it with the runtime's
/// reading.
///
/// ## Fix Applied
///
/// `build/validation.rs::parse_argument` reads the kind with the runtime's `Kind` parser and
/// the rules with its `ValidationRule` parser (both compiled into the build script), takes a
/// default from any YAML scalar, and fails the build on anything it can't read;
/// `build/codegen.rs` renders both with `Kind::static_expr` / `ValidationRule::static_expr`.
///
/// ## Prevention
///
/// This test runs the real build codegen on a fixture with every kind shape, rule form and
/// typed default, compiles the output, and compares it with the runtime loader.
///
/// ## Pitfall
///
/// A code generator that can't represent its input must fail the build; a placeholder value
/// is silent data loss that ships.
// test_kind: bug_reproducer(BUG-123)
#[ test ]
fn build_script_output_matches_the_runtime_loader()
{
  let output = consumer_crate::run( "build_script_registry", &build_script_source( FIXTURE ), &print_every_command( "STATIC_COMMANDS", PRINT_DEFINITION ) );

  assert_eq!( sorted_lines( &output ), loader_lines( FIXTURE, describe ) );
}

/// Every command-level field the manifest sets survives the build script's generated source:
/// listing metadata, declared failures, effect, surfaces and annotations.
///
/// ## Root Cause
///
/// `StaticCommandDefinition` had no `short_desc`, `hidden_from_list`, `priority` or `group`,
/// so the build script couldn't write a manifest's values and the static-to-dynamic
/// conversion substituted `""`, `false`, `0` and `""`.
///
/// ## Why Not Caught
///
/// Conversion tests built static commands by hand and checked the fields the struct had;
/// nothing compared a whole generated command with the runtime loader's reading of the same
/// manifest.
///
/// ## Fix Applied
///
/// The struct carries the four fields; `build/codegen.rs` reads them with the runtime's types
/// and defaults (`validation::parse_command_fields`), the aggregator writes them from the
/// loaded definition, and the conversion copies them.
///
/// ## Prevention
///
/// This test and `aggregator_output_keeps_every_command_field` compare each generated
/// command's full `Debug` form with the loader's, on a fixture setting every optional
/// command field off its default, so a field added to one side only fails them.
///
/// ## Pitfall
///
/// A hand-maintained static twin of a type needs the struct, every generator and the
/// conversion updated together; compare whole values, not chosen fields.
// test_kind: bug_reproducer(BUG-143)
#[ test ]
fn build_script_output_keeps_every_command_field()
{
  let output = consumer_crate::run( "build_script_every_field", &build_script_source( EVERY_FIELD ), &print_every_command( "STATIC_COMMANDS", PRINT_ALL_FIELDS ) );

  assert_eq!( sorted_lines( &output ), loader_lines( EVERY_FIELD, describe_all ) );
}

/// The aggregator's twin of `build_script_output_keeps_every_command_field`.
#[ cfg( feature = "multi_file" ) ]
#[ test ]
fn aggregator_output_keeps_every_command_field()
{
  let output = consumer_crate::run( "aggregated_every_field", &aggregated_source( EVERY_FIELD ), &print_every_command( "AGGREGATED_COMMANDS", PRINT_ALL_FIELDS ) );

  assert_eq!( sorted_lines( &output ), loader_lines( EVERY_FIELD, describe_all ) );
}
