//! A `Kind` as JSON Schema, and back.

use serde_json::{ json, Map, Value };
use unilang::data::Kind;
use crate::error::SchemaError;

/// Holds a kind's text form at the root of its schema.
pub( crate ) const KIND_KEYWORD : &str = "x-unilang-kind";
/// Marks a sensitive value: a record field, an argument, or a whole output.
pub( crate ) const SENSITIVE_KEYWORD : &str = "x-unilang-sensitive";
/// Holds a map's key kind when it has record fields to describe.
const KEY_KEYWORD : &str = "x-unilang-key";

/// The JSON Schema (draft 2020-12) of `kind`'s JSON values, with the kind's text form under
/// `x-unilang-kind`, so `kind_from_schema` reads back the same kind.
///
/// The schema describes the JSON unilang converts to the kind (`unilang::types::json_to_value`),
/// no wider:
///
/// | Kind | Schema |
/// |------|--------|
/// | `String`, `Path`, `File`, `Directory` | `{"type":"string"}` |
/// | `Integer` / `Float` | `{"type":"integer","format":"int64"}` / `{"type":"number","format":"double"}` |
/// | `Boolean` | `{"type":"boolean"}` |
/// | `Enum(a,b)` | `{"type":"string","enum":["a","b"]}` |
/// | `Url` / `DateTime` / `Pattern` | `{"type":"string","format":"uri"}` / `"date-time"` / `"regex"` |
/// | `Bytes` | `{"type":"string","contentEncoding":"base64"}` |
/// | `JsonString` | `{}` — any JSON, kept as its text |
/// | `Object` | `{"type":"object"}` |
/// | `List(T)` | `{"type":"array","items":T}` |
/// | `Map(K,V)` | `{"type":"object","additionalProperties":V}` |
/// | `Nullable(T)` | `{"anyOf":[T,{"type":"null"}]}` |
/// | `Union(A,B)` | `{"anyOf":[A,B]}` |
/// | `Record(...)` | `{"type":"object","properties":…,"required":…,"additionalProperties":false}` |
///
/// A record field's description becomes its property's `description`, and a sensitive field
/// carries `"x-unilang-sensitive": true`. Delimiters and a map's key kind have no JSON
/// meaning; the `x-unilang-kind` text keeps them, and `x-unilang-key` the details of
/// record fields in a key kind.
///
/// # Examples
///
/// ```rust
/// use unilang::data::Kind;
///
/// let kind : Kind = "List(Record(name:String,age?:Integer))".parse().unwrap();
/// let schema = unilang_schema::kind_schema( &kind );
///
/// assert_eq!( schema[ "items" ][ "required" ], serde_json::json!( [ "name" ] ) );
/// assert_eq!( unilang_schema::kind_from_schema( &schema ).unwrap(), kind );
/// ```
#[ must_use ]
pub fn kind_schema( kind : &Kind ) -> Value
{
  Value::Object( kind_schema_map( kind ) )
}

/// `kind_schema` as a map, for callers adding keywords next to it.
pub( crate ) fn kind_schema_map( kind : &Kind ) -> Map< String, Value >
{
  let mut schema = shape( kind );
  schema.insert( KIND_KEYWORD.to_string(), Value::String( kind.to_string() ) );
  schema
}

