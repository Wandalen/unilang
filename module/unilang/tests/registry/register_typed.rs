//!
//! # Typed Routine Registration Tests (FR-REG-14)
//!
//! ## What This Tests
//!
//! `register_typed()` on `CommandRegistry` and `StaticCommandRegistry`: a routine returning a
//! `CommandOutput` type binds only when the type's schema matches the command's declared
//! one, its result is converted with `into_output()`, and descriptions and field order
//! don't count as a mismatch.
//!
//! ## Why This Matters
//!
//! A definition loaded from YAML or a PHF map is written separately from the routine bound
//! to it, so nothing else stops the two from drifting. Binding is the last point where both
//! are in one place.
//!
//! ## Failure Interpretation
//!
//! - `*_rejects_*` fails: `src/registry/typed.rs` stopped comparing schemas, compares them too
//!   loosely, or registers the command before comparing.
//! - `*_ignores_descriptions_and_order` fails: the comparison became order- or
//!   description-sensitive, which would reject schemas that describe the same output.
//! - `*_runs_*` fails: the typed result isn't converted with `into_output()`.
//!
//! `Report` implements `CommandOutput` by hand, the way `#[derive( CommandOutput )]` would:
//! `unilang` can't depend on `unilang_meta` (that would be a dependency cycle), so the derive
//! itself is tested in `unilang_meta`.

use unilang::data::{ CommandDefinition, CommandOutput, FieldDefinition, Kind, OutputData, OutputSchema, OutputValue };
use unilang::error::Error;
use unilang::pipeline::Pipeline;
use unilang::registry::{ CommandRegistry, StaticCommandRegistry };
use unilang::static_data::{ StaticCommandDefinition, StaticCommandMap, StaticFieldDefinition, StaticKind, StaticOutputSchema };

struct Report
{
  name : String,
  count : i64,
}

impl OutputValue for Report
{
  fn output_kind() -> Kind
  {
    Kind::Record( vec![ FieldDefinition::new( "name", Kind::String ), FieldDefinition::new( "count", Kind::Integer ) ] )
  }

  fn write_json( &self, out : &mut String )
  {
    out.push_str( "{\"name\":" );
    self.name.write_json( out );
    out.push_str( ",\"count\":" );
    self.count.write_json( out );
    out.push( '}' );
  }
}

impl CommandOutput for Report
{
  fn output_schema() -> OutputSchema
  {
    OutputSchema::new( < Self as OutputValue >::output_kind() )
  }

  fn into_output( self ) -> OutputData
  {
    let mut content = String::new();
    self.write_json( &mut content );
    OutputData::new( content, "json" )
  }
}

fn definition( name : &str, schema : OutputSchema ) -> CommandDefinition
{
  CommandDefinition::former()
    .name( name )
    .description( "Typed routine probe" )
    .output_schema( schema )
    .end()
}

fn report_routine( _ : unilang::semantic::VerifiedCommand, _ : unilang::interpreter::ExecutionContext ) -> Result< Report, unilang::data::ErrorData >
{
  Ok( Report { name : "app \"main\"".to_string(), count : 3 } )
}

/// Asserts `result` is a registration error naming `command` and both schemas' kinds.
fn assert_mismatch( result : Result< (), Error >, command : &str, declared : &str )
{
  let error = result.expect_err( "a routine contradicting the declared schema must not bind" );
  assert!( matches!( error, Error::Registration( _ ) ), "expected Error::Registration, got {error:?}" );
  let message = error.to_string();
  assert!( message.contains( command ), "message must name {command}, got: {message}" );
  assert!( message.contains( declared ), "message must show the declared schema {declared}, got: {message}" );
  assert!( message.contains( "'Record(name:String,count:Integer)'" ), "message must show the routine's schema, got: {message}" );
}

