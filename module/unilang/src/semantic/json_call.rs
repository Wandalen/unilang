use crate::data::{ ArgumentDefinition, ErrorCode, ErrorData, Kind };
use crate::error::Error;
use crate::types::{ json_to_value, Value };
use std::collections::{ HashMap, HashSet };
use super::core::{ SemanticAnalyzer, VerifiedCommand };

impl SemanticAnalyzer< '_ >
{
  ///
  /// Verifies a call given as a command name and JSON arguments (feature `json_parser`) — what
  /// an adapter receiving structured calls (an MCP `tools/call`, an HTTP body) runs instead of
  /// building command text.
  ///
  /// The checks are command text's: the command must exist (on the analyzer's surface); each
  /// argument converts to its kind (`json_to_value`) and passes its validation rules; an
  /// unknown name fails; a missing optional argument takes its default and a missing required
  /// one fails — an interactive one too, since a structured call has no one to prompt
  /// (FR-WEBAPI-6, FR-MCP-4). Arguments go by canonical name, not alias, and `null` for an optional argument
  /// whose kind isn't `Nullable` means "not given". A `multiple` argument takes an array of
  /// its kind's values and binds them as a list, as repeating it in command text does.
  ///
  /// # Errors
  ///
  /// `Error::Execution` with `CommandNotFound`, `UnknownParameter`, `ArgumentTypeMismatch`,
  /// `ValidationRuleFailed` or `ArgumentMissing`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ ArgumentDefinition, CommandDefinition, Kind };
  /// use unilang::registry::CommandRegistry;
  /// use unilang::semantic::SemanticAnalyzer;
  ///
  /// let mut registry = CommandRegistry::new();
  /// registry.register( CommandDefinition::former()
  ///   .name( ".resize" )
  ///   .description( "Resizes" )
  ///   .arguments( vec![ ArgumentDefinition::former().name( "width" ).kind( Kind::Integer ).end() ] )
  ///   .output_schema( Kind::String )
  ///   .end() ).unwrap();
  /// let arguments = serde_json::json!( { "width" : 640 } );
  ///
  /// let call = SemanticAnalyzer::new( &[], &registry ).verify_json_call( ".resize", arguments.as_object().unwrap() ).unwrap();
  /// assert_eq!( call.get_integer( "width" ), Some( 640 ) );
  /// ```
  pub fn verify_json_call( &self, command_name : &str, arguments : &serde_json::Map< String, serde_json::Value > ) -> Result< VerifiedCommand, Error >
  {
    let definition = self.resolve( command_name )?;
    let declared : HashSet< &str > = definition.arguments().iter().map( | argument | argument.name.as_str() ).collect();
    if let Some( unknown ) = arguments.keys().find( | name | !declared.contains( name.as_str() ) )
    {
      let hint = Self::find_closest_parameter_name( unknown, &declared )
        .map_or_else( String::new, | close | format!( " Did you mean '{close}'?" ) );
      return Err( Error::Execution( ErrorData::new(
        ErrorCode::UnknownParameter,
        format!( "Argument Error: Unknown parameter '{unknown}' for command '{command_name}'.{hint}" ),
      )));
    }

    let mut bound = HashMap::new();
    for argument in definition.arguments()
    {
      match arguments.get( &argument.name )
      {
        Some( serde_json::Value::Null ) if argument.attributes.optional && !matches!( argument.kind, Kind::Nullable( _ ) ) =>
        {
          Self::handle_missing_argument( argument, &mut bound, false )?;
        },
        Some( json ) =>
        {
          bound.insert( argument.name.clone(), coerce_json_argument( json, argument )? );
          Self::validate_bound_argument( &bound, argument )?;
        },
        None => Self::handle_missing_argument( argument, &mut bound, false )?,
      }
    }
    Ok( VerifiedCommand { definition, arguments : bound } )
  }
}

/// Converts a JSON argument to its kind — each element of an array for a `multiple` one —
/// reporting failure as `coerce_arg_value` does for text: `ArgumentTypeMismatch`, and never a
/// sensitive argument's value.
fn coerce_json_argument( json : &serde_json::Value, argument : &ArgumentDefinition ) -> Result< Value, Error >
{
  let mismatch = | reason : String |
  {
    let detail = if argument.attributes.sensitive
    {
      "type coercion failed (value redacted — sensitive argument)".to_string()
    }
    else
    {
      reason
    };
    Error::Execution( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      format!( "Argument Error: Cannot coerce value for argument '{}' to {:?}. {}", argument.name, argument.kind, detail ),
    ))
  };
  if !argument.attributes.multiple
  {
    return json_to_value( json, &argument.kind ).map_err( | type_error | mismatch( type_error.reason ) );
  }
  let serde_json::Value::Array( elements ) = json else
  {
    return Err( mismatch( format!( "a multiple argument takes an array of {}", argument.kind ) ) );
  };
  elements.iter()
    .map( | element | json_to_value( element, &argument.kind ).map_err( | type_error | mismatch( type_error.reason ) ) )
    .collect::< Result< Vec< _ >, _ > >()
    .map( Value::List )
}
