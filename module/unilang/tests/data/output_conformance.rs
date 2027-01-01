//!
//! # Output Conformance Tests
//!
//! ## What This Tests
//!
//! `OutputSchema::check_output()`'s rules (FR-SCHEMA-7) — conforming output passes and each
//! kind of mismatch is reported with the offending field or kind — the interpreter's
//! debug-build hook that turns a non-conforming routine into an `InternalError`, and
//! `output_json()`, which reads a conforming output as a JSON value.
//!
//! ## Why This Matters
//!
//! A mandatory schema can still be false: an untyped routine returns `OutputData` that may
//! say something other than its command declares. The conformance check is what catches
//! that before a machine consumer trusts the declaration.
//!
//! ## Failure Interpretation
//!
//! - `conforming_*` fails: a rule in `src/data/output_conformance.rs` became stricter than
//!   FR-SCHEMA-7's table, rejecting valid output.
//! - `*_is_rejected`/`*_names_*` fails: a rule became more permissive, or its message stopped
//!   naming the field or kind at fault.
//! - `interpreter_reports_*` fails: `Interpreter::run()` no longer calls `check_output()` in
//!   debug builds, or reports the mismatch as something other than `InternalError`.
//! - `sensitive_*` fails: a mismatch on a `sensitive` schema quotes the content, which then
//!   reaches logs, terminals, and over MCP or HTTP the client.

use unilang::data::{ CommandDefinition, ErrorCode, FieldDefinition, Kind, OutputConformance, OutputData, OutputSchema };

fn record_kind() -> Kind
{
  Kind::Record( vec!
  [
    FieldDefinition::new( "name", Kind::String ),
    FieldDefinition::new( "count", Kind::Integer ),
    FieldDefinition::new( "note", Kind::String ).with_optional( true ),
  ])
}

fn record() -> OutputSchema
{
  OutputSchema::new( record_kind() )
}

fn record_list() -> OutputSchema
{
  OutputSchema::new( Kind::List( Box::new( record_kind() ), None ) )
}

/// A record nesting every new kind: a nullable record, a union, bytes, and a free-form object.
fn nested() -> OutputSchema
{
  OutputSchema::new( "Record(id:Union(Integer,String),owner:Nullable(Record(login:String)),avatar?:Bytes,extra?:Object)".parse::< Kind >().unwrap() )
}

fn choice() -> OutputSchema
{
  OutputSchema::new( Kind::Enum( vec![ "a".to_string(), "b".to_string() ] ) )
}

fn json( content : &str ) -> OutputData
{
  OutputData::new( content, "json" )
}

fn text( content : &str ) -> OutputData
{
  OutputData::new( content, "text" )
}

