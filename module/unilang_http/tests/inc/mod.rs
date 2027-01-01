//! The registry the tests serve, and a request helper.

// Each test binary uses some of these.
#![ allow( dead_code ) ]

use axum::body::Body;
use axum::http::{ HeaderMap, Request, StatusCode };
use axum::Router;
use serde_json::Value;
use tower::ServiceExt;
use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Effect, ErrorCode, ErrorData, ErrorDefinition, ErrorSchema, FieldDefinition, Kind, OutputData, OutputSchema, ValidationRule };
use unilang::registry::CommandRegistry;
use unilang::types::{ value_to_json, Value as Typed };

/// Who is calling: what a context hook resolves and `.whoami` reports.
#[ derive( Debug, Clone ) ]
pub struct Caller( pub String );

/// Commands covering what the API tells apart:
///
/// | Command        | Effect      | Hint     | Served on                  | Notes                                  |
/// |----------------|-------------|----------|----------------------------|----------------------------------------|
/// | `.math.add`    | read-only   | —        | GET                        | `Integer`; a rule, a default           |
/// | `.echo`        | read-only   | —        | GET                        | returns its arguments, one of each kind |
/// | `.fail`        | read-only   | —        | GET                        | fails with the code it's given         |
/// | `.broken`      | read-only   | —        | GET                        | output contradicting its schema        |
/// | `.secret`      | read-only   | —        | GET                        | the same, its output sensitive         |
/// | `.café.menu`   | read-only   | —        | GET                        | a name needing percent-encoding        |
/// | `.note.save`   | mutating    | —        | POST                       | record; an error with details          |
/// | `.note.purge`  | destructive | `DELETE` | DELETE                     | `Nullable(Integer)`                    |
/// | `.note.edit`   | mutating    | `put`    | PUT                        | a hint in lower case                   |
/// | `.note.touch`  | mutating    | `GET`    | POST: GET needs read-only  |                                        |
/// | `.login`       | mutating    | —        | POST                       | an interactive argument                |
/// | `.whoami`      | —           | —        | POST                       | caller and surface                     |
/// | `.cli.only`    | —           | —        | not served: CLI only       |                                        |
/// | `.internal`    | —           | —        | not served: hidden         |                                        |
pub fn registry() -> CommandRegistry
{
  let mut registry = CommandRegistry::new();
  let read_only = | name : &str, arguments : Vec< ArgumentDefinition >, output : OutputSchema |
  {
    CommandDefinition::former().name( name ).description( "Reads" ).arguments( arguments ).output_schema( output ).effect( Effect::ReadOnly ).end()
  };

  let add = read_only( ".math.add", vec!
  [
    ArgumentDefinition::former().name( "a" ).kind( Kind::Integer ).end(),
    ArgumentDefinition::former().name( "b" ).kind( Kind::Integer ).attributes( optional( Some( "1" ) ) ).validation_rules( vec![ ValidationRule::Min( 0.0 ) ] ).end(),
  ], OutputSchema::new( Kind::Integer ) );
  registry.register_typed( &add, | command, _ | Ok( command.get_integer( "a" ).unwrap_or_default() + command.get_integer( "b" ).unwrap_or_default() ) ).unwrap();

  let mut files = ArgumentDefinition::former().name( "files" ).kind( list( Kind::Path ) ).attributes( optional( None ) ).end();
  files.attributes.multiple = true;
  let echo = read_only( ".echo", vec!
  [
    ArgumentDefinition::former().name( "count" ).kind( Kind::Integer ).attributes( optional( None ) ).aliases( vec![ "n".into() ] ).end(),
    ArgumentDefinition::former().name( "name" ).kind( Kind::String ).attributes( optional( None ) ).end(),
    ArgumentDefinition::former().name( "flag" ).kind( Kind::Boolean ).attributes( optional( None ) ).end(),
    ArgumentDefinition::former().name( "tags" ).kind( list( Kind::String ) ).attributes( optional( None ) ).end(),
    ArgumentDefinition::former().name( "ids" ).kind( list( Kind::Integer ) ).attributes( optional( None ) ).end(),
    ArgumentDefinition::former().name( "note" ).kind( Kind::Nullable( Box::new( Kind::String ) ) ).attributes( optional( None ) ).end(),
    files,
  ], OutputSchema::new( Kind::JsonString ) );
  registry.register_with_routine( &echo, Box::new( | command, _ |
  {
    let bound : serde_json::Map< String, Value > = command.arguments.iter().map( | ( name, value ) | ( name.clone(), value_to_json( value ) ) ).collect();
    Ok( OutputData::new( Value::Object( bound ).to_string(), "text" ) )
  })).unwrap();

  // A custom code must be declared to be returned; built-in ones needn't be.
  let fail = read_only( ".fail", vec![ ArgumentDefinition::former().name( "code" ).kind( Kind::String ).end() ], OutputSchema::new( Kind::String ) )
    .with_error_schema( ErrorSchema::new( vec![ ErrorDefinition::new( conflict(), "The note exists" ) ] ).unwrap() );
  registry.register_with_routine( &fail, Box::new( | command, _ | match command.arguments.get( "code" )
  {
    Some( Typed::String( code ) ) => Err( ErrorData::new( code.parse().unwrap(), "Failed as asked".into() ) ),
    other => panic!( "code : {other:?}" ),
  })).unwrap();

  let broken = read_only( ".broken", vec![], OutputSchema::new( Kind::Integer ) );
  registry.register_with_routine( &broken, Box::new( | _, _ | Ok( OutputData::new( "many", "text" ) ) ) ).unwrap();
  let secret = read_only( ".secret", vec![], OutputSchema::new( Kind::Integer ).with_sensitive( true ) );
  registry.register_with_routine( &secret, Box::new( | _, _ | Ok( OutputData::new( "sk-live-123", "text" ) ) ) ).unwrap();
  let menu = read_only( ".café.menu", vec![], OutputSchema::new( Kind::String ) );
  registry.register_typed( &menu, | _, _ | Ok( "soup" ) ).unwrap();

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
    .http_method_hint( "DELETE" )
    .end();
  registry.register_with_routine( &purge, Box::new( | _, _ | Ok( OutputData::new( "3", "text" ) ) ) ).unwrap();

  let edit = CommandDefinition::former()
    .name( ".note.edit" )
    .description( "Edits a note" )
    .arguments( vec![ ArgumentDefinition::former().name( "text" ).kind( Kind::String ).end() ] )
    .output_schema( Kind::String )
    .effect( Effect::Mutating )
    .http_method_hint( "put" )
    .end();
  registry.register_typed( &edit, | command, _ | Ok( format!( "edited: {}", command.get_string( "text" ).unwrap_or_default() ) ) ).unwrap();

  let touch = CommandDefinition::former().name( ".note.touch" ).description( "Touches notes" ).output_schema( Kind::String ).effect( Effect::Mutating ).http_method_hint( "GET" ).end();
  registry.register_typed( &touch, | _, _ | Ok( "touched" ) ).unwrap();

  let token = ArgumentDefinition::former().name( "token" ).kind( Kind::String ).attributes( ArgumentAttributes { interactive : true, sensitive : true, ..Default::default() } ).end();
  let login = CommandDefinition::former().name( ".login" ).description( "Logs in" ).arguments( vec![ token ] ).output_schema( Kind::String ).effect( Effect::Mutating ).end();
  registry.register_typed( &login, | _, _ | Ok( "welcome" ) ).unwrap();

  let whoami = CommandDefinition::former().name( ".whoami" ).description( "Names the caller and the surface" ).output_schema( Kind::String ).end();
  registry.register_typed( &whoami, | _, context |
  {
    let caller = context.extension::< Caller >().map_or( "nobody", | caller | caller.0.as_str() );
    Ok( format!( "{caller} via {}", context.surface().unwrap_or( "nothing" ) ) )
  }).unwrap();

  let cli_only = CommandDefinition::former().name( ".cli.only" ).description( "Terminal only" ).output_schema( Kind::String ).effect( Effect::ReadOnly ).surfaces( vec![ "cli".into() ] ).end();
  registry.register_typed( &cli_only, | _, _ | Ok( "cli" ) ).unwrap();
  let internal = CommandDefinition::former().name( ".internal" ).description( "Not listed" ).output_schema( Kind::String ).effect( Effect::ReadOnly ).hidden_from_list( true ).end();
  registry.register_typed( &internal, | _, _ | Ok( "internal" ) ).unwrap();

  registry
}

