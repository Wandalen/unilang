//!
//! Tests for JSON calls: a command name plus JSON arguments instead of command text.
//!
//! `SemanticAnalyzer::verify_json_call` applies command text's checks to structured input —
//! kinds, validation rules, defaults, required and unknown arguments, surfaces — and
//! `Pipeline::process_json_command` runs the result. Adapters for MCP and HTTP rely on both.
//!
//! All tests use real implementations without mocking.

use serde_json::json;
use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, ErrorCode, Kind, OutputData, ValidationRule };
use unilang::error::Error;
use unilang::interpreter::ExecutionContext;
use unilang::pipeline::Pipeline;
use unilang::registry::CommandRegistry;
use unilang::semantic::{ SemanticAnalyzer, VerifiedCommand };
use unilang::types::Value;
use unilang_parser::{ Parser, UnilangParserOptions };

fn argument( name : &str, kind : Kind, attributes : ArgumentAttributes ) -> ArgumentDefinition
{
  ArgumentDefinition::former().name( name ).kind( kind ).attributes( attributes ).end()
}

fn required() -> ArgumentAttributes
{
  ArgumentAttributes::default()
}

fn optional( default : Option< &str > ) -> ArgumentAttributes
{
  ArgumentAttributes { optional : true, default : default.map( str::to_string ), ..Default::default() }
}

/// `.resize`, exposed everywhere, and `.tune`, exposed only to MCP.
fn registry() -> CommandRegistry
{
  let mut width = argument( "width", Kind::Integer, required() );
  width.validation_rules = vec![ ValidationRule::Min( 1.0 ) ];
  width.aliases = vec![ "w".to_string() ];
  let resize = CommandDefinition::former()
    .name( ".resize" )
    .description( "Resizes an image" )
    .arguments( vec!
    [
      width,
      argument( "ratio", Kind::Float, optional( None ) ),
      argument( "tags", Kind::List( Box::new( Kind::String ), None ), optional( None ) ),
      argument( "mode", Kind::Enum( vec![ "fit".into(), "fill".into() ] ), optional( Some( "fit" ) ) ),
      argument( "quality", Kind::Integer, optional( Some( "80" ) ) ),
      argument( "note", Kind::Nullable( Box::new( Kind::String ) ), optional( None ) ),
      argument( "callback", Kind::Url, ArgumentAttributes { optional : true, sensitive : true, ..Default::default() } ),
    ])
    .output_schema( Kind::String )
    .end();
  let tune = CommandDefinition::former()
    .name( ".tune" )
    .description( "Tunes for agents" )
    .surfaces( vec![ "mcp".into() ] )
    .output_schema( Kind::String )
    .end();

  let mut registry = CommandRegistry::new();
  registry.register_with_routine( &resize, Box::new( | command, _ |
  {
    let ( width, quality ) = ( command.get_integer( "width" ).unwrap_or_default(), command.get_integer( "quality" ).unwrap_or_default() );
    Ok( OutputData::new( format!( "{width}x{quality}" ), "text" ) )
  })).unwrap();
  registry.register_with_routine( &tune, Box::new( | _, _ | Ok( OutputData::new( "tuned", "text" ) ) ) ).unwrap();
  registry
}

fn verify( arguments : serde_json::Value ) -> Result< VerifiedCommand, Error >
{
  let registry = registry();
  SemanticAnalyzer::new( &[], &registry ).verify_json_call( ".resize", arguments.as_object().expect( "an object" ) )
}

fn error_of( outcome : Result< VerifiedCommand, Error > ) -> ( ErrorCode, String )
{
  let Err( Error::Execution( error ) ) = outcome else { panic!( "expected an execution error, got {outcome:?}" ) };
  ( error.code, error.message )
}

#[ test ]
fn json_arguments_bind_to_their_kinds()
{
  let call = verify( json!( { "width" : 640, "ratio" : 1.5, "tags" : [ "a", "b" ], "mode" : "fill", "callback" : "https://example.com/done" } ) ).unwrap();

  assert_eq!( call.get_integer( "width" ), Some( 640 ) );
  assert_eq!( call.get_float( "ratio" ), Some( 1.5 ) );
  assert_eq!( call.get_list( "tags" ).map( Vec::len ), Some( 2 ) );
  assert_eq!( call.get_value( "mode" ), Some( &Value::Enum( "fill".into() ) ) );
  assert!( matches!( call.get_value( "callback" ), Some( Value::Url( url ) ) if url.as_str() == "https://example.com/done" ) );
}

#[ test ]
fn missing_or_null_optional_arguments_take_defaults()
{
  for arguments in [ json!( { "width" : 1 } ), json!( { "width" : 1, "quality" : null, "mode" : null } ) ]
  {
    let call = verify( arguments ).unwrap();
    assert_eq!( call.get_integer( "quality" ), Some( 80 ) );
    assert_eq!( call.get_value( "mode" ), Some( &Value::Enum( "fit".into() ) ) );
    assert!( !call.has_argument( "ratio" ), "no default, so not given" );
  }

  let nullable = verify( json!( { "width" : 1, "note" : null } ) ).unwrap();
  assert_eq!( nullable.get_value( "note" ), Some( &Value::Null ), "a Nullable kind keeps an explicit null" );

  assert_eq!( error_of( verify( json!( {} ) ) ).0, ErrorCode::ArgumentMissing );
}

#[ test ]
fn unknown_names_are_rejected_and_aliases_are_not_names()
{
  let ( code, message ) = error_of( verify( json!( { "widht" : 1 } ) ) );
  assert_eq!( code, ErrorCode::UnknownParameter );
  assert!( message.contains( "Did you mean 'width'?" ), "got: {message}" );

  assert_eq!( error_of( verify( json!( { "w" : 1 } ) ) ).0, ErrorCode::UnknownParameter );
}

