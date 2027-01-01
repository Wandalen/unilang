//! `ErrorSchema`, structured error details and how failures reach a pipeline's caller.
//!
//! A command declares the failures it can report (`error_schema`), each with the kind of its
//! details; a routine attaches typed details to `ErrorData`; the pipeline hands the whole
//! `ErrorData` to its caller in `CommandResult::error_data`. Debug builds check every
//! routine error against the declaration, as they check outputs against `output_schema`.

use std::collections::HashMap;
use unilang::data::{ CommandDefinition, ErrorCode, ErrorData, ErrorDefinition, ErrorSchema, Kind, OutputData, ValueConformance };
use unilang::pipeline::Pipeline;
use unilang::registry::CommandRegistry;
use unilang::types::Value;

fn locked() -> ErrorCode
{
  ErrorCode::custom( "ops.TARGET_LOCKED" ).unwrap()
}

fn holder_kind() -> Kind
{
  "Record(holder:String,since?:Integer)".parse().unwrap()
}

/// A registry holding `.deploy`, which declares `ops.TARGET_LOCKED` with record details and
/// fails with whatever `failure` returns.
fn pipeline_failing_with( failure : fn() -> ErrorData ) -> Pipeline
{
  let schema = ErrorSchema::new( vec![
    ErrorDefinition::new( locked(), "Another deployment holds the target" ).with_details( holder_kind() ),
  ]).unwrap();
  let deploy = CommandDefinition::former()
    .name( ".deploy" )
    .description( "Deploys" )
    .output_schema( Kind::String )
    .error_schema( schema )
    .end();
  let mut registry = CommandRegistry::new();
  registry.register_with_routine( &deploy, Box::new( move | _command, _context | Err( failure() ) ) ).unwrap();
  Pipeline::new( registry )
}

fn holder( name : &str ) -> Value
{
  Value::Record( HashMap::from( [ ( "holder".to_string(), Value::String( name.to_string() ) ) ] ) )
}

#[ test ]
fn declared_error_reaches_the_caller_with_its_details()
{
  let pipeline = pipeline_failing_with( || ErrorData::new( locked(), "target is locked".to_string() ).with_details( holder( "ci" ) ) );

  let result = pipeline.process_command_simple( ".deploy" );

  assert!( !result.success );
  let error = result.error_data.expect( "a failed command carries its ErrorData" );
  assert_eq!( error.code, locked() );
  assert_eq!( error.details.as_deref(), Some( &holder( "ci" ) ) );
  assert!( result.error.unwrap().contains( "target is locked" ), "the text form still carries the message" );
}

#[ test ]
fn undeclared_custom_code_is_reported_as_an_implementation_bug()
{
  let pipeline = pipeline_failing_with( || ErrorData::new( ErrorCode::custom( "ops.UNDECLARED" ).unwrap(), "surprise".to_string() ) );

  let error = pipeline.process_command_simple( ".deploy" ).error_data.unwrap();

  assert_eq!( error.code, ErrorCode::InternalError );
  assert!( error.message.contains( "ops.UNDECLARED" ) && error.message.contains( "error_schema" ), "got: {}", error.message );
  assert_eq!( error.source.expect( "the routine's own error stays attached" ).code.as_str(), "ops.UNDECLARED" );
}

#[ test ]
fn details_of_the_wrong_shape_are_reported_as_an_implementation_bug()
{
  let pipeline = pipeline_failing_with( || ErrorData::new( locked(), "locked".to_string() ).with_details( Value::Integer( 7 ) ) );

  let error = pipeline.process_command_simple( ".deploy" ).error_data.unwrap();

  assert_eq!( error.code, ErrorCode::InternalError );
  assert!( error.message.contains( "details" ), "got: {}", error.message );
}

#[ test ]
fn declared_details_must_be_present()
{
  let pipeline = pipeline_failing_with( || ErrorData::new( locked(), "locked".to_string() ) );

  assert_eq!( pipeline.process_command_simple( ".deploy" ).error_data.unwrap().code, ErrorCode::InternalError );
}

#[ test ]
fn builtin_codes_need_no_declaration()
{
  let pipeline = pipeline_failing_with( || ErrorData::new( ErrorCode::CommandNotImplemented, "later".to_string() ) );

  assert_eq!( pipeline.process_command_simple( ".deploy" ).error_data.unwrap().code, ErrorCode::CommandNotImplemented );
}

#[ test ]
fn framework_failures_carry_their_codes()
{
  let pipeline = pipeline_failing_with( || ErrorData::new( locked(), String::new() ) );

  let unknown = pipeline.process_command_simple( ".nope" ).error_data.unwrap();
  assert_eq!( unknown.code, ErrorCode::CommandNotFound );
  let unparsable = pipeline.process_command_simple( "invalid..syntax" ).error_data.unwrap();
  assert_eq!( unparsable.code, ErrorCode::ParseError );
}

#[ test ]
fn duplicate_codes_are_rejected()
{
  let error = ErrorSchema::new( vec![ ErrorDefinition::new( locked(), "a" ), ErrorDefinition::new( locked(), "b" ) ] ).unwrap_err();

  assert!( error.contains( "ops.TARGET_LOCKED" ), "got: {error}" );
}