/// FT-30: on `CommandRegistry`, a matching typed routine binds (with its help companion) and
/// runs; contradicting ones are rejected and leave nothing registered.
// test_kind: ft_spec(FT-30)  [feature/01_command_registry]
#[ test ]
fn dynamic_registry_binds_matching_and_rejects_contradicting_routines()
{
  let mut registry = CommandRegistry::new();

  registry.register_typed( &definition( ".report", Report::output_schema() ), report_routine ).expect( "matching schema binds" );
  registry.register_typed( &definition( ".text", OutputSchema::new( Kind::String ) ), | _, _ | Ok( "plain".to_string() ) ).expect( "String binds to Kind::String" );
  assert!( registry.command( ".report.help" ).is_some(), "the help companion is generated, as with register_with_routine()" );

  assert_mismatch( registry.register_typed( &definition( ".drift", OutputSchema::new( Kind::String ) ), report_routine ), ".drift", "'String'" );
  let renamed = OutputSchema::new( Kind::Record( vec!
  [
    FieldDefinition::new( "title", Kind::String ),
    FieldDefinition::new( "count", Kind::Integer ),
  ]));
  assert_mismatch( registry.register_typed( &definition( ".renamed", renamed ), report_routine ), ".renamed", "'Record(title:String,count:Integer)'" );
  for rejected in [ ".drift", ".renamed", ".drift.help", ".renamed.help" ]
  {
    assert!( registry.command( rejected ).is_none(), "{rejected} must stay unregistered" );
  }

  let pipeline = Pipeline::new( registry );
  let result = pipeline.process_command_simple( ".report" );
  assert!( result.is_success(), "{:?}", result.error );
  assert_eq!( ( result.outputs[ 0 ].content.as_str(), result.outputs[ 0 ].format.as_str() ), ( r#"{"name":"app \"main\"","count":3}"#, "json" ) );
  let result = pipeline.process_command_simple( ".text" );
  assert_eq!( ( result.outputs[ 0 ].content.as_str(), result.outputs[ 0 ].format.as_str() ), ( "plain", "text" ) );
}

/// FT-30: descriptions and field order don't change what a consumer receives, so a schema
/// differing only in those still binds.
// test_kind: ft_spec(FT-30)  [feature/01_command_registry]
#[ test ]
fn comparison_ignores_descriptions_and_order()
{
  let reordered = OutputSchema::new( Kind::Record( vec!
  [
    FieldDefinition::new( "count", Kind::Integer ).with_description( "How many" ),
    FieldDefinition::new( "name", Kind::String ).with_description( "Which one" ),
  ]))
    .with_description( "One report" );
  let mut registry = CommandRegistry::new();
  registry.register_typed( &definition( ".reordered", reordered ), report_routine ).expect( "same shape, different order and descriptions" );

  let optional_count = OutputSchema::new( Kind::Record( vec!
  [
    FieldDefinition::new( "name", Kind::String ),
    FieldDefinition::new( "count", Kind::Integer ).with_optional( true ),
  ]));
  assert!( registry.register_typed( &definition( ".optional", optional_count ), report_routine ).is_err(), "optionality is part of the shape" );

  let sensitive_name = OutputSchema::new( Kind::Record( vec!
  [
    FieldDefinition::new( "name", Kind::String ).with_sensitive( true ),
    FieldDefinition::new( "count", Kind::Integer ),
  ]));
  assert!( registry.register_typed( &definition( ".sensitive", sensitive_name ), report_routine ).is_err(), "sensitivity is part of the shape" );
}

const REPORT_FIELDS : &[ StaticFieldDefinition ] = &[
  StaticFieldDefinition::new( "name", StaticKind::String ),
  StaticFieldDefinition::new( "count", StaticKind::Integer ),
];

const PHF_COMMANDS : phf::Map< &'static str, &'static StaticCommandDefinition > = phf::phf_map!
{
  ".stat_report" => &StaticCommandDefinition::new( ".stat_report", "", "Report from the PHF map", StaticOutputSchema::new( StaticKind::Record( REPORT_FIELDS ) ) ),
  ".stat_drift" => &StaticCommandDefinition::new( ".stat_drift", "", "Declares text in the PHF map", StaticOutputSchema::new( StaticKind::String ) ),
};

static STATIC_COMMANDS : StaticCommandMap = StaticCommandMap::from_phf_internal( &PHF_COMMANDS );

/// FT-30: on `StaticCommandRegistry`, a routine binds to a PHF command only when its type
/// matches the PHF schema.
// test_kind: ft_spec(FT-30)  [feature/01_command_registry]
#[ test ]
fn static_registry_binds_matching_and_rejects_contradicting_routines()
{
  let mut registry = StaticCommandRegistry::from_commands( &STATIC_COMMANDS );

  let report = registry.command( ".stat_report" ).expect( "PHF command" );
  registry.register_typed( report, report_routine ).expect( "matching schema binds" );
  let drift = registry.command( ".stat_drift" ).expect( "PHF command" );
  assert_mismatch( registry.register_typed( drift, report_routine ), ".stat_drift", "'String'" );
  assert!( registry.routine( ".stat_drift" ).is_none(), "a rejected routine must not be bound" );

  let pipeline = Pipeline::from_static( registry ).expect( "every static command registers" );
  let result = pipeline.process_command_simple( ".stat_report" );
  assert!( result.is_success(), "{:?}", result.error );
  assert_eq!( result.outputs[ 0 ].format, "json" );
  assert_eq!( result.outputs[ 0 ].content, r#"{"name":"app \"main\"","count":3}"# );
}
