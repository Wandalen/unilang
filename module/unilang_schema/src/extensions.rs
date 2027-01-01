//! Removing unilang's `x-unilang-*` keywords, for consumers that read standard JSON Schema only.

use serde_json::Value;

/// `schema` without its `x-unilang-*` keywords, at every level: what to hand a consumer
/// that reads standard JSON Schema only — a language model's tool definition, say, where the
/// extras cost tokens and aliases would offer names a JSON call doesn't take. The result
/// validates the same values; it just no longer reads back (`*_from_schema`).
///
/// Only keywords go: a record field or argument named like one stays, since property names
/// aren't keywords.
///
/// # Examples
///
/// ```rust
/// use unilang::data::{ ArgumentDefinition, Kind };
///
/// let width = ArgumentDefinition::former().name( "width" ).kind( Kind::Integer ).aliases( vec![ "w".into() ] ).end();
/// let schema = unilang_schema::strip_extensions( &unilang_schema::input_schema( &[ width ] ) );
///
/// assert_eq!( schema, serde_json::json!(
/// {
///   "type" : "object",
///   "properties" : { "width" : { "type" : "integer", "format" : "int64" } },
///   "required" : [ "width" ],
///   "additionalProperties" : false,
/// }));
/// ```
#[ must_use ]
pub fn strip_extensions( schema : &Value ) -> Value
{
  let Value::Object( keywords ) = schema else { return schema.clone() };
  Value::Object( keywords.iter()
    .filter( | ( keyword, _ ) | !keyword.starts_with( "x-unilang-" ) )
    .map( | ( keyword, value ) |
    {
      let value = match ( keyword.as_str(), value )
      {
        ( "properties", Value::Object( properties ) ) => Value::Object( properties.iter()
          .map( | ( name, property ) | ( name.clone(), strip_extensions( property ) ) )
          .collect() ),
        ( "anyOf" | "allOf" | "oneOf", Value::Array( schemas ) ) => Value::Array( schemas.iter().map( strip_extensions ).collect() ),
        ( "items" | "additionalProperties" | "not", subschema ) => strip_extensions( subschema ),
        ( _, other ) => other.clone(),
      };
      ( keyword.clone(), value )
    })
    .collect() )
}
