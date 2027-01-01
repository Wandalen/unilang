//! The registry the tests serve, and JSON-RPC message builders.

// Each test binary uses some of these.
#![ allow( dead_code ) ]

use std::collections::HashMap;
use serde_json::{ json, Value };
use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Effect, ErrorCode, ErrorData, ErrorDefinition, ErrorSchema, FieldDefinition, Kind, OutputData, ValidationRule };
use unilang::registry::CommandRegistry;
use unilang::types::Value as Typed;

/// Who is calling: what a context hook resolves and `.whoami` reports.
#[ derive( Debug, Clone ) ]
pub struct Caller( pub String );

/// Commands covering what a tool list tells apart:
///
/// | Command       | Effect      | Idempotent | Output                         | Tool                   |
/// |---------------|-------------|------------|--------------------------------|------------------------|
/// | `.math.add`   | read-only   | yes        | `Integer`; a rule, an alias    | yes                    |
/// | `.note.save`  | mutating    | no         | record; an error with details  | yes                    |
/// | `.note.purge` | destructive | yes        | `Nullable(Integer)`            | yes                    |
/// | `.tick`       | —           | no         | `String`                       | yes                    |
/// | `.whoami`     | —           | yes        | caller and surface             | yes                    |
/// | `.cli.only`   | —           | no         | `String`                       | no: CLI surface only   |
/// | `.internal`   | —           | no         | `String`                       | no: hidden from lists  |
pub fn registry() -> CommandRegistry
{
  let mut registry = CommandRegistry::new();

  let add = CommandDefinition::former()
    .name( ".math.add" )
    .description( "Adds two integers" )
    .arguments( vec!
    [
      ArgumentDefinition::former().name( "a" ).kind( Kind::Integer ).description( "First term" ).aliases( vec![ "first".into() ] ).end(),
      ArgumentDefinition::former()
        .name( "b" ).kind( Kind::Integer )
        .attributes( ArgumentAttributes { optional : true, default : Some( "1".into() ), ..Default::default() } )
        .validation_rules( vec![ ValidationRule::Min( 0.0 ) ] )
        .end(),
    ])
    .output_schema( Kind::Integer )
    .effect( Effect::ReadOnly )
    .idempotent( true )
    .end();
  registry.register_typed( &add, | command, _ | Ok( integer( &command.arguments, "a" ) + integer( &command.arguments, "b" ) ) ).unwrap();

  let save = CommandDefinition::former()
    .name( ".note.save" )
    .description( "Saves a note" )
    .arguments( vec![ ArgumentDefinition::former().name( "text" ).kind( Kind::String ).validation_rules( vec![ ValidationRule::MinLength( 1 ) ] ).end() ] )
    .output_schema( Kind::Record( vec![ FieldDefinition::new( "id", Kind::Integer ), FieldDefinition::new( "saved", Kind::Boolean ) ] ) )
    .error_schema( ErrorSchema::new( vec![ ErrorDefinition::new( conflict(), "The note exists" ).with_details( Kind::Integer ) ] ).unwrap() )
    .effect( Effect::Mutating )
    .end();
  registry.register_with_routine( &save, Box::new( | command, _ | match command.arguments.get( "text" )
  {
    Some( Typed::String( text ) ) if text == "taken" => Err( ErrorData::new( conflict(), "A note with this text exists".into() ).with_details( Typed::Integer( 7 ) ) ),
    _ => Ok( OutputData::new( r#"{"id":1,"saved":true}"#, "json" ) ),
  })).unwrap();

  let purge = CommandDefinition::former()
    .name( ".note.purge" )
    .description( "Deletes every note" )
    .output_schema( Kind::Nullable( Box::new( Kind::Integer ) ) )
    .effect( Effect::Destructive )
    .idempotent( true )
    .end();
  registry.register_with_routine( &purge, Box::new( | _, _ | Ok( OutputData::new( "3", "text" ) ) ) ).unwrap();

  let tick = CommandDefinition::former().name( ".tick" ).description( "Ticks" ).output_schema( Kind::String ).end();
  registry.register_typed( &tick, | _, _ | Ok( "tock" ) ).unwrap();

  let whoami = CommandDefinition::former()
    .name( ".whoami" )
    .description( "Names the caller and the surface" )
    .output_schema( Kind::String )
    .idempotent( true )
    .end();
  registry.register_typed( &whoami, | _, context |
  {
    let caller = context.extension::< Caller >().map_or( "nobody", | caller | caller.0.as_str() );
    Ok( format!( "{caller} via {}", context.surface().unwrap_or( "nothing" ) ) )
  }).unwrap();

  let cli_only = CommandDefinition::former().name( ".cli.only" ).description( "Terminal only" ).output_schema( Kind::String ).surfaces( vec![ "cli".into() ] ).end();
  registry.register_typed( &cli_only, | _, _ | Ok( "cli" ) ).unwrap();

  let internal = CommandDefinition::former().name( ".internal" ).description( "Not listed" ).output_schema( Kind::String ).hidden_from_list( true ).end();
  registry.register_typed( &internal, | _, _ | Ok( "internal" ) ).unwrap();

  registry
}

fn conflict() -> ErrorCode
{
  ErrorCode::custom( "note.CONFLICT" ).unwrap()
}

fn integer( arguments : &HashMap< String, Typed >, name : &str ) -> i64
{
  match arguments.get( name )
  {
    Some( Typed::Integer( value ) ) => *value,
    other => panic!( "argument {name} : {other:?}" ),
  }
}

/// A request; `params` left out when `null`.
pub fn request( id : impl Into< Value >, method : &str, params : Value ) -> Value
{
  let mut request = json!( { "jsonrpc" : "2.0", "id" : id.into(), "method" : method } );
  if !params.is_null()
  {
    request[ "params" ] = params;
  }
  request
}

/// A `tools/call` request.
pub fn call( id : impl Into< Value >, tool : &str, arguments : Value ) -> Value
{
  request( id, "tools/call", json!( { "name" : tool, "arguments" : arguments } ) )
}
