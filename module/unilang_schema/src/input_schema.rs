//! A command's arguments as one JSON Schema object, and back.

use serde_json::{ json, Map, Value };
use unilang::data::{ ArgumentAttributes, ArgumentDefinition, Kind, ValidationRule };
use unilang::types::{ parse_value, value_to_json };
use crate::error::SchemaError;
use crate::kind_schema::{ kind_from_schema, kind_schema_map, SENSITIVE_KEYWORD };

const ORDER_KEYWORD : &str = "x-unilang-order";
const MULTIPLE_KEYWORD : &str = "x-unilang-multiple";
const DEFAULT_KEYWORD : &str = "x-unilang-default";
const INTERACTIVE_KEYWORD : &str = "x-unilang-interactive";
const VALIDATION_KEYWORD : &str = "x-unilang-validation";
const ALIASES_KEYWORD : &str = "x-unilang-aliases";
const TAGS_KEYWORD : &str = "x-unilang-tags";

/// The JSON Schema of a call's arguments object — what `Pipeline::process_json_command`
/// takes: one property per argument under its canonical name, the non-optional ones
/// `required`, nothing else allowed. `input_from_schema` reads back the same arguments.
///
/// Each property is the argument's `kind_schema` — an array of them for a `multiple`
/// argument — with:
///
/// - `title` and `description` from the argument's hint and description;
/// - `default`, the parsed default as JSON, for an optional argument; `x-unilang-default`
///   keeps the text;
/// - `writeOnly` and `x-unilang-sensitive` for a sensitive argument, `x-unilang-interactive`
///   for an interactive one;
/// - `minimum`, `maximum`, `minLength`, `maxLength`, `pattern`, `minItems`, `maxItems` for
///   the validation rules JSON Schema shares, and every rule as text under
///   `x-unilang-validation`. JSON Schema counts a string's length in characters where
///   unilang counts UTF-8 bytes, so text outside ASCII can fit `maxLength` and still fail
///   the rule;
/// - `x-unilang-aliases` and `x-unilang-tags`. Aliases are for command text: JSON calls
///   take canonical names only.
///
/// `x-unilang-order` lists the arguments in declaration order, which positional binding
/// depends on and a JSON object doesn't keep.
///
/// # Examples
///
/// ```rust
/// use unilang::data::{ ArgumentAttributes, ArgumentDefinition, Kind, ValidationRule };
///
/// let width = ArgumentDefinition::former()
///   .name( "width" )
///   .kind( Kind::Integer )
///   .validation_rules( vec![ ValidationRule::Min( 1.0 ) ] )
///   .end();
/// let mode = ArgumentDefinition::former()
///   .name( "mode" )
///   .kind( Kind::Enum( vec![ "fit".into(), "fill".into() ] ) )
///   .attributes( ArgumentAttributes { optional : true, default : Some( "fit".into() ), ..Default::default() } )
///   .end();
///
/// let schema = unilang_schema::input_schema( &[ width, mode ] );
///
/// assert_eq!( schema[ "required" ], serde_json::json!( [ "width" ] ) );
/// assert_eq!( schema[ "properties" ][ "width" ][ "minimum" ], 1 );
/// assert_eq!( schema[ "properties" ][ "mode" ][ "default" ], "fit" );
/// assert_eq!( unilang_schema::input_from_schema( &schema ).unwrap()[ 1 ].attributes.default.as_deref(), Some( "fit" ) );
/// ```
#[ must_use ]
pub fn input_schema( arguments : &[ ArgumentDefinition ] ) -> Value
{
  let properties : Map< String, Value > = arguments.iter()
    .map( | argument | ( argument.name.clone(), argument_schema( argument ) ) )
    .collect();
  let order : Vec< &str > = arguments.iter().map( | argument | argument.name.as_str() ).collect();
  let required : Vec< &str > = arguments.iter()
    .filter( | argument | !argument.attributes.optional )
    .map( | argument | argument.name.as_str() )
    .collect();
  let mut schema = json!( { "type" : "object", "properties" : properties, "additionalProperties" : false, ORDER_KEYWORD : order } );
  if !required.is_empty()
  {
    schema[ "required" ] = json!( required );
  }
  schema
}

