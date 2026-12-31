//! Typed command output (FR-SCHEMA-6): Rust types that know their own output schema.
//!
//! `CommandOutput` ties a routine's return type to both the `OutputSchema` it declares and
//! the `OutputData` it produces, so a typed command's schema can't drift from its output.
//! `OutputValue` describes the types that can sit inside structured output — record fields
//! and list items. `#[derive( unilang_meta::CommandOutput )]` implements both for records.

use core::fmt::Write;
use std::path::PathBuf;
use super::kind::Kind;
use super::output_schema::{ OutputSchema, OutputFieldDefinition };
use super::namespace::OutputData;

  ///
  /// A routine's return type that knows its own output schema.
  ///
  /// `#[unilang_meta::command]` and `register_typed()` take a command's schema from
  /// `output_schema()` and produce its output with `into_output()`, so the declaration and
  /// the output come from one impl and can't disagree.
  ///
  /// | Type | Schema | Output |
  /// |---|---|---|
  /// | `String`, `&'static str` | `Kind::String` | the text, format `"text"` |
  /// | `i8`–`i64`, `isize`, `u8`–`u64`, `usize` | `Kind::Integer` | the number, format `"text"` |
  /// | `f64` | `Kind::Float` | the number, format `"text"` |
  /// | `bool` | `Kind::Boolean` | `true`/`false`, format `"text"` |
  /// | `PathBuf` | `Kind::Path` | the path, format `"text"` |
  /// | `Vec< T : OutputValue >` | `List( T's kind )`, with `T`'s fields for records | a JSON array, format `"json"` |
  /// | `#[derive( CommandOutput )]` struct | `Kind::Object` with one field per struct field | a JSON object, format `"json"` |
  ///
  /// `OutputData` deliberately doesn't implement it: it carries no schema, so an impl would
  /// have to invent one.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ CommandOutput, Kind };
  ///
  /// assert_eq!( < i64 as CommandOutput >::output_schema().kind, Kind::Integer );
  /// let output = 42_i64.into_output();
  /// assert_eq!( ( output.content.as_str(), output.format.as_str() ), ( "42", "text" ) );
  ///
  /// let list = vec![ "a".to_string(), "b".to_string() ];
  /// assert_eq!( < Vec< String > as CommandOutput >::output_schema().kind.to_string(), "List(String)" );
  /// assert_eq!( list.into_output().content, r#"["a","b"]"# );
  /// ```
  pub trait CommandOutput
  {
    /// The schema every value of this type conforms to.
    fn output_schema() -> OutputSchema;
    /// Converts the value into the interpreter's output representation.
    fn into_output( self ) -> OutputData;
  }

  ///
  /// A type usable inside structured output: one field of a record, or one item of a list.
  ///
  /// Implemented for `String`, `&'static str`, the integer types, `f64`, `bool`, `PathBuf`,
  /// `Option< T >` (an optional field, `null` when absent), `Vec< T >` (a JSON array), and by
  /// `#[derive( unilang_meta::CommandOutput )]` for records. A record nested inside another
  /// is described as `Kind::Object` without its own fields: `OutputSchema` describes one level.
  pub trait OutputValue
  {
    /// The kind this value is described as.
    fn output_kind() -> Kind;
    /// `true` when the value may be absent from a record; only `Option< T >` says so.
    #[ must_use ]
    fn is_optional() -> bool
    {
      false
    }
    /// The fields one record holds, when the value is a record (or a list of them); empty
    /// otherwise.
    #[ must_use ]
    fn record_fields() -> Vec< OutputFieldDefinition >
    {
      Vec::new()
    }
    /// Appends this value's JSON form to `out`.
    fn write_json( &self, out : &mut String );
  }

  /// Appends `value` to `out` as a JSON string literal.
  fn write_json_string( out : &mut String, value : &str )
  {
    out.push( '"' );
    for c in value.chars()
    {
      match c
      {
        '"' => out.push_str( "\\\"" ),
        '\\' => out.push_str( "\\\\" ),
        '\n' => out.push_str( "\\n" ),
        '\r' => out.push_str( "\\r" ),
        '\t' => out.push_str( "\\t" ),
        c if u32::from( c ) < 0x20 =>
        {
          // Writing into a String can't fail.
          let _ = write!( out, "\\u{:04x}", u32::from( c ) );
        },
        c => out.push( c ),
      }
    }
    out.push( '"' );
  }

  impl CommandOutput for String
  {
    fn output_schema() -> OutputSchema
    {
      OutputSchema::new( Kind::String )
    }

    fn into_output( self ) -> OutputData
    {
      OutputData::new( self, "text" )
    }
  }

  impl CommandOutput for &'static str
  {
    fn output_schema() -> OutputSchema
    {
      OutputSchema::new( Kind::String )
    }

    fn into_output( self ) -> OutputData
    {
      OutputData::new( self, "text" )
    }
  }

  impl CommandOutput for PathBuf
  {
    fn output_schema() -> OutputSchema
    {
      OutputSchema::new( Kind::Path )
    }

    fn into_output( self ) -> OutputData
    {
      OutputData::new( self.display().to_string(), "text" )
    }
  }

  impl OutputValue for String
  {
    fn output_kind() -> Kind
    {
      Kind::String
    }

    fn write_json( &self, out : &mut String )
    {
      write_json_string( out, self );
    }
  }

  impl OutputValue for &'static str
  {
    fn output_kind() -> Kind
    {
      Kind::String
    }

    fn write_json( &self, out : &mut String )
    {
      write_json_string( out, self );
    }
  }

  impl OutputValue for PathBuf
  {
    fn output_kind() -> Kind
    {
      Kind::Path
    }

    fn write_json( &self, out : &mut String )
    {
      write_json_string( out, &self.display().to_string() );
    }
  }

  impl OutputValue for f64
  {
    fn output_kind() -> Kind
    {
      Kind::Float
    }

    /// JSON has no NaN or infinity, so those become `null` (as `serde_json` writes them).
    /// `null` isn't a `Float`, so such output fails `check_output()`; declare a value that
    /// may be non-finite as `Option< f64 >`, which makes its record field optional.
    fn write_json( &self, out : &mut String )
    {
      if self.is_finite()
      {
        let _ = write!( out, "{self}" );
      }
      else
      {
        out.push_str( "null" );
      }
    }
  }

  impl OutputValue for bool
  {
    fn output_kind() -> Kind
    {
      Kind::Boolean
    }

    fn write_json( &self, out : &mut String )
    {
      out.push_str( if *self { "true" } else { "false" } );
    }
  }

  /// Scalars whose text form is their `Display` output.
  macro_rules! display_scalar_output
  {
    ( $kind : expr => $( $ty : ty ),+ ) =>
    {
      $(
        impl CommandOutput for $ty
        {
          fn output_schema() -> OutputSchema
          {
            OutputSchema::new( $kind )
          }

          fn into_output( self ) -> OutputData
          {
            OutputData::new( self.to_string(), "text" )
          }
        }
      )+
    };
  }

  display_scalar_output!( Kind::Integer => i8, i16, i32, i64, isize, u8, u16, u32, u64, usize );
  display_scalar_output!( Kind::Float => f64 );
  display_scalar_output!( Kind::Boolean => bool );

  /// Integers are written as JSON numbers directly.
  macro_rules! integer_output_value
  {
    ( $( $ty : ty ),+ ) =>
    {
      $(
        impl OutputValue for $ty
        {
          fn output_kind() -> Kind
          {
            Kind::Integer
          }

          fn write_json( &self, out : &mut String )
          {
            let _ = write!( out, "{self}" );
          }
        }
      )+
    };
  }

  integer_output_value!( i8, i16, i32, i64, isize, u8, u16, u32, u64, usize );

  impl< T : OutputValue > OutputValue for Option< T >
  {
    fn output_kind() -> Kind
    {
      T::output_kind()
    }

    fn is_optional() -> bool
    {
      true
    }

    fn record_fields() -> Vec< OutputFieldDefinition >
    {
      T::record_fields()
    }

    fn write_json( &self, out : &mut String )
    {
      match self
      {
        Some( value ) => value.write_json( out ),
        None => out.push_str( "null" ),
      }
    }
  }

  impl< T : OutputValue > OutputValue for Vec< T >
  {
    fn output_kind() -> Kind
    {
      Kind::List( Box::new( T::output_kind() ), None )
    }

    /// A list of records carries its items' fields; any other list carries none, which
    /// keeps the schema well-formed for nested lists such as `Vec< Vec< Record > >`.
    fn record_fields() -> Vec< OutputFieldDefinition >
    {
      if T::output_kind() == Kind::Object { T::record_fields() } else { Vec::new() }
    }

    fn write_json( &self, out : &mut String )
    {
      out.push( '[' );
      for ( index, item ) in self.iter().enumerate()
      {
        if index > 0
        {
          out.push( ',' );
        }
        item.write_json( out );
      }
      out.push( ']' );
    }
  }

  impl< T : OutputValue > CommandOutput for Vec< T >
  {
    fn output_schema() -> OutputSchema
    {
      OutputSchema::new( < Self as OutputValue >::output_kind() ).with_fields( < Self as OutputValue >::record_fields() )
    }

    fn into_output( self ) -> OutputData
    {
      let mut content = String::new();
      self.write_json( &mut content );
      OutputData::new( content, "json" )
    }
  }
