//! `ErrorData` — a failed command's structured error: code, message, optional typed details
//! and an optional cause.

use super::error_code::ErrorCode;
use crate::types::Value;

/// Represents an error that occurred during command execution
///
/// Provides standardized error reporting with machine-readable codes,
/// human-readable messages, structured details, and error chaining support.
#[ derive( Debug, Clone ) ]
pub struct ErrorData
{
  /// A unique, machine-readable code for the error.
  pub code : ErrorCode,
  /// A human-readable message explaining the error.
  pub message : String,
  /// Machine-readable facts about this failure, shaped as the command's `ErrorSchema`
  /// declares for `code` — e.g. a record holding the expected and the actual version of a
  /// resource. Never printed by `Display`, so it may carry what a message shouldn't. Boxed:
  /// a `Value` is large, and every `Result` carrying an `ErrorData` would grow by it.
  pub details : Option< Box< Value > >,
  /// Optional source error for error chaining.
  pub source : Option< Box< ErrorData > >,
}

impl core::fmt::Display for ErrorData
{
  fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
  {
    writeln!( f, "{}", self.message )?;

    // Display error chain if present
    if let Some( source ) = &self.source
    {
      Self::fmt_error_chain( f, source, 1 )?;
    }

    Ok(())
  }
}

impl ErrorData
{
  /// Creates a new `ErrorData` with no source error
  #[ must_use ]
  pub fn new( code : ErrorCode, message : String ) -> Self
  {
    Self { code, message, details : None, source : None }
  }

  /// Creates a new `ErrorData` with a source error for chaining
  #[ must_use ]
  pub fn with_source( code : ErrorCode, message : String, source : ErrorData ) -> Self
  {
    Self { code, message, details : None, source : Some( Box::new( source ) ) }
  }

  /// Attaches structured details, replacing any already attached.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use std::collections::HashMap;
  /// use unilang::data::{ ErrorCode, ErrorData };
  /// use unilang::types::Value;
  ///
  /// let error = ErrorData::new( ErrorCode::custom( "storage.ETAG_MISMATCH" ).unwrap(), "stale write".to_string() )
  ///   .with_details( Value::Record( HashMap::from( [ ( "current".to_string(), Value::String( "v7".into() ) ) ] ) ) );
  /// assert_eq!( error.code.as_str(), "storage.ETAG_MISMATCH" );
  /// assert!( error.details.is_some() );
  /// ```
  #[ must_use ]
  pub fn with_details( mut self, details : Value ) -> Self
  {
    self.details = Some( Box::new( details ) );
    self
  }

  /// This error as JSON, `{ "code", "message", "details" }` with `details` only when
  /// present (feature `json_parser`): the envelope JSON projections such as MCP and HTTP
  /// report. The cause chain stays out: it explains the failure to the host, not the caller.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ ErrorCode, ErrorData };
  /// use unilang::types::Value;
  ///
  /// let error = ErrorData::new( ErrorCode::custom( "storage.ETAG_MISMATCH" ).unwrap(), "stale write".to_string() )
  ///   .with_details( Value::String( "v7".into() ) );
  /// assert_eq!( error.to_json(), serde_json::json!( { "code" : "storage.ETAG_MISMATCH", "message" : "stale write", "details" : "v7" } ) );
  /// ```
  #[ cfg( feature = "json_parser" ) ]
  #[ must_use ]
  pub fn to_json( &self ) -> serde_json::Value
  {
    let mut envelope = serde_json::Map::new();
    envelope.insert( "code".to_string(), serde_json::Value::String( self.code.as_str().to_string() ) );
    envelope.insert( "message".to_string(), serde_json::Value::String( self.message.clone() ) );
    if let Some( details ) = &self.details
    {
      envelope.insert( "details".to_string(), crate::types::value_to_json( details ) );
    }
    serde_json::Value::Object( envelope )
  }

  /// Formats the error chain recursively with proper indentation
  fn fmt_error_chain( f : &mut core::fmt::Formatter< '_ >, error : &ErrorData, depth : usize ) -> core::fmt::Result
  {
    // Create indentation
    let indent = "  ".repeat( depth );
    writeln!( f, "{}↳ {}", indent, error.message )?;

    // Recursively display deeper sources
    if let Some( source ) = &error.source
    {
      Self::fmt_error_chain( f, source, depth + 1 )?;
    }

    Ok(())
  }
}