fn argument_schema( argument : &ArgumentDefinition ) -> Value
{
  let attributes = &argument.attributes;
  let mut schema = if attributes.multiple
  {
    let mut list = Map::new();
    list.insert( "type".to_string(), json!( "array" ) );
    list.insert( "items".to_string(), Value::Object( kind_schema_map( &argument.kind ) ) );
    list.insert( MULTIPLE_KEYWORD.to_string(), Value::Bool( true ) );
    list
  }
  else
  {
    kind_schema_map( &argument.kind )
  };
  insert_text( &mut schema, "title", &argument.hint );
  insert_text( &mut schema, "description", &argument.description );
  if let Some( default ) = &attributes.default
  {
    schema.insert( DEFAULT_KEYWORD.to_string(), Value::String( default.clone() ) );
    // A multiple argument's default binds as one value, not a list, so it has no JSON form.
    if attributes.optional && !attributes.multiple
    {
      if let Ok( value ) = parse_value( default, &argument.kind )
      {
        schema.insert( "default".to_string(), value_to_json( &value ) );
      }
    }
  }
  if attributes.sensitive
  {
    schema.insert( "writeOnly".to_string(), Value::Bool( true ) );
    schema.insert( SENSITIVE_KEYWORD.to_string(), Value::Bool( true ) );
  }
  if attributes.interactive
  {
    schema.insert( INTERACTIVE_KEYWORD.to_string(), Value::Bool( true ) );
  }
  insert_rules( &mut schema, argument );
  insert_list( &mut schema, ALIASES_KEYWORD, &argument.aliases );
  insert_list( &mut schema, TAGS_KEYWORD, &argument.tags );
  Value::Object( schema )
}

/// What a validation rule checks: unilang applies each rule to the bound value as a whole.
#[ derive( Clone, Copy ) ]
enum Checked
{
  Number,
  Text,
  Items,
  Other,
}

fn insert_rules( schema : &mut Map< String, Value >, argument : &ArgumentDefinition )
{
  if argument.validation_rules.is_empty()
  {
    return;
  }
  let checked = match &argument.kind
  {
    _ if argument.attributes.multiple => Checked::Items,
    Kind::Integer | Kind::Float => Checked::Number,
    Kind::String => Checked::Text,
    Kind::List( .. ) => Checked::Items,
    _ => Checked::Other,
  };
  for rule in &argument.validation_rules
  {
    match ( checked, rule )
    {
      ( Checked::Number, ValidationRule::Min( bound ) ) => tighten( schema, "minimum", number( *bound ), true ),
      ( Checked::Number, ValidationRule::Max( bound ) ) => tighten( schema, "maximum", number( *bound ), false ),
      ( Checked::Text, ValidationRule::MinLength( length ) ) => tighten( schema, "minLength", Some( json!( length ) ), true ),
      ( Checked::Text, ValidationRule::MaxLength( length ) ) => tighten( schema, "maxLength", Some( json!( length ) ), false ),
      ( Checked::Text, ValidationRule::Pattern( pattern ) ) => insert_pattern( schema, pattern ),
      ( Checked::Items, ValidationRule::MinLength( count ) | ValidationRule::MinItems( count ) ) => tighten( schema, "minItems", Some( json!( count ) ), true ),
      ( Checked::Items, ValidationRule::MaxLength( count ) ) => tighten( schema, "maxItems", Some( json!( count ) ), false ),
      _ => {},
    }
  }
  let texts : Vec< String > = argument.validation_rules.iter().map( ToString::to_string ).collect();
  schema.insert( VALIDATION_KEYWORD.to_string(), json!( texts ) );
}

/// A bound as a JSON number: whole numbers without a fraction, so an integer argument
/// reads `"minimum": 1`; nothing for a bound JSON can't hold (NaN, infinities).
fn number( bound : f64 ) -> Option< Value >
{
  if bound.fract() == 0.0 && bound.abs() < 9.0e15
  {
    Some( json!( bound as i64 ) )
  }
  else
  {
    serde_json::Number::from_f64( bound ).map( Value::Number )
  }
}

/// Sets `keyword` to `bound`, keeping the stricter of two bounds: the larger for a lower
/// bound, the smaller for an upper one.
fn tighten( schema : &mut Map< String, Value >, keyword : &str, bound : Option< Value >, lower : bool )
{
  let Some( bound ) = bound else { return };
  let stricter = match ( schema.get( keyword ).and_then( Value::as_f64 ), bound.as_f64() )
  {
    ( Some( current ), Some( new ) ) => if lower { new > current } else { new < current },
    _ => true,
  };
  if stricter
  {
    schema.insert( keyword.to_string(), bound );
  }
}