#[ test ]
fn manifest_declares_errors_with_kind_text()
{
  let yaml = r#"
- name: .deploy
  description: Deploys
  output_schema: { kind: String }
  error_schema:
    - code: ops.TARGET_LOCKED
      description: Another deployment holds the target
      details: Record(holder:String,since?:Integer)
    - code: ops.QUOTA_EXCEEDED
"#;
  let commands = unilang::loader::load_command_definitions_from_yaml_str( yaml ).unwrap();

  let schema = commands[ 0 ].error_schema();
  assert_eq!( schema.errors().len(), 2 );
  assert_eq!( schema.get( &locked() ).unwrap().details, Some( holder_kind() ) );
  assert_eq!( schema.errors()[ 1 ].details, None );

  // What serializes is what loads.
  let text = serde_yaml_ng::to_string( &commands ).unwrap();
  let again = unilang::loader::load_command_definitions_from_yaml_str( &text ).unwrap();
  assert_eq!( again[ 0 ].error_schema(), schema );
}

#[ test ]
fn manifest_with_an_invalid_error_code_is_rejected()
{
  for ( code, problem ) in [ ( "TARGET_LOCKED", "namespace" ), ( "unilang.LOCKED", "reserved" ) ]
  {
    let yaml = format!( "- name: .deploy\n  description: Deploys\n  output_schema: {{ kind: String }}\n  error_schema:\n    - code: {code}\n" );
    let error = unilang::loader::load_command_definitions_from_yaml_str( &yaml ).unwrap_err().to_string();
    assert!( error.contains( code ) && error.contains( problem ), "'{code}' must be rejected for its {problem}, got: {error}" );
  }
}

#[ test ]
fn kind_check_value_walks_nested_kinds()
{
  let kind : Kind = "List(Record(id:Integer,tags?:List(Enum(a,b)),note:Nullable(String)))".parse().unwrap();
  let row = | id : i64, tags : Option< Vec< &str > > |
  {
    let mut fields = HashMap::from( [ ( "id".to_string(), Value::Integer( id ) ), ( "note".to_string(), Value::Null ) ] );
    if let Some( tags ) = tags
    {
      fields.insert( "tags".into(), Value::List( tags.into_iter().map( | tag | Value::String( tag.into() ) ).collect() ) );
    }
    Value::Record( fields )
  };

  assert_eq!( kind.check_value( &Value::List( vec![ row( 1, None ), row( 2, Some( vec![ "a" ] ) ) ] ) ), Ok( () ) );
  assert_eq!
  (
    kind.check_value( &Value::List( vec![ row( 1, Some( vec![ "c" ] ) ) ] ) ),
    Err( "value[0].tags[0]: expected one of a, b, found 'c'".to_string() ),
  );
  let mut extra = row( 1, None );
  if let Value::Record( fields ) = &mut extra
  {
    fields.insert( "zzz".into(), Value::Boolean( true ) );
  }
  assert_eq!( kind.check_value( &Value::List( vec![ extra ] ) ), Err( "value[0]: field 'zzz' isn't declared".to_string() ) );
  assert_eq!
  (
    kind.check_value( &Value::List( vec![ Value::Record( HashMap::new() ) ] ) ),
    Err( "value[0].id: required field is missing".to_string() ),
  );
}

#[ test ]
fn text_shaped_kinds_accept_parsable_strings()
{
  assert!( Kind::DateTime.check_value( &Value::String( "2026-12-31T10:00:00Z".into() ) ).is_ok() );
  assert!( Kind::DateTime.check_value( &Value::String( "yesterday".into() ) ).is_err() );
  assert!( Kind::Float.check_value( &Value::Integer( 3 ) ).is_ok(), "an integer is a valid float" );
  assert!( Kind::Integer.check_value( &Value::Float( 3.0 ) ).is_err(), "a float isn't a valid integer" );
}

#[ test ]
fn sensitive_record_fields_are_never_quoted()
{
  let kind = Kind::Record( vec![ unilang::data::FieldDefinition::new( "secret", Kind::Enum( vec![ "x".into() ] ) ).with_sensitive( true ) ] );
  let value = Value::Record( HashMap::from( [ ( "secret".to_string(), Value::String( "hunter2".into() ) ) ] ) );

  let problem = kind.check_value( &value ).unwrap_err();
  assert!( !problem.contains( "hunter2" ) && problem.contains( "redacted" ), "got: {problem}" );
}

#[ test ]
fn successful_output_is_unaffected()
{
  let deploy = CommandDefinition::former().name( ".ok" ).description( "Fine" ).output_schema( Kind::String ).end();
  let mut registry = CommandRegistry::new();
  registry.register_with_routine( &deploy, Box::new( | _, _ | Ok( OutputData::new( "done", "text" ) ) ) ).unwrap();

  let result = Pipeline::new( registry ).process_command_simple( ".ok" );
  assert!( result.success && result.error_data.is_none() );
}
