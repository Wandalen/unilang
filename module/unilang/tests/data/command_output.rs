//!
//! # `CommandOutput` / `OutputValue` Impl Tests
//!
//! ## What This Tests
//!
//! The schema and output each built-in `CommandOutput` impl produces: scalars report their
//! kind and render as text, `Vec< T >` reports `List( T's kind )` and renders a JSON array,
//! and every produced output conforms to its own schema.
//!
//! ## Why This Matters
//!
//! A typed routine's schema and output come from the same impl, which is what makes them
//! unable to drift (FR-SCHEMA-6). That only holds if each impl's two halves agree — an
//! impl whose `into_output()` disagreed with its `output_schema()` would be the very drift
//! the trait exists to prevent, so every case checks its output with `check_output()`.
//!
//! ## Failure Interpretation
//!
//! - `scalars_*` fails: a scalar impl in `src/data/command_output.rs` changed its kind or
//!   stopped rendering its `Display`/text form with format `"text"`.
//! - `vec_*` fails: the `Vec< T >` impl's kind, JSON rendering, or string escaping regressed.

use std::path::PathBuf;
use unilang::data::{ CommandOutput, Kind, OutputConformance, OutputSchema };

/// Asserts `value`'s schema is the bare `kind`, its output is `text` in format `"text"`,
/// and the output conforms to the schema.
fn assert_scalar< T : CommandOutput >( value : T, kind : &Kind, text : &str )
{
  let schema = T::output_schema();
  assert_eq!( schema, OutputSchema::new( kind.clone() ), "a scalar's schema is its bare kind" );
  let output = value.into_output();
  assert_eq!( ( output.content.as_str(), output.format.as_str() ), ( text, "text" ) );
  assert_eq!( schema.check_output( &output ), Ok( () ), "{kind} output must conform to its own schema" );
}

/// FT-6: every scalar impl reports its kind with no fields and renders its text form.
// test_kind: ft_spec(FT-6)  [feature/06_web_api_modality]
#[ test ]
fn scalars_report_their_kind_and_render_text()
{
  assert_scalar( "hi".to_string(), &Kind::String, "hi" );
  assert_scalar( "static", &Kind::String, "static" );
  assert_scalar( PathBuf::from( "/tmp/out" ), &Kind::Path, "/tmp/out" );
  assert_scalar( 2.5_f64, &Kind::Float, "2.5" );
  assert_scalar( true, &Kind::Boolean, "true" );

  assert_scalar( -8_i8, &Kind::Integer, "-8" );
  assert_scalar( -16_i16, &Kind::Integer, "-16" );
  assert_scalar( -32_i32, &Kind::Integer, "-32" );
  assert_scalar( -64_i64, &Kind::Integer, "-64" );
  assert_scalar( -1_isize, &Kind::Integer, "-1" );
  assert_scalar( 8_u8, &Kind::Integer, "8" );
  assert_scalar( 16_u16, &Kind::Integer, "16" );
  assert_scalar( 32_u32, &Kind::Integer, "32" );
  assert_scalar( u64::MAX, &Kind::Integer, "18446744073709551615" );
  assert_scalar( 1_usize, &Kind::Integer, "1" );
}

/// FT-6: `Vec< T >` reports `List( T's kind )` with no fields and renders a JSON array,
/// escaping strings.
// test_kind: ft_spec(FT-6)  [feature/06_web_api_modality]
#[ test ]
fn vec_reports_a_list_and_renders_a_json_array()
{
  let names = vec![ "plain".to_string(), "say \"hi\"\\\n\t\u{1}".to_string() ];
  let schema = < Vec< String > as CommandOutput >::output_schema();
  assert_eq!( schema, OutputSchema::new( Kind::List( Box::new( Kind::String ), None ) ) );
  let output = names.into_output();
  assert_eq!( output.format, "json" );
  assert_eq!( output.content, r#"["plain","say \"hi\"\\\n\t\u0001"]"# );
  assert_eq!( schema.check_output( &output ), Ok( () ) );

  let numbers = vec![ 1_i64, -2, 3 ];
  let schema = < Vec< i64 > as CommandOutput >::output_schema();
  assert_eq!( schema.kind, Kind::List( Box::new( Kind::Integer ), None ) );
  let output = numbers.into_output();
  assert_eq!( ( output.content.as_str(), output.format.as_str() ), ( "[1,-2,3]", "json" ) );
  assert_eq!( schema.check_output( &output ), Ok( () ) );

  let empty : Vec< bool > = Vec::new();
  let output = empty.into_output();
  assert_eq!( output.content, "[]" );
  assert_eq!( < Vec< bool > as CommandOutput >::output_schema().check_output( &output ), Ok( () ) );
}

/// JSON has no NaN or infinity, so a non-finite float is written as `null`. That isn't a
/// `Float`, so the output doesn't conform: a value that may be non-finite belongs in an
/// `Option< f64 >` field of a derived record, where `null` is allowed.
#[ cfg( feature = "json_parser" ) ]
#[ test ]
fn vec_non_finite_float_is_written_as_null_and_does_not_conform()
{
  let output = vec![ 1.5_f64, f64::NAN ].into_output();
  assert_eq!( output.content, "[1.5,null]" );
  let mismatch = < Vec< f64 > as CommandOutput >::output_schema().check_output( &output ).expect_err( "null is not a Float" );
  assert!( mismatch.contains( "output[1]" ), "the mismatch must point at the null element, got: {mismatch}" );
}
