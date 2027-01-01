//! # Types
//!
//! This module defines the parsing and validation logic for the various argument types (`kind`) supported by `unilang`.
//! It is responsible for converting raw string inputs from the command line into strongly-typed Rust values.

/// Internal namespace.
mod private
{
  use crate::data::Kind;
  #[ cfg( feature = "json_parser" ) ]
  use crate::data::FieldDefinition;
  use base64::Engine as _;
  use std::path::PathBuf; // Removed `Path`
  // Removed strs_tools dependencies - using standard Rust string operations
  use url::Url;
  use chrono::{DateTime, FixedOffset};
  use regex::Regex;
  use core::fmt;
  use std::collections::HashMap; // Added for Map Value
  #[ cfg( feature = "json_parser" ) ]
  use serde_json; // Added for JsonString and Object Value

/// Represents a parsed and validated value of a specific kind.
#[ derive( Debug, Clone ) ]
pub enum Value
{
  /// A sequence of characters.
  String( String ),
  /// A whole number.
  Integer( i64 ),
  /// A floating-point number.
  Float( f64 ),
  /// A true or false value.
  Boolean( bool ),
  /// A URI representing a file system path.
  Path( PathBuf ),
  /// A `Path` that must point to a file.
  File( PathBuf ),
  /// A `Path` that must point to a directory.
  Directory( PathBuf ),
  /// A string that must be one of the predefined, case-sensitive choices.
  Enum( String ),
  /// A Uniform Resource Locator.
  Url( Url ),
  /// A date and time.
  DateTime( DateTime< FixedOffset > ),
  /// A regular expression pattern string.
  Pattern( Regex ),
  /// A list of elements of a specified `Type`.
  List( Vec< Value > ),
  /// A key-value map.
  Map( HashMap< String, Value > ),
  /// A JSON string.
  JsonString( String ),
  /// A JSON object.
  /// **Requires feature**: `json_parser`
  #[ cfg( feature = "json_parser" ) ]
  Object( serde_json::Value ),
  /// Binary data (`Kind::Bytes`), decoded from base64.
  Bytes( Vec< u8 > ),
  /// No value (`Kind::Nullable`).
  Null,
  /// A record's fields by name (`Kind::Record`); an optional field that wasn't given is absent.
  Record( HashMap< String, Value > ),
}

impl Value
{
  /// Returns a reference to the inner `i64` if the value is `Integer`, otherwise `None`.
  #[ must_use ]
  pub fn as_integer( &self ) -> Option< &i64 >
  {
    if let Self::Integer( v ) = self
    {
      Some( v )
    }
    else
    {
      None
    }
  }

