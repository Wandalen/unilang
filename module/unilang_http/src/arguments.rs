//! A request's arguments as a JSON call takes them: from the query string, or a JSON body.

use serde_json::{ Map, Value };
use unilang::data::{ ArgumentDefinition, CommandDefinition, ErrorCode, ErrorData, Kind };
use unilang::types::json_to_value;

/// Arguments from a query string, each value read by its argument's kind: as JSON when it is
/// JSON of that kind — `?count=3`, `?tags=["a","b"]`, `?note=null` — and as text otherwise —
/// `?name=Ann`. A list argument takes an item per repetition (`?tags=a&tags=b`), a `multiple`
/// one a value per repetition; any other argument given twice becomes an array, which the call
/// refuses as mistyped. Names go as in a JSON call: canonical, not aliases.
pub( crate ) fn from_query( query : &str, definition : &CommandDefinition ) -> Map< String, Value >
{
  let mut given : Vec< ( String, Vec< String > ) > = Vec::new();
  for ( name, value ) in form_urlencoded::parse( query.as_bytes() )
  {
    match given.iter_mut().find( | ( known, _ ) | *known == name )
    {
      Some( ( _, values ) ) => values.push( value.into_owned() ),
      None => given.push( ( name.into_owned(), vec![ value.into_owned() ] ) ),
    }
  }
  given.into_iter().map( | ( name, values ) |
  {
    let value = match definition.arguments().iter().find( | argument | argument.name == name )
    {
      Some( argument ) => argument_value( argument, &values ),
      // Not an argument: the call refuses it by name, whatever it holds.
      None => Value::String( values.concat() ),
    };
    ( name, value )
  }).collect()
}

/// The JSON value of an argument given `values`, one per repetition.
fn argument_value( argument : &ArgumentDefinition, values : &[ String ] ) -> Value
{
  let read_each = | kind : &Kind | Value::Array( values.iter().map( | value | query_value( value, kind ) ).collect() );
  match ( &argument.kind, values )
  {
    ( kind, _ ) if argument.attributes.multiple => read_each( kind ),
    ( Kind::List( item, _ ), [ _, _, .. ] ) => read_each( item ),
    ( kind, [ value ] ) => query_value( value, kind ),
    ( kind, _ ) => read_each( kind ),
  }
}

/// One query value read by `kind`: as JSON when it is JSON of that kind, else as text, which a
/// list takes as its one item.
fn query_value( text : &str, kind : &Kind ) -> Value
{
  if let Ok( json ) = serde_json::from_str::< Value >( text )
  {
    if json_to_value( &json, kind ).is_ok()
    {
      return json;
    }
  }
  match kind
  {
    Kind::List( item, _ ) => Value::Array( vec![ query_value( text, item ) ] ),
    _ => Value::String( text.to_string() ),
  }
}

/// Arguments from a request body: a JSON object, or none for an empty body.
///
/// # Errors
///
/// `ParseError` for a body that isn't a JSON object.
pub( crate ) fn from_body( body : &[ u8 ] ) -> Result< Map< String, Value >, ErrorData >
{
  if body.iter().all( u8::is_ascii_whitespace )
  {
    return Ok( Map::new() );
  }
  match serde_json::from_slice( body )
  {
    Ok( Value::Object( arguments ) ) => Ok( arguments ),
    Ok( _ ) => Err( ErrorData::new( ErrorCode::ParseError, "Parse Error: the body must be a JSON object of arguments".to_string() ) ),
    Err( error ) => Err( ErrorData::new( ErrorCode::ParseError, format!( "Parse Error: the body isn't JSON: {error}" ) ) ),
  }
}