#[ test ]
fn wrong_shapes_are_type_mismatches_that_hide_sensitive_values()
{
  let ( code, message ) = error_of( verify( json!( { "width" : "640" } ) ) );
  assert_eq!( code, ErrorCode::ArgumentTypeMismatch );
  assert!( message.contains( "found a string" ), "got: {message}" );

  let ( code, message ) = error_of( verify( json!( { "width" : 1, "callback" : "not a url at all" } ) ) );
  assert_eq!( code, ErrorCode::ArgumentTypeMismatch );
  assert!( message.contains( "redacted" ) && !message.contains( "not a url at all" ), "got: {message}" );
}

#[ test ]
fn validation_rules_apply_to_json_values()
{
  assert_eq!( error_of( verify( json!( { "width" : 0 } ) ) ).0, ErrorCode::ValidationRuleFailed );
}

/// Command text binds a `multiple` argument as a list holding one value of its kind per
/// occurrence — `files::a,b files::c` binds `[[a, b], [c]]` — and routines read that shape, so a
/// JSON call takes an array of the kind's values and binds the same list.
#[ test ]
fn multiple_arguments_bind_as_command_text_does()
{
  let mut files = argument( "files", Kind::List( Box::new( Kind::Path ), None ), required() );
  files.attributes.multiple = true;
  files.validation_rules = vec![ ValidationRule::MinItems( 1 ) ];
  let copy = CommandDefinition::former().name( ".copy" ).description( "Copies" ).arguments( vec![ files ] ).output_schema( Kind::String ).end();
  let mut registry = CommandRegistry::new();
  registry.register( copy ).unwrap();
  let verify = | arguments : serde_json::Value | SemanticAnalyzer::new( &[], &registry ).verify_json_call( ".copy", arguments.as_object().unwrap() );
  let instructions = [ Parser::new( UnilangParserOptions::default() ).parse_repl_input( ".copy files::a.txt,b.txt files::c.txt" ).unwrap() ];
  let from_text = SemanticAnalyzer::new( &instructions, &registry ).analyze().unwrap().remove( 0 );

  let from_json = verify( json!( { "files" : [ [ "a.txt", "b.txt" ], [ "c.txt" ] ] } ) ).unwrap();

  assert_eq!( from_json.arguments, from_text.arguments );
  assert!( matches!( from_json.get_list( "files" ).map( Vec::as_slice ), Some( [ Value::List( first ), Value::List( _ ) ] ) if first.len() == 2 ) );
  let ( code, message ) = error_of( verify( json!( { "files" : [ "a.txt" ] } ) ) );
  assert_eq!( code, ErrorCode::ArgumentTypeMismatch, "each element is one occurrence, a list: {message}" );
  let ( code, message ) = error_of( verify( json!( { "files" : "a.txt" } ) ) );
  assert_eq!( code, ErrorCode::ArgumentTypeMismatch );
  assert!( message.contains( "takes an array" ), "got: {message}" );
  assert_eq!( error_of( verify( json!( { "files" : [] } ) ) ).0, ErrorCode::ValidationRuleFailed, "rules apply to the whole list" );
}

/// FR-WEBAPI-6, FR-MCP-4: command text signals a REPL to prompt for a missing interactive
/// argument; a JSON call has no one to prompt, so there the same omission is a plain missing
/// argument, and a given value binds as usual.
#[ test ]
fn missing_interactive_arguments_are_plain_missing_arguments()
{
  let token = argument( "token", Kind::String, ArgumentAttributes { interactive : true, sensitive : true, ..Default::default() } );
  let login = CommandDefinition::former().name( ".login" ).description( "Logs in" ).arguments( vec![ token ] ).output_schema( Kind::String ).end();
  let mut registry = CommandRegistry::new();
  registry.register( login ).unwrap();
  let instructions = [ Parser::new( UnilangParserOptions::default() ).parse_repl_input( ".login" ).unwrap() ];
  let verify = | arguments : serde_json::Value | SemanticAnalyzer::new( &[], &registry ).verify_json_call( ".login", arguments.as_object().unwrap() );

  let from_text = SemanticAnalyzer::new( &instructions, &registry ).analyze();
  let ( code, message ) = error_of( verify( json!( {} ) ) );

  assert!( matches!( &from_text, Err( Error::Execution( error ) ) if error.code == ErrorCode::ArgumentInteractiveRequired ), "{from_text:?}" );
  assert_eq!( code, ErrorCode::ArgumentMissing );
  assert!( !message.contains( "interactive" ), "nothing to prompt with: {message}" );
  assert_eq!( verify( json!( { "token" : "t0k" } ) ).unwrap().get_value( "token" ), Some( &Value::String( "t0k".into() ) ) );
}

#[ test ]
fn pipeline_runs_json_calls_and_respects_surfaces()
{
  let pipeline = Pipeline::new( registry() );
  let arguments = json!( { "width" : 640 } );

  let result = pipeline.process_json_command( ".resize", arguments.as_object().unwrap(), ExecutionContext::default() );
  assert!( result.success, "{:?}", result.error );
  assert_eq!( ( result.command.as_str(), result.outputs[ 0 ].content.as_str() ), ( ".resize", "640x80" ) );

  let none = serde_json::Map::new();
  let on_cli = pipeline.process_json_command( ".tune", &none, ExecutionContext::default().with_surface( "cli" ) );
  assert_eq!( on_cli.error_data.map( | error | error.code ), Some( ErrorCode::CommandNotFound ) );
  assert!( pipeline.process_json_command( ".tune", &none, ExecutionContext::default().with_surface( "mcp" ) ).success );
}
