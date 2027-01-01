//! `TextFormError`: what `Kind` and `ValidationRule` report when their text doesn't parse.
//!
//! The parse error is this crate's own type, so a build script reading manifests needs nothing
//! from the runtime; unilang converts it into `unilang::Error::Registration` (tested there, in
//! `tests/data/error_handling.rs`).
//!
//! ## If a test here fails
//!
//! - The message test: `KindReader::error` in `src/kind.rs`, or a `TextFormError::new` call in
//!   `src/validation_rule.rs`, changed the wording callers and the docs quote.
//! - The serde test: `Deserialize` for `Kind` stopped passing the error's text through
//!   `serde::de::Error::custom`, so a manifest's load error lost the reason.

use unilang_types::{ Kind, TextFormError, ValidationRule };

/// The message names the problem and the text, and `message()` is exactly what `Display`
/// writes.
#[ test ]
fn kind_failure_names_the_problem_and_the_text()
{
  let error : TextFormError = "Strng".parse::< Kind >().unwrap_err();
  assert_eq!( error.message(), "Unknown kind: Strng (in kind 'Strng')" );
  assert_eq!( error.to_string(), error.message() );
}

/// A validation rule's failure is the same type, carrying its own message.
#[ test ]
fn validation_rule_failure_is_a_text_form_error()
{
  let error : TextFormError = "min_length:5".parse::< ValidationRule >().unwrap_err();
  assert_eq!( error.message(), "Unknown validation rule: min_length:5" );
  let bad_number : TextFormError = "minlength:five".parse::< ValidationRule >().unwrap_err();
  assert!( bad_number.message().starts_with( "Invalid minlength value: " ), "got: {bad_number}" );
}

/// It's a standard error, so it boxes into `Box< dyn Error >` and travels through `?`.
#[ test ]
fn it_is_a_standard_error()
{
  fn parse( text : &str ) -> Result< Kind, Box< dyn std::error::Error > >
  {
    Ok( text.parse::< Kind >()? )
  }
  assert_eq!( parse( "List(Integer)" ).unwrap(), Kind::List( Box::new( Kind::Integer ), None ) );
  assert_eq!( parse( "List(Integer" ).unwrap_err().to_string(), "expected ')', found the end of the text (in kind 'List(Integer')" );
}

/// A manifest with a bad kind fails to deserialize with the parser's own reason.
#[ test ]
fn deserialization_carries_the_reason()
{
  let error = serde_yaml_ng::from_str::< Kind >( "Strng" ).unwrap_err().to_string();
  assert!( error.contains( "Unknown kind: Strng (in kind 'Strng')" ), "got: {error}" );
  let error = serde_yaml_ng::from_str::< ValidationRule >( "min_length:5" ).unwrap_err().to_string();
  assert!( error.contains( "Unknown validation rule: min_length:5" ), "got: {error}" );
}
