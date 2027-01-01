//! A command's output as JSON Schema, and back.

use serde_json::Value;
use unilang::data::OutputSchema;
use crate::error::SchemaError;
use crate::input_schema::{ flag, text };
use crate::kind_schema::{ kind_from_schema, kind_schema_map, SENSITIVE_KEYWORD };

/// The JSON Schema of a command's output: its kind's `kind_schema`, with the schema's
/// description as `description` and `"x-unilang-sensitive": true` when the whole output is
/// sensitive. `output_from_schema` reads back the same schema.
///
/// # Examples
///
/// ```rust
/// use unilang::data::{ Kind, OutputSchema };
///
/// let output = OutputSchema::new( "List(String)".parse::< Kind >().unwrap() ).with_description( "Matching names" );
/// let schema = unilang_schema::output_schema( &output );
///
/// assert_eq!( schema[ "type" ], "array" );
/// assert_eq!( schema[ "description" ], "Matching names" );
/// assert_eq!( unilang_schema::output_from_schema( &schema ).unwrap(), output );
/// ```
#[ must_use ]
pub fn output_schema( output : &OutputSchema ) -> Value
{
  let mut schema = kind_schema_map( &output.kind );
  if !output.description.is_empty()
  {
    schema.insert( "description".to_string(), Value::String( output.description.clone() ) );
  }
  if output.sensitive
  {
    schema.insert( SENSITIVE_KEYWORD.to_string(), Value::Bool( true ) );
  }
  Value::Object( schema )
}

/// Reads back the output schema `output_schema` wrote.
///
/// # Errors
///
/// A `SchemaError` when `schema` has no readable `x-unilang-kind` (see `kind_from_schema`).
pub fn output_from_schema( schema : &Value ) -> Result< OutputSchema, SchemaError >
{
  Ok( OutputSchema::new( kind_from_schema( schema )? )
    .with_description( text( schema, "description" ) )
    .with_sensitive( flag( schema, SENSITIVE_KEYWORD ) ) )
}
