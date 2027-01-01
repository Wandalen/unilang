//!
//! Tests for JSON conversions of values and errors (feature `json_parser`).
//!
//! `value_to_json` is `json_to_value`'s counterpart: a value converted to JSON and back with
//! its kind is the same value, for every kind, and JSON numbers follow JSON Schema's model.
//! `ErrorData::to_json` is the error envelope JSON projections report.
//!
//! All tests use real implementations without mocking.

use serde_json::json;
use unilang::data::{ ErrorCode, ErrorData, Kind };
use unilang::types::{ json_to_value, parse_value, value_to_json, Value };

/// One value of each kind, written as argument text, with the JSON it converts to.
fn samples() -> Vec< ( &'static str, &'static str, serde_json::Value ) >
{
  vec!
  [
    ( "String", "plain text", json!( "plain text" ) ),
    ( "Integer", "-42", json!( -42 ) ),
    ( "Float", "2.5", json!( 2.5 ) ),
    ( "Boolean", "true", json!( true ) ),
    ( "Path", "dir/file.txt", json!( "dir/file.txt" ) ),
    ( "Enum(fit,fill)", "fill", json!( "fill" ) ),
    ( "Url", "https://example.com/a?b=c", json!( "https://example.com/a?b=c" ) ),
    ( "DateTime", "2026-12-31T23:59:00+02:00", json!( "2026-12-31T23:59:00+02:00" ) ),
    ( "Pattern", "^a+$", json!( "^a+$" ) ),
    ( "List(Integer)", "1,2,3", json!( [ 1, 2, 3 ] ) ),
    ( "Map(String,Integer)", "a=1", json!( { "a" : 1 } ) ),
    ( "JsonString", r#"{"nested":[1,2]}"#, json!( { "nested" : [ 1, 2 ] } ) ),
    ( "Object", r#"{"any":"thing"}"#, json!( { "any" : "thing" } ) ),
    ( "Bytes", "aGk=", json!( "aGk=" ) ),
    ( "Nullable(Integer)", "null", json!( null ) ),
    ( "Union(Integer,Boolean)", "false", json!( false ) ),
    ( "Record(name:String,count?:Integer)", r#"{"name":"x","count":2}"#, json!( { "name" : "x", "count" : 2 } ) ),
  ]
}

#[ test ]
fn values_convert_to_json_and_back_unchanged()
{
  for ( kind_text, argument_text, expected_json ) in samples()
  {
    let kind : Kind = kind_text.parse().unwrap();
    let value = parse_value( argument_text, &kind ).unwrap_or_else( | error | panic!( "{kind_text}: {}", error.reason ) );

    let json = value_to_json( &value );

    assert_eq!( json, expected_json, "{kind_text}" );
    assert_eq!( json_to_value( &json, &kind ).unwrap(), value, "{kind_text} must convert back unchanged" );
  }
}

/// JSON Schema's `integer` takes a whole number written with a fraction, so a client that
/// validated its call against a published schema may send one.
#[ test ]
fn whole_numbers_with_fractions_are_integers_within_range()
{
  let integer = | json : serde_json::Value | json_to_value( &json, &Kind::Integer ).ok();

  assert_eq!( integer( json!( 5.0 ) ), Some( Value::Integer( 5 ) ) );
  assert_eq!( integer( json!( -0.0 ) ), Some( Value::Integer( 0 ) ) );
  assert_eq!( integer( json!( -9_223_372_036_854_775_808.0_f64 ) ), Some( Value::Integer( i64::MIN ) ) );
  assert_eq!( integer( json!( 5.5 ) ), None );
  assert_eq!( integer( json!( 9_223_372_036_854_775_808.0_f64 ) ), None, "2^63 is past i64::MAX" );
  assert_eq!( integer( json!( u64::MAX ) ), None );
  assert_eq!( integer( json!( 1e300 ) ), None );
}

#[ test ]
fn error_envelope_carries_code_message_and_details_only()
{
  let cause = ErrorData::new( ErrorCode::InternalError, "disk full".to_string() );
  let error = ErrorData::with_source( ErrorCode::custom( "storage.QUOTA" ).unwrap(), "over quota".to_string(), cause )
    .with_details( Value::List( vec![ Value::Integer( 7 ) ] ) );

  assert_eq!( error.to_json(), json!( { "code" : "storage.QUOTA", "message" : "over quota", "details" : [ 7 ] } ) );
  assert_eq!(
    ErrorData::new( ErrorCode::CommandNotFound, "no such command".to_string() ).to_json(),
    json!( { "code" : "UNILANG_COMMAND_NOT_FOUND", "message" : "no such command" } ),
  );
}
