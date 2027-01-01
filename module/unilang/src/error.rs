//!
//! The error types for the Unilang framework.
//!
//! # Error Handling Patterns for REPL Applications
//!
//! This module defines error types optimized for REPL (Read-Eval-Print Loop) usage:
//!
//! ## Critical Error Codes for REPL Integration
//! - `UNILANG_ARGUMENT_INTERACTIVE_REQUIRED`: Signals need for secure user input
//! - `UNILANG_TYPE_MISMATCH`: Type conversion failures that should show user-friendly suggestions  
//! - `UNILANG_ARGUMENT_MISSING`: Missing required arguments with correction hints
//!
//! ## Error Recovery Strategy
//! All errors are designed to be non-fatal for REPL sessions:
//! - Parse errors don't corrupt the parser state
//! - Semantic errors don't affect the registry
//! - Execution errors don't crash the application
//! - Interactive errors provide clear next steps for the user
//!
//! ## Security Considerations
//! - Error messages never contain sensitive argument values
//! - Interactive argument errors are deliberately generic
//! - Stack traces are sanitized in production REPL environments
//!

/// Internal namespace.
mod private
{
  use crate::data::ErrorData;
  #[ cfg( feature = "json_parser" ) ]
  use serde_json;
  #[ cfg( feature = "yaml_parser" ) ]
  use serde_yaml_ng;

  ///
  /// The main error type for the Unilang framework.
  ///
  /// This enum consolidates all possible errors that can occur within the
  /// framework, providing a single, consistent error handling mechanism.
  #[ derive( thiserror::Error, Debug ) ]
  pub enum Error
  {
    /// An error that occurred during semantic analysis or execution,
    /// containing detailed information about the failure.
    #[ error( "Execution Error: {0}" ) ]
    Execution( ErrorData ),
    /// An error that occurred during command registration.
    #[ error( "Registration Error: {0}" ) ]
    Registration( String ),
    /// An error that occurred during YAML deserialization.
    /// **Requires feature**: `yaml_parser`
    #[ cfg( feature = "yaml_parser" ) ]
    #[ error( "YAML Deserialization Error: {0}" ) ]
    Yaml( #[ from ] serde_yaml_ng::Error ),
    /// An error that occurred during JSON deserialization.
    /// **Requires feature**: `json_parser`
    #[ cfg( feature = "json_parser" ) ]
    #[ error( "JSON Deserialization Error: {0}" ) ]
    Json( #[ from ] serde_json::Error ),
    /// An error that occurred during parsing.
    #[ error( "Parse Error: {0}" ) ]
    Parse( #[ from ] unilang_parser::error::ParseError ),
    /// Command name is empty.
    #[ error( "Invalid command name: command names cannot be empty" ) ]
    EmptyCommandName,
    /// Command name doesn't start with dot prefix.
    #[ error( "Invalid command name '{0}': all commands must start with dot prefix (e.g., '.command')" ) ]
    MissingDotPrefix( String ),
    /// Command name contains invalid characters.
    #[ error( "Invalid command name '{0}': {1}" ) ]
    InvalidCommandName( String, String ),
  }

  impl From< crate::types::TypeError > for Error
  {
    fn from( error : crate::types::TypeError ) -> Self
    {
      Error::Execution( crate::data::ErrorData::new(
        crate::data::ErrorCode::TypeMismatch,
        format!( "Type Error: {}. Please provide a valid value for this type.", error.reason ),
      ))
    }
  }

  impl Error
  {
    /// This error as structured data: an execution error's own `ErrorData`, a parse error as
    /// `ErrorCode::ParseError`, anything else as `ErrorCode::InternalError` — each carrying
    /// this error's message.
    #[ must_use ]
    pub fn to_error_data( &self ) -> ErrorData
    {
      match self
      {
        Error::Execution( data ) => data.clone(),
        Error::Parse( error ) => ErrorData::new( crate::data::ErrorCode::ParseError, error.to_string() ),
        other => ErrorData::new( crate::data::ErrorCode::InternalError, other.to_string() ),
      }
    }
  }

  impl From< ErrorData > for Error
  {
    /// Converts an `ErrorData` into an `Error`.
    fn from( error : ErrorData ) -> Self
    {
      Error::Execution( error )
    }
  }

  impl From< crate::data::TextFormError > for Error
  {
    /// A `Kind` or `ValidationRule` text that didn't parse is a definition error, reported as
    /// `Error::Registration` with the parser's message — so `?` carries it out of a function
    /// that builds definitions and returns `unilang::Error`.
    fn from( error : crate::data::TextFormError ) -> Self
    {
      Error::Registration( error.to_string() )
    }
  }

}

mod_interface::mod_interface!
{
  exposed use private::Error;
  
  prelude use private::Error;
}