/// One `pattern` keyword holds one pattern; each further one joins `allOf`.
fn insert_pattern( schema : &mut Map< String, Value >, pattern : &str )
{
  if !schema.contains_key( "pattern" )
  {
    schema.insert( "pattern".to_string(), json!( pattern ) );
    return;
  }
  let all_of = schema.entry( "allOf" ).or_insert_with( || json!( [] ) );
  if let Value::Array( schemas ) = all_of
  {
    schemas.push( json!( { "pattern" : pattern } ) );
  }
}

fn insert_text( schema : &mut Map< String, Value >, keyword : &str, text : &str )
{
  if !text.is_empty()
  {
    schema.insert( keyword.to_string(), json!( text ) );
  }
}

fn insert_list( schema : &mut Map< String, Value >, keyword : &str, items : &[ String ] )
{
  if !items.is_empty()
  {
    schema.insert( keyword.to_string(), json!( items ) );
  }
}

/// Reads back the arguments `input_schema` wrote, in declaration order.
///
/// # Errors
///
/// A `SchemaError` when `schema` wasn't written by `input_schema`: no `x-unilang-order`, an
/// argument it names has no property, or a property's kind or rule text doesn't parse.
pub fn input_from_schema( schema : &Value ) -> Result< Vec< ArgumentDefinition >, SchemaError >
{
  let order = schema.get( ORDER_KEYWORD ).and_then( Value::as_array ).ok_or_else( || SchemaError::new( format!(
    "the input schema has no '{ORDER_KEYWORD}' list, so it wasn't written by unilang_schema"
  )))?;
  let required = strings( schema, "required" )?;
  order.iter().map( | name |
  {
    let name = name.as_str().ok_or_else( || SchemaError::new( format!( "'{ORDER_KEYWORD}' holds a non-string: {name}" ) ) )?;
    let property = schema.get( "properties" ).and_then( | properties | properties.get( name ) ).ok_or_else( || SchemaError::new( format!(
      "argument '{name}' is in '{ORDER_KEYWORD}' but has no property"
    )))?;
    argument_from_schema( name, property, required.iter().any( | needed | needed == name ) )
      .map_err( | error | SchemaError::new( format!( "argument '{name}': {error}" ) ) )
  }).collect()
}

fn argument_from_schema( name : &str, schema : &Value, required : bool ) -> Result< ArgumentDefinition, SchemaError >
{
  let multiple = flag( schema, MULTIPLE_KEYWORD );
  let kind = kind_from_schema( if multiple { &schema[ "items" ] } else { schema } )?;
  let attributes = ArgumentAttributes
  {
    optional : !required,
    multiple,
    default : schema.get( DEFAULT_KEYWORD ).and_then( Value::as_str ).map( str::to_string ),
    sensitive : flag( schema, SENSITIVE_KEYWORD ),
    interactive : flag( schema, INTERACTIVE_KEYWORD ),
  };
  let validation_rules = strings( schema, VALIDATION_KEYWORD )?.iter()
    .map( | text | text.parse::< ValidationRule >().map_err( | error | SchemaError::new( format!( "rule '{text}' doesn't parse: {error}" ) ) ) )
    .collect::< Result< Vec< _ >, _ > >()?;
  Ok( ArgumentDefinition::former()
    .name( name )
    .kind( kind )
    .hint( text( schema, "title" ) )
    .description( text( schema, "description" ) )
    .attributes( attributes )
    .validation_rules( validation_rules )
    .aliases( strings( schema, ALIASES_KEYWORD )? )
    .tags( strings( schema, TAGS_KEYWORD )? )
    .end() )
}

pub( crate ) fn flag( schema : &Value, keyword : &str ) -> bool
{
  schema.get( keyword ) == Some( &Value::Bool( true ) )
}

pub( crate ) fn text( schema : &Value, keyword : &str ) -> String
{
  schema.get( keyword ).and_then( Value::as_str ).unwrap_or_default().to_string()
}

/// The strings under `keyword`; none when it's absent.
fn strings( schema : &Value, keyword : &str ) -> Result< Vec< String >, SchemaError >
{
  let Some( items ) = schema.get( keyword ) else { return Ok( Vec::new() ) };
  items.as_array()
    .and_then( | items | items.iter().map( | item | item.as_str().map( str::to_string ) ).collect::< Option< Vec< _ > > >() )
    .ok_or_else( || SchemaError::new( format!( "'{keyword}' isn't a list of strings" ) ) )
}
