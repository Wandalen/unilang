//! Typed routine registration (FR-REG-14), shared by `CommandRegistry` and
//! `StaticCommandRegistry`.
//!
//! A typed routine returns any `T : CommandOutput` instead of `OutputData`. Before it is
//! bound to a command, `T`'s schema is compared with the command's declared one, so a
//! definition written separately from its routine (YAML, JSON, a PHF entry) can't drift
//! from what the routine actually returns.

use crate::data::{ CommandDefinition, CommandOutput, ErrorData, OutputSchema };
use crate::error::Error;
use crate::interpreter::ExecutionContext;
use crate::semantic::VerifiedCommand;
use super::traits::CommandRoutine;

/// Checks `command`'s declared schema against `T`'s and, when they match, wraps `routine`
/// as an ordinary `CommandRoutine` that converts each result with `into_output()`.
///
/// Kind, field names, field kinds, and field optionality are compared; descriptions and
/// field order aren't, since neither changes what a consumer receives.
///
/// # Errors
///
/// `Error::Registration` naming the command and both schemas when they differ.
pub( super ) fn typed_routine< T, F >( command : &CommandDefinition, routine : F ) -> Result< CommandRoutine, Error >
where
  T : CommandOutput,
  F : Fn( VerifiedCommand, ExecutionContext ) -> Result< T, ErrorData > + Send + Sync + 'static,
{
  let routine_schema = T::output_schema();
  let declared_schema = command.output_schema();
  if !declared_schema.has_same_shape( &routine_schema )
  {
    return Err( Error::Registration( format!(
      "Command '{}' declares output_schema {} but its routine returns {}. \
      Make the declaration match what the routine returns, or change the routine's return type.",
      command.full_name(),
      describe( declared_schema ),
      describe( &routine_schema ),
    )));
  }
  Ok( Box::new( move | verified, context | routine( verified, context ).map( T::into_output ) ) )
}

/// One-line schema summary for mismatch messages: the kind, then each field as
/// `name: Kind`, with `?` marking an optional field.
fn describe( schema : &OutputSchema ) -> String
{
  if schema.fields.is_empty()
  {
    return format!( "'{}'", schema.kind );
  }
  let fields : Vec< String > = schema.fields.iter()
    .map( | field | format!( "{}: {}{}", field.name, field.kind, if field.optional { "?" } else { "" } ) )
    .collect();
  format!( "'{}' {{ {} }}", schema.kind, fields.join( ", " ) )
}