  /// Returns a reference to the inner `PathBuf` if the value is `Path`, `File`, or `Directory`, otherwise `None`.
  #[ must_use ]
  pub fn as_path( &self ) -> Option< &PathBuf >
  {
    match self
    {
      Self::Path( v ) | Self::File( v ) | Self::Directory( v ) => Some( v ),
      _ => None,
    }
  }
}

impl PartialEq for Value
{
  fn eq( &self, other : &Self ) -> bool
  {
    match ( self, other )
    {
      ( Self::String( l ), Self::String( r ) ) | ( Self::Enum( l ), Self::Enum( r ) ) | ( Self::JsonString( l ), Self::JsonString( r ) ) => l == r, // Merged match arms
      ( Self::Integer( l ), Self::Integer( r ) ) => l == r,
      ( Self::Float( l ), Self::Float( r ) ) => l == r,
      ( Self::Boolean( l ), Self::Boolean( r ) ) => l == r,
      ( Self::Path( l ), Self::Path( r ) ) | ( Self::File( l ), Self::File( r ) ) | ( Self::Directory( l ), Self::Directory( r ) ) => l == r, // Merged match arms
      ( Self::Url( l ), Self::Url( r ) ) => l == r,
      ( Self::DateTime( l ), Self::DateTime( r ) ) => l == r,
      ( Self::Pattern( l ), Self::Pattern( r ) ) => l.as_str() == r.as_str(),
      ( Self::List( l ), Self::List( r ) ) => l == r,
      ( Self::Map( l ), Self::Map( r ) ) | ( Self::Record( l ), Self::Record( r ) ) => l == r,
      #[ cfg( feature = "json_parser" ) ]
      ( Self::Object( l ), Self::Object( r ) ) => l == r,
      ( Self::Bytes( l ), Self::Bytes( r ) ) => l == r,
      ( Self::Null, Self::Null ) => true,
      _ => false,
    }
  }
}

impl fmt::Display for Value
{
  fn fmt( &self, f : &mut fmt::Formatter< '_ > ) -> fmt::Result
  {
    match self
    {
      Value::String( s ) | Value::Enum( s ) | Value::JsonString( s ) => write!( f, "{s}" ), // Merged match arms
      Value::Integer( i ) => write!( f, "{i}" ),
      Value::Float( fl ) => write!( f, "{fl}" ),
      Value::Boolean( b ) => write!( f, "{b}" ),
      Value::Path( p ) | Value::File( p ) | Value::Directory( p ) => write!( f, "{}", p.to_string_lossy() ),
      Value::Url( u ) => write!( f, "{u}" ),
      Value::DateTime( dt ) => write!( f, "{}", dt.to_rfc3339() ),
      Value::Pattern( r ) => write!( f, "{}", r.as_str() ),
      Value::List( l ) => write!( f, "{l:?}" ),
      Value::Map( m ) | Value::Record( m ) => write!( f, "{m:?}" ),
      #[ cfg( feature = "json_parser" ) ]
      Value::Object( o ) => write!( f, "{o}" ),
      Value::Bytes( bytes ) => f.write_str( &base64::engine::general_purpose::STANDARD.encode( bytes ) ),
      Value::Null => f.write_str( "null" ),
    }
  }
}

/// An error that can occur during type parsing or validation.
#[ derive( Debug, Clone, PartialEq, Eq ) ]
pub struct TypeError
{
  /// The expected kind of the value.
  pub expected_kind : Kind,
  /// A message describing the reason for the failure.
  pub reason : String,
}

/// Parses a raw string input into a `Value` based on the specified `Kind`.
///
/// # Errors
///
/// Returns a `TypeError` if the input string cannot be parsed into the
/// specified `Kind` or if it fails validation for that `Kind`.
pub fn parse_value( input : &str, kind : &Kind ) -> Result< Value, TypeError >
{
  match kind
  {
    Kind::String | Kind::Integer | Kind::Float | Kind::Boolean | Kind::Enum( _ ) => parse_primitive_value( input, kind ),
    Kind::Path | Kind::File | Kind::Directory => parse_path_value( input, kind ),
    Kind::Url | Kind::DateTime | Kind::Pattern => parse_url_datetime_pattern_value( input, kind ),
    Kind::List( .. ) => parse_list_value( input, kind ),
    Kind::Map( .. ) => parse_map_value( input, kind ),
    Kind::Bytes => base64::engine::general_purpose::STANDARD.decode( input.trim() ).map( Value::Bytes ).map_err( | error | TypeError
    {
      expected_kind : kind.clone(),
      reason : format!( "expected standard, padded base64: {error}" ),
    }),
    Kind::Nullable( _ ) if input.trim() == "null" => Ok( Value::Null ),
    Kind::Nullable( inner ) => parse_value( input, inner ),
    Kind::Union( members ) => parse_union_value( input, kind, members ),
    #[ cfg( feature = "json_parser" ) ]
    Kind::JsonString | Kind::Object | Kind::Record( _ ) => parse_json_value( input, kind ),
    #[ cfg( not( feature = "json_parser" ) ) ]
    Kind::JsonString | Kind::Object | Kind::Record( _ ) => Err( TypeError {
      expected_kind: kind.clone(),
      reason: "JSON support requires the 'json_parser' feature".to_string(),
    }),
  }
}

/// A union's value is the first member's parse that succeeds.
fn parse_union_value( input : &str, kind : &Kind, members : &[ Kind ] ) -> Result< Value, TypeError >
{
  let mut reasons = Vec::new();
  for member in members
  {
    match parse_value( input, member )
    {
      Ok( value ) => return Ok( value ),
      Err( error ) => reasons.push( format!( "not {member}: {}", error.reason ) ),
    }
  }
  Err( TypeError { expected_kind : kind.clone(), reason : reasons.join( "; " ) } )
}

/// `true` for item kinds whose values are JSON objects, which a list takes as one JSON array
/// (`[{...},{...}]`) rather than delimiter-separated text.
#[ cfg( feature = "json_parser" ) ]
fn takes_json_items( kind : &Kind ) -> bool
{
  match kind
  {
    Kind::Record( _ ) | Kind::Object => true,
    Kind::Nullable( inner ) => takes_json_items( inner ),
    Kind::Union( members ) => members.iter().any( takes_json_items ),
    _ => false,
  }
}

fn parse_primitive_value( input : &str, kind : &Kind ) -> Result< Value, TypeError >
{
  match kind
  {
    Kind::String => Ok( Value::String( input.to_string() ) ),
    Kind::Integer => input.parse::< i64 >().map( Value::Integer ).map_err( | e | TypeError
    {
      expected_kind: kind.clone(),
      reason: e.to_string(),
    }),
    Kind::Float => input.parse::< f64 >().map( Value::Float ).map_err( | e | TypeError
    {
      expected_kind: kind.clone(),
      reason: e.to_string(),
    }),
    Kind::Boolean => match input.to_lowercase().as_str() {
      "true" | "1" | "yes" => Ok(Value::Boolean(true)),
      "false" | "0" | "no" => Ok(Value::Boolean(false)),
      _ => Err(TypeError {
        expected_kind: kind.clone(),
        reason: "Invalid boolean value".to_string(),
      }),
    },
    Kind::Enum(choices) => {
      if choices.contains(&input.to_string()) {
        Ok(Value::Enum(input.to_string()))
      } else {
        Err(TypeError {
          expected_kind: kind.clone(),
          reason: format!("Value '{input}' is not one of the allowed choices: {choices:?}"),
        })
      }
    }
    _ => unreachable!("Called parse_primitive_value with non-primitive kind: {:?}", kind),
  }
}

fn parse_path_value( input : &str, kind : &Kind ) -> Result< Value, TypeError >
{
  if input.is_empty() {
    return Err(TypeError {
      expected_kind: kind.clone(),
      reason: "Path cannot be empty".to_string(),
    });
  }
  let path = PathBuf::from(input);
  match kind {
    Kind::Path => Ok(Value::Path(path)),
    Kind::File => {
      #[ cfg( not( target_arch = "wasm32" ) ) ]
      {
        if path.is_file() {
          Ok(Value::File(path))
        } else if path.is_dir() {
          Err(TypeError {
            expected_kind: kind.clone(),
            reason: "Expected a file, but found a directory".to_string(),
          })
        } else {
          Err(TypeError {
            expected_kind: kind.clone(),
            reason: format!("File not found at path: {input}"),
          })
        }
      }
      #[ cfg( target_arch = "wasm32" ) ]
      {
        // WebAssembly fallback: accept paths without filesystem validation
        Ok(Value::File(path))
      }
    }
    Kind::Directory => {
      #[ cfg( not( target_arch = "wasm32" ) ) ]
      {
        if path.is_dir() {
          Ok(Value::Directory(path))
        } else if path.is_file() {
          Err(TypeError {
            expected_kind: kind.clone(),
            reason: "Expected a directory, but found a file".to_string(),
          })
        } else {
          Err(TypeError {
            expected_kind: kind.clone(),
            reason: format!("Directory not found at path: {input}"),
          })
        }
      }
      #[ cfg( target_arch = "wasm32" ) ]
      {
        // WebAssembly fallback: accept paths without filesystem validation
        Ok(Value::Directory(path))
      }
    }
    _ => unreachable!("Called parse_path_value with non-path kind: {:?}", kind),
  }
}

fn parse_url_datetime_pattern_value( input : &str, kind : &Kind ) -> Result< Value, TypeError >
{
  match kind {
    Kind::Url => Url::parse(input).map(Value::Url).map_err(|e| TypeError {
      expected_kind: kind.clone(),
      reason: e.to_string(),
    }),
    Kind::DateTime => DateTime::parse_from_rfc3339(input)
      .map(Value::DateTime)
      .map_err(|e| TypeError {
        expected_kind: kind.clone(),
        reason: e.to_string(),
      }),
    Kind::Pattern => Regex::new(input).map(Value::Pattern).map_err(|e| TypeError {
      expected_kind: kind.clone(),
      reason: e.to_string(),
    }),
    _ => unreachable!("Called parse_url_datetime_pattern_value with unsupported kind: {:?}", kind),
  }
}

fn parse_list_value( input : &str, kind : &Kind ) -> Result< Value, TypeError >
{
  let Kind::List(item_kind, delimiter_opt) = kind else {
    unreachable!("Called parse_list_value with non-list kind: {:?}", kind)
  };

  if input.is_empty() {
    return Ok(Value::List(Vec::new()));
  }
  #[ cfg( feature = "json_parser" ) ]
  if takes_json_items( item_kind ) && input.trim_start().starts_with( '[' )
  {
    let json = serde_json::from_str::< serde_json::Value >( input ).map_err( | error | TypeError
    {
      expected_kind : kind.clone(),
      reason : format!( "Invalid JSON: {error}" ),
    })?;
    return json_to_value( &json, kind );
  }
  let delimiter = delimiter_opt.unwrap_or(',');
  // Use standard Rust string splitting for better performance
  let parts: Vec<String> = input
    .split(delimiter)
    .map(|s| s.trim().to_string())
    .filter(|s| !s.is_empty())
    .collect();
  let mut parsed_items = Vec::new();
  for part in parts {
    parsed_items.push(parse_value(&part, item_kind)?);
  }
  Ok(Value::List(parsed_items))
}

fn parse_map_value( input : &str, kind : &Kind ) -> Result< Value, TypeError >
{
  let Kind::Map(_key_kind, value_kind, entry_delimiter_opt, kv_delimiter_opt) = kind else {
    unreachable!("Called parse_map_value with non-map kind: {:?}", kind)
  };

  if input.is_empty() {
    return Ok(Value::Map(HashMap::new()));
  }
  let entry_delimiter = entry_delimiter_opt.unwrap_or(',');
  let kv_delimiter = kv_delimiter_opt.unwrap_or('=');
  // Use standard Rust string splitting for map entries  
  let entries: Vec<String> = input
    .split(entry_delimiter)
    .map(|s| s.trim().to_string())
    .filter(|s| !s.is_empty())
    .collect();
  let mut parsed_map = HashMap::new();
  for entry in entries {
    // Use standard Rust splitting for key-value pairs
    let parts: Vec<String> = entry
      .splitn(2, kv_delimiter) // splitn limits to 2 parts maximum
      .map(|s| s.trim().to_string())
      .filter(|s| !s.is_empty())
      .collect();
    if parts.len() != 2 {
      return Err(TypeError {
        expected_kind: kind.clone(),
        reason: format!("Invalid map entry: '{entry}'. Expected 'key{kv_delimiter}value'"),
      });
    }
    let key_str = &parts[0];
    let value_str = &parts[1];

    // For simplicity, map keys are always String for now.
    // A more robust solution would parse key_kind.
    let parsed_key = key_str.clone();
    let parsed_value = parse_value(value_str, value_kind)?;
    parsed_map.insert(parsed_key, parsed_value);
  }
  Ok(Value::Map(parsed_map))
}

#[ cfg( feature = "json_parser" ) ]
fn parse_json_value( input : &str, kind : &Kind ) -> Result< Value, TypeError >
{
  match kind {
    Kind::JsonString => {
      // Validate that it's a valid JSON string
      #[ cfg( all( feature = "simd-json", feature = "json_parser" ) ) ]
      {
        crate::simd_json_parser::SIMDJsonParser::parse_to_serde_value( input ).map_err( |e| TypeError {
          expected_kind: kind.clone(),
          reason: e.reason,
        })?;
      }
      #[ cfg( not( all( feature = "simd-json", feature = "json_parser" ) ) ) ]
      {
        let _ = serde_json::from_str::<serde_json::Value>( input ).map_err( |e| TypeError {
          expected_kind: kind.clone(),
          reason: format!( "Invalid JSON: {}", e ),
        })?;
      }
      Ok( Value::JsonString( input.to_string() ) )
    }
    Kind::Object => {
      #[ cfg( all( feature = "simd-json", feature = "json_parser" ) ) ]
      {
        crate::simd_json_parser::SIMDJsonParser::parse_to_serde_value( input )
          .map( Value::Object )
          .map_err( |e| TypeError {
            expected_kind: kind.clone(),
            reason: e.reason,
          })
      }
      #[ cfg( not( all( feature = "simd-json", feature = "json_parser" ) ) ) ]
      {
        serde_json::from_str::<serde_json::Value>( input )
          .map( Value::Object )
          .map_err( |e| TypeError {
            expected_kind: kind.clone(),
            reason: format!( "Invalid JSON: {}", e ),
          })
      }
    }
    Kind::Record( _ ) =>
    {
      let json = serde_json::from_str::< serde_json::Value >( input ).map_err( | error | TypeError
      {
        expected_kind : kind.clone(),
        reason : format!( "Invalid JSON: {error}" ),
      })?;
      json_to_value( &json, kind )
    }
    _ => unreachable!( "Called parse_json_value with non-JSON kind: {:?}", kind ),
  }
}

/// Names a JSON value's type, so mismatch messages never echo the value itself.
#[ cfg( feature = "json_parser" ) ]
fn json_type_name( json : &serde_json::Value ) -> &'static str
{
  match json
  {
    serde_json::Value::Null => "null",
    serde_json::Value::Bool( _ ) => "a boolean",
    serde_json::Value::Number( _ ) => "a number",
    serde_json::Value::String( _ ) => "a string",
    serde_json::Value::Array( _ ) => "an array",
    serde_json::Value::Object( _ ) => "an object",
  }
}

/// Converts a parsed JSON value to the `Value` of `kind` — `parse_value`'s counterpart for
/// structured input — recursing through lists, maps, records, nullables and unions. A JSON
/// string standing for a scalar (a path, a URL, an enum choice, base64 bytes) is parsed
/// exactly as argument text is; anything else must already have the kind's JSON shape.
/// Numbers follow JSON Schema: a whole number written with a fraction (`5.0`) is an
/// integer, within `i64`'s range.
///
/// # Errors
///
/// A `TypeError` naming the expected kind and the JSON type found, never the value itself.
#[ cfg( feature = "json_parser" ) ]
pub fn json_to_value( json : &serde_json::Value, kind : &Kind ) -> Result< Value, TypeError >
{
  use serde_json::Value as Json;

  let mismatch = || TypeError { expected_kind : kind.clone(), reason : format!( "expected {kind}, found {}", json_type_name( json ) ) };
  match ( kind, json )
  {
    ( Kind::Nullable( _ ), Json::Null ) => Ok( Value::Null ),
    ( Kind::Nullable( inner ), _ ) => json_to_value( json, inner ),
    ( Kind::Union( members ), _ ) => members.iter().find_map( | member | json_to_value( json, member ).ok() ).ok_or_else( mismatch ),
    ( Kind::Integer, Json::Number( number ) ) => number.as_i64().or_else( || whole_number( number ) ).map( Value::Integer ).ok_or_else( mismatch ),
    ( Kind::Float, Json::Number( number ) ) => number.as_f64().map( Value::Float ).ok_or_else( mismatch ),
    ( Kind::Boolean, Json::Bool( flag ) ) => Ok( Value::Boolean( *flag ) ),
    ( Kind::JsonString, _ ) => Ok( Value::JsonString( json.to_string() ) ),
    ( Kind::Object, Json::Object( _ ) ) => Ok( Value::Object( json.clone() ) ),
    ( Kind::List( item, _ ), Json::Array( elements ) ) => elements.iter()
      .map( | element | json_to_value( element, item ) )
      .collect::< Result< Vec< _ >, _ > >()
      .map( Value::List ),
    ( Kind::Map( _, value_kind, .. ), Json::Object( entries ) ) => entries.iter()
      .map( | ( key, entry ) | json_to_value( entry, value_kind ).map( | value | ( key.clone(), value ) ) )
      .collect::< Result< HashMap< _, _ >, _ > >()
      .map( Value::Map ),
    ( Kind::Record( fields ), Json::Object( entries ) ) => record_from_json( fields, entries, kind ),
    ( Kind::String | Kind::Path | Kind::File | Kind::Directory | Kind::Url | Kind::DateTime | Kind::Pattern | Kind::Enum( _ ) | Kind::Bytes, Json::String( text ) ) =>
      parse_value( text, kind ),
    _ => Err( mismatch() ),
  }
}

/// A whole number written with a fraction (`5.0`) as an integer, if `i64` holds it: JSON
/// Schema's `integer` takes it, so a client validating against a published schema sends it.
#[ cfg( feature = "json_parser" ) ]
fn whole_number( number : &serde_json::Number ) -> Option< i64 >
{
  // -2^63 and 2^63: every whole f64 in between converts to i64 exactly.
  const LOWEST : f64 = -9_223_372_036_854_775_808.0;
  const BEYOND : f64 = 9_223_372_036_854_775_808.0;
  number.as_f64()
    .filter( | float | float.fract() == 0.0 && ( LOWEST..BEYOND ).contains( float ) )
    .map( | float | float as i64 )
}

/// Converts a `Value` to JSON — `json_to_value`'s counterpart: converting the result back
/// with the value's kind gives the same value. Text-shaped values (paths, URLs, date-times,
/// patterns, enum choices, base64 bytes) become their text form, lists arrays, maps and
/// records objects, and a JSON string the JSON it holds.
#[ cfg( feature = "json_parser" ) ]
#[ must_use ]
pub fn value_to_json( value : &Value ) -> serde_json::Value
{
  use serde_json::Value as Json;

  match value
  {
    Value::Integer( number ) => Json::from( *number ),
    Value::Float( number ) => Json::from( *number ),
    Value::Boolean( flag ) => Json::Bool( *flag ),
    Value::List( items ) => Json::Array( items.iter().map( value_to_json ).collect() ),
    Value::Map( entries ) | Value::Record( entries ) => Json::Object( entries.iter()
      .map( | ( key, entry ) | ( key.clone(), value_to_json( entry ) ) )
      .collect() ),
    Value::JsonString( text ) => serde_json::from_str( text ).unwrap_or_else( | _ | Json::String( text.clone() ) ),
    Value::Object( json ) => json.clone(),
    Value::Null => Json::Null,
    Value::String( _ ) | Value::Enum( _ ) | Value::Path( _ ) | Value::File( _ ) | Value::Directory( _ )
    | Value::Url( _ ) | Value::DateTime( _ ) | Value::Pattern( _ ) | Value::Bytes( _ ) => Json::String( value.to_string() ),
  }
}

/// Builds a record from a JSON object: every required field present, no undeclared field,
/// each value of its field's kind. A sensitive field's problem never shows its value.
#[ cfg( feature = "json_parser" ) ]
fn record_from_json( fields : &[ FieldDefinition ], entries : &serde_json::Map< String, serde_json::Value >, kind : &Kind ) -> Result< Value, TypeError >
{
  let error = | reason : String | TypeError { expected_kind : kind.clone(), reason };
  if let Some( undeclared ) = entries.keys().find( | key | !fields.iter().any( | field | &field.name == *key ) )
  {
    return Err( error( format!( "field '{undeclared}' isn't part of the record" ) ) );
  }
  let mut record = HashMap::new();
  for field in fields
  {
    match entries.get( &field.name )
    {
      None | Some( serde_json::Value::Null ) if field.optional => {},
      None => return Err( error( format!( "required field '{}' is missing", field.name ) ) ),
      Some( entry ) =>
      {
        let value = json_to_value( entry, &field.kind ).map_err( | problem | error( if field.sensitive
        {
          format!( "field '{}' isn't a valid {} (value redacted — sensitive field)", field.name, field.kind )
        }
        else
        {
          format!( "field '{}': {}", field.name, problem.reason )
        }))?;
        record.insert( field.name.clone(), value );
      },
    }
  }
  Ok( Value::Record( record ) )
}

}


mod_interface::mod_interface!
{
  exposed use private::Value;
  exposed use private::TypeError;
  exposed use private::parse_value;
  #[ cfg( feature = "json_parser" ) ]
  exposed use private::{ json_to_value, value_to_json };
  
  prelude use private::Value;
  prelude use private::TypeError;
  prelude use private::parse_value;
}