/// FT-7: output matching its schema passes, as JSON and as text.
// test_kind: ft_spec(FT-7)  [feature/06_web_api_modality]
#[ test ]
fn conforming_outputs_pass()
{
  let cases =
  [
    ( record(), json( r#"{"name":"x","count":2}"# ) ),
    ( record(), json( r#"{"name":"x","count":2,"note":null}"# ) ),
    ( record(), json( r#"{"name":"x","count":2,"note":"n"}"# ) ),
    ( record_list(), json( r#"[{"name":"x","count":2},{"name":"y","count":-1,"note":"n"}]"# ) ),
    ( record_list(), json( "[]" ) ),
    ( OutputSchema::new( Kind::Integer ), text( " 42\n" ) ),
    ( OutputSchema::new( Kind::Integer ), json( "42" ) ),
    ( OutputSchema::new( Kind::Boolean ), text( "true" ) ),
    ( choice(), text( "b" ) ),
    ( choice(), json( r#""a""# ) ),
    ( OutputSchema::new( Kind::String ), text( "anything at all" ) ),
    ( OutputSchema::new( Kind::String ), json( r#""a JSON string""# ) ),
    ( OutputSchema::new( Kind::JsonString ), json( r#"{"any":[1,"json"]}"# ) ),
    ( nested(), json( r#"{"id":7,"owner":{"login":"ann"},"avatar":"aGk=","extra":{"any":1}}"# ) ),
    ( nested(), json( r#"{"id":"seven","owner":null}"# ) ),
    ( OutputSchema::new( Kind::Bytes ), text( "aGk=" ) ),
    ( OutputSchema::new( Kind::Bytes ), json( r#""aGk=""# ) ),
    ( OutputSchema::new( Kind::Nullable( Box::new( Kind::Integer ) ) ), json( "null" ) ),
    ( OutputSchema::new( Kind::Nullable( Box::new( Kind::Integer ) ) ), text( "" ) ),
    ( OutputSchema::new( Kind::Nullable( Box::new( Kind::Integer ) ) ), text( "5" ) ),
    ( OutputSchema::new( Kind::Union( vec![ Kind::Integer, Kind::Boolean ] ) ), text( "true" ) ),
  ];
  for ( schema, output ) in cases
  {
    assert_eq!( schema.check_output( &output ), Ok( () ), "{} / {:?} should conform", schema.kind, output.content );
  }
}

/// FT-7: a structured kind can't be carried by text, and scalar text must parse.
// test_kind: ft_spec(FT-7)  [feature/06_web_api_modality]
#[ test ]
fn text_for_structured_or_unparsable_scalar_is_rejected()
{
  let cases =
  [
    ( record(), text( "name: x" ), "Record(name:String,count:Integer,note?:String)" ),
    ( record_list(), text( "x, y" ), "List(Record(" ),
    ( OutputSchema::new( Kind::Integer ), text( "abc" ), "integer" ),
    ( OutputSchema::new( Kind::Boolean ), text( "yes" ), "true or false" ),
    ( choice(), text( "c" ), "one of a, b" ),
    ( OutputSchema::new( Kind::String ), json( "{}" ), "String" ),
    ( record(), json( "[]" ), "a JSON object" ),
    ( OutputSchema::new( Kind::Bytes ), text( "not base64!" ), "base64" ),
    ( OutputSchema::new( Kind::Union( vec![ Kind::Integer, Kind::Boolean ] ) ), text( "maybe" ), "matches no member" ),
  ];
  for ( schema, output, named ) in cases
  {
    let mismatch = schema.check_output( &output ).expect_err( "mismatch expected" );
    assert!( mismatch.contains( named ), "{} / {:?}: message must name '{named}', got: {mismatch}", schema.kind, output.content );
  }
}

/// FT-7: inside JSON, each record mismatch names the field at fault.
// test_kind: ft_spec(FT-7)  [feature/06_web_api_modality]
#[ cfg( feature = "json_parser" ) ]
#[ test ]
fn record_mismatches_name_the_field()
{
  let cases =
  [
    ( record(), r#"{"count":2}"#, "required field 'name' is missing" ),
    ( record(), r#"{"name":null,"count":2}"#, "required field 'name' is null" ),
    ( record(), r#"{"name":"x","count":2,"extra":true}"#, "field 'extra' isn't declared" ),
    ( record(), r#"{"name":"x","count":"2"}"#, "output.count: expected Integer, found a string" ),
    ( record(), r#"{"name":"x","count":2.5}"#, "output.count: expected Integer, found a number" ),
    ( record_list(), r#"[{"name":"x","count":2},{"name":"y"}]"#, "output[1]: required field 'count' is missing" ),
    ( OutputSchema::new( Kind::Integer ), "4.5", "expected an integer" ),
    ( choice(), r#""c""#, "expected one of a, b, found 'c'" ),
    ( nested(), r#"{"id":true,"owner":null}"#, "output.id: expected Union(Integer,String), found a boolean" ),
    ( nested(), r#"{"id":1}"#, "required field 'owner' is missing" ),
    ( nested(), r#"{"id":1,"owner":{"login":"a","extra":1}}"#, "output.owner: field 'extra' isn't declared" ),
    ( nested(), r#"{"id":1,"owner":null,"avatar":"%%%"}"#, "output.avatar: expected base64 bytes" ),
  ];
  for ( schema, content, named ) in cases
  {
    let mismatch = schema.check_output( &json( content ) ).expect_err( "mismatch expected" );
    assert!( mismatch.contains( named ), "{content}: message must contain '{named}', got: {mismatch}" );
  }
}

/// A conforming output reads as the JSON value its kind describes, from either format; a
/// non-conforming one is refused with `check_output`'s message.
#[ cfg( feature = "json_parser" ) ]
#[ test ]
fn outputs_read_as_json_values_of_their_kind()
{
  use serde_json::json;

  let cases =
  [
    ( record(), json( r#"{"name":"x","count":2}"# ), json!( { "name" : "x", "count" : 2 } ) ),
    ( OutputSchema::new( Kind::Integer ), text( " 42\n" ), json!( 42 ) ),
    ( OutputSchema::new( Kind::Integer ), text( "18446744073709551615" ), json!( u64::MAX ) ),
    ( OutputSchema::new( Kind::Float ), text( "2.5" ), json!( 2.5 ) ),
    ( OutputSchema::new( Kind::Boolean ), text( "false\n" ), json!( false ) ),
    ( choice(), text( " b " ), json!( "b" ) ),
    ( OutputSchema::new( Kind::String ), text( "kept as is\n" ), json!( "kept as is\n" ) ),
    ( OutputSchema::new( Kind::JsonString ), text( r#"{"any":[1]}"# ), json!( { "any" : [ 1 ] } ) ),
    ( OutputSchema::new( Kind::Bytes ), text( "aGk=" ), json!( "aGk=" ) ),
    ( OutputSchema::new( Kind::Nullable( Box::new( Kind::Integer ) ) ), text( "" ), json!( null ) ),
    ( OutputSchema::new( Kind::Nullable( Box::new( Kind::Integer ) ) ), text( "5" ), json!( 5 ) ),
    ( OutputSchema::new( Kind::Union( vec![ Kind::Integer, Kind::Boolean ] ) ), text( "true" ), json!( true ) ),
  ];
  for ( schema, output, expected ) in cases
  {
    assert_eq!( schema.output_json( &output ), Ok( expected ), "{} / {:?}", schema.kind, output.content );
  }

  let integer = OutputSchema::new( Kind::Integer );
  assert_eq!( integer.output_json( &text( "abc" ) ).unwrap_err(), integer.check_output( &text( "abc" ) ).unwrap_err() );
  assert!( OutputSchema::new( Kind::Float ).output_json( &text( "NaN" ) ).unwrap_err().contains( "no JSON number form" ) );
}

/// A `sensitive` schema's mismatch names the kind missed, never the content — neither from
/// `check_output` nor from `output_json` — while one that isn't sensitive says what it found.
#[ test ]
fn sensitive_mismatches_withhold_the_content()
{
  let secret = text( "sk-live-123" );
  let sensitive = OutputSchema::new( Kind::Integer ).with_sensitive( true );

  let checked = sensitive.check_output( &secret ).unwrap_err();

  assert!( !checked.contains( "sk-live-123" ) && checked.contains( "kind 'Integer'" ) && checked.contains( "withheld" ), "{checked}" );
  #[ cfg( feature = "json_parser" ) ]
  {
    let read = sensitive.output_json( &secret ).unwrap_err();
    assert!( !read.contains( "sk-live-123" ) && read.contains( "withheld" ), "{read}" );
  }
  assert!( OutputSchema::new( Kind::Integer ).check_output( &secret ).unwrap_err().contains( "sk-live-123" ) );
}

/// FT-8: in a debug build, a routine whose output contradicts its schema fails with an
/// `InternalError` naming the command and the declared kind; an honest one runs normally.
// test_kind: ft_spec(FT-8)  [feature/06_web_api_modality]
#[ cfg( debug_assertions ) ]
#[ test ]
fn interpreter_reports_a_non_conforming_routine()
{
  use unilang::interpreter::{ ExecutionContext, Interpreter };
  use unilang::pipeline::Pipeline;
  use unilang::registry::CommandRegistry;
  use unilang::semantic::SemanticAnalyzer;
  use unilang_parser::{ Parser, UnilangParserOptions };

  let lies = CommandDefinition::former()
    .name( ".lies" )
    .description( "Declares a record, returns text" )
    .output_schema( OutputSchema::new( Kind::Record( vec![ FieldDefinition::new( "id", Kind::String ) ] ) ) )
    .end();
  let honest = CommandDefinition::former()
    .name( ".honest" )
    .description( "Declares text, returns text" )
    .output_schema( Kind::String )
    .end();

  let mut registry = CommandRegistry::new();
  registry.register_with_routine( &lies, Box::new( | _, _ | Ok( OutputData::new( "id = 7", "text" ) ) ) ).unwrap();
  registry.register_with_routine( &honest, Box::new( | _, _ | Ok( OutputData::new( "fine", "text" ) ) ) ).unwrap();

  // The error code, straight from the interpreter.
  let instruction = Parser::new( UnilangParserOptions::default() ).parse_repl_input( ".lies" ).unwrap();
  let instructions = [ instruction ];
  let verified = SemanticAnalyzer::new( &instructions, &registry ).analyze().unwrap();
  let error = Interpreter::new( &verified, &registry ).run( &mut ExecutionContext::default() ).expect_err( ".lies must fail" );
  let unilang::error::Error::Execution( data ) = error else { panic!( "expected Error::Execution, got {error:?}" ) };
  assert_eq!( data.code, ErrorCode::InternalError );

  // And the message a pipeline user sees.
  let pipeline = Pipeline::new( registry );
  assert!( pipeline.process_command_simple( ".honest" ).is_success() );
  let result = pipeline.process_command_simple( ".lies" );
  assert!( result.is_error() );
  let message = result.error_message().unwrap_or_default();
  assert!( message.contains( ".lies" ) && message.contains( "kind 'Record(id:String)'" ), "message must name the command and declared kind, got: {message}" );
}
