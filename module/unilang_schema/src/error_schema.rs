//! A command's declared errors as JSON Schema, and back.

use serde_json::{ json, Value };
use unilang::data::{ ErrorCode, ErrorDefinition, ErrorSchema, Kind };
use crate::error::SchemaError;
use crate::input_schema::text;
use crate::kind_schema::{ kind_from_schema, kind_schema };

/// The JSON Schema of the errors a command reports, as the envelope `ErrorData::to_json`
/// writes: `{ "code", "message", "details" }`.
///
/// `anyOf` holds a branch per declared code, in declaration order: the code as `const`, the
/// declaration's description, and its details — required and of the declared kind, or
/// absent when it declares none (a `Nullable` kind's may be absent). A last branch takes the
/// built-in codes nothing declares, with any details, since unilang reports those without a
/// declaration (`ErrorSchema::check_error`); an undeclared custom code fits no branch.
/// `error_from_schema` reads back the declarations.
///
/// # Examples
///
/// ```rust
/// use unilang::data::{ ErrorCode, ErrorDefinition, ErrorSchema, Kind };
///
/// let busy = ErrorDefinition::new( ErrorCode::custom( "queue.BUSY" ).unwrap(), "The queue is full" ).with_details( Kind::Integer );
/// let errors = ErrorSchema::new( vec![ busy ] ).unwrap();
/// let schema = unilang_schema::error_schema( &errors );
///
/// assert_eq!( schema[ "anyOf" ][ 0 ][ "properties" ][ "code" ][ "const" ], "queue.BUSY" );
/// assert_eq!( schema[ "anyOf" ][ 0 ][ "required" ], serde_json::json!( [ "details" ] ) );
/// assert_eq!( unilang_schema::error_from_schema( &schema ).unwrap(), errors );
/// ```
#[ must_use ]
pub fn error_schema( errors : &ErrorSchema ) -> Value
{
  let mut branches : Vec< Value > = errors.errors().iter().map( declared ).collect();
  let undeclared : Vec< &str > = ErrorCode::BUILTIN.iter()
    .filter( | code | errors.get( code ).is_none() )
    .map( ErrorCode::as_str )
    .collect();
  if !undeclared.is_empty()
  {
    branches.push( json!( { "properties" : { "code" : { "enum" : undeclared } } } ) );
  }
  json!( {
    "type" : "object",
    "properties" : { "code" : { "type" : "string" }, "message" : { "type" : "string" }, "details" : {} },
    "required" : [ "code", "message" ],
    "additionalProperties" : false,
    "anyOf" : branches,
  })
}

fn declared( error : &ErrorDefinition ) -> Value
{
  let mut branch = json!( { "properties" : { "code" : { "const" : error.code.as_str() } } } );
  if !error.description.is_empty()
  {
    branch[ "description" ] = json!( error.description );
  }
  match &error.details
  {
    None => branch[ "not" ] = json!( { "required" : [ "details" ] } ),
    Some( kind ) =>
    {
      branch[ "properties" ][ "details" ] = kind_schema( kind );
      if !matches!( kind, Kind::Nullable( _ ) )
      {
        branch[ "required" ] = json!( [ "details" ] );
      }
    },
  }
  branch
}

/// Reads back the declarations `error_schema` wrote, in declaration order.
///
/// # Errors
///
/// A `SchemaError` when `schema` has no `anyOf` branches, a branch's code isn't an error
/// code, its details kind doesn't read back, or a code is declared twice.
pub fn error_from_schema( schema : &Value ) -> Result< ErrorSchema, SchemaError >
{
  let branches = schema.get( "anyOf" ).and_then( Value::as_array ).ok_or_else( || SchemaError::new(
    "the error schema has no 'anyOf' branches, so it wasn't written by unilang_schema"
  ))?;
  let declarations = branches.iter()
    .filter_map( | branch | branch[ "properties" ][ "code" ].get( "const" ).map( | code | ( branch, code ) ) )
    .map( | ( branch, code ) |
    {
      let code : ErrorCode = code.as_str()
        .ok_or_else( || SchemaError::new( format!( "error code {code} isn't a string" ) ) )?
        .parse()
        .map_err( | error | SchemaError::new( format!( "error code {code} isn't valid: {error}" ) ) )?;
      let details = branch[ "properties" ].get( "details" ).map( kind_from_schema ).transpose()
        .map_err( | error | SchemaError::new( format!( "details of '{code}': {error}" ) ) )?;
      let mut declaration = ErrorDefinition::new( code, text( branch, "description" ) );
      declaration.details = details;
      Ok( declaration )
    })
    .collect::< Result< Vec< _ >, SchemaError > >()?;
  ErrorSchema::new( declarations ).map_err( SchemaError::new )
}