fn shape( kind : &Kind ) -> Map< String, Value >
{
  let schema = match kind
  {
    Kind::String | Kind::Path | Kind::File | Kind::Directory => json!( { "type" : "string" } ),
    Kind::Integer => json!( { "type" : "integer", "format" : "int64" } ),
    Kind::Float => json!( { "type" : "number", "format" : "double" } ),
    Kind::Boolean => json!( { "type" : "boolean" } ),
    Kind::Enum( choices ) => json!( { "type" : "string", "enum" : choices } ),
    Kind::Url => json!( { "type" : "string", "format" : "uri" } ),
    Kind::DateTime => json!( { "type" : "string", "format" : "date-time" } ),
    Kind::Pattern => json!( { "type" : "string", "format" : "regex" } ),
    Kind::Bytes => json!( { "type" : "string", "contentEncoding" : "base64" } ),
    Kind::JsonString => json!( {} ),
    Kind::Object => json!( { "type" : "object" } ),
    Kind::List( item, _ ) => json!( { "type" : "array", "items" : shape( item ) } ),
    Kind::Map( key, value, .. ) =>
    {
      let mut map = json!( { "type" : "object", "additionalProperties" : shape( value ) } );
      // JSON keys are plain strings, so the key kind constrains nothing; its text sits in
      // `x-unilang-kind`, and a record in it keeps its field details here.
      if holds_record( key )
      {
        map[ KEY_KEYWORD ] = Value::Object( shape( key ) );
      }
      map
    },
    Kind::Nullable( inner ) => json!( { "anyOf" : [ shape( inner ), { "type" : "null" } ] } ),
    Kind::Union( members ) => json!( { "anyOf" : members.iter().map( shape ).collect::< Vec< _ > >() } ),
    Kind::Record( fields ) =>
    {
      let properties : Map< String, Value > = fields.iter().map( | field |
      {
        let mut property = shape( &field.kind );
        if !field.description.is_empty()
        {
          property.insert( "description".to_string(), Value::String( field.description.clone() ) );
        }
        if field.sensitive
        {
          property.insert( SENSITIVE_KEYWORD.to_string(), Value::Bool( true ) );
        }
        ( field.name.clone(), Value::Object( property ) )
      }).collect();
      let required : Vec< &str > = fields.iter().filter( | field | !field.optional ).map( | field | field.name.as_str() ).collect();
      let mut record = json!( { "type" : "object", "properties" : properties, "additionalProperties" : false } );
      if !required.is_empty()
      {
        record[ "required" ] = json!( required );
      }
      record
    },
  };
  match schema
  {
    Value::Object( map ) => map,
    _ => unreachable!( "every schema above is an object" ),
  }
}

fn holds_record( kind : &Kind ) -> bool
{
  match kind
  {
    Kind::Record( _ ) => true,
    Kind::List( item, _ ) | Kind::Nullable( item ) => holds_record( item ),
    Kind::Map( key, value, .. ) => holds_record( key ) || holds_record( value ),
    Kind::Union( members ) => members.iter().any( holds_record ),
    _ => false,
  }
}

/// Reads back the kind `kind_schema` wrote: its shape from the `x-unilang-kind` text, and
/// what the text doesn't carry — record field descriptions and sensitivity — from the schema.
///
/// # Errors
///
/// A `SchemaError` when `schema` has no `x-unilang-kind` text, so it wasn't written by this
/// crate, or the text isn't a kind.
pub fn kind_from_schema( schema : &Value ) -> Result< Kind, SchemaError >
{
  let text = schema.get( KIND_KEYWORD ).and_then( Value::as_str ).ok_or_else( || SchemaError::new( format!(
    "the schema has no '{KIND_KEYWORD}' text, so it wasn't written by unilang_schema"
  )))?;
  let kind : Kind = text.parse().map_err( | error | SchemaError::new( format!( "'{KIND_KEYWORD}' isn't a kind: {error}" ) ) )?;
  Ok( overlay( kind, schema ) )
}

/// Restores record field descriptions and sensitivity into `kind`, walking `schema` along
/// the positions `shape` put each nested kind at.
fn overlay( kind : Kind, schema : &Value ) -> Kind
{
  match kind
  {
    Kind::Record( fields ) => Kind::Record( fields.into_iter().map( | mut field |
    {
      if let Some( property ) = schema.get( "properties" ).and_then( | properties | properties.get( &field.name ) )
      {
        field.description = property.get( "description" ).and_then( Value::as_str ).unwrap_or_default().to_string();
        field.sensitive = property.get( SENSITIVE_KEYWORD ) == Some( &Value::Bool( true ) );
        field.kind = overlay( field.kind, property );
      }
      field
    }).collect() ),
    Kind::List( item, delimiter ) => Kind::List( Box::new( overlay( *item, &schema[ "items" ] ) ), delimiter ),
    Kind::Map( key, value, entry, key_value ) => Kind::Map(
      Box::new( overlay( *key, &schema[ KEY_KEYWORD ] ) ),
      Box::new( overlay( *value, &schema[ "additionalProperties" ] ) ),
      entry,
      key_value,
    ),
    Kind::Nullable( inner ) => Kind::Nullable( Box::new( overlay( *inner, &schema[ "anyOf" ][ 0 ] ) ) ),
    Kind::Union( members ) => Kind::Union( members.into_iter().enumerate()
      .map( | ( index, member ) | overlay( member, &schema[ "anyOf" ][ index ] ) )
      .collect() ),
    other => other,
  }
}