pub fn conflict() -> ErrorCode
{
  ErrorCode::custom( "note.CONFLICT" ).unwrap()
}

fn optional( default : Option< &str > ) -> ArgumentAttributes
{
  ArgumentAttributes { optional : true, default : default.map( str::to_string ), ..Default::default() }
}

fn list( item : Kind ) -> Kind
{
  Kind::List( Box::new( item ), None )
}

/// A response, read whole.
#[ derive( Debug ) ]
pub struct Reply
{
  pub status : StatusCode,
  pub allow : Option< String >,
  pub content_type : Option< String >,
  pub body : String,
}

impl Reply
{
  /// The body as JSON, which the response must declare.
  pub fn json( &self ) -> Value
  {
    assert_eq!( self.content_type.as_deref(), Some( "application/json" ), "{self:?}" );
    serde_json::from_str( &self.body ).unwrap()
  }

  /// The error envelope's code.
  pub fn code( &self ) -> Value
  {
    self.json()[ "code" ].clone()
  }
}

/// Sends a request to `router` and reads the response.
pub async fn send( router : &Router, method : &str, uri : &str, headers : &[ ( &str, &str ) ], body : &str ) -> Reply
{
  let mut request = Request::builder().method( method ).uri( uri );
  for ( name, value ) in headers
  {
    request = request.header( *name, *value );
  }
  let response = router.clone().oneshot( request.body( Body::from( body.to_string() ) ).unwrap() ).await.unwrap();
  let ( status, allow, content_type ) = ( response.status(), header( response.headers(), "allow" ), header( response.headers(), "content-type" ) );
  let bytes = axum::body::to_bytes( response.into_body(), usize::MAX ).await.unwrap();
  Reply { status, allow, content_type, body : String::from_utf8( bytes.to_vec() ).unwrap() }
}

fn header( headers : &HeaderMap, name : &str ) -> Option< String >
{
  headers.get( name ).map( | value | value.to_str().unwrap().to_string() )
}

pub async fn get( router : &Router, uri : &str ) -> Reply
{
  send( router, "GET", uri, &[], "" ).await
}

pub async fn post( router : &Router, uri : &str, body : &str ) -> Reply
{
  send( router, "POST", uri, &[ ( "content-type", "application/json" ) ], body ).await
}
