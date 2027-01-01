//! Value conformance: does a typed `Value` fit a `Kind`, and does a routine's error fit the
//! command's `ErrorSchema`?
//!
//! The error check is the failure-side twin of `OutputConformance::check_output()`: the
//! interpreter runs it on every error a routine returns, in builds with `debug_assertions`.
//!
//! `Kind` and `ErrorSchema` are defined in `unilang_types`, which knows nothing of `Value` or
//! `ErrorData`, so these checks are traits: `ValueConformance` and `ErrorConformance`, both in
//! unilang's prelude.

use std::collections::HashMap;
use unilang_types::{ Kind, FieldDefinition, ErrorSchema };
use super::error_types::ErrorData;
use crate::types::Value;

  /// Keeps the conformance traits implemented only here, so methods can be added to them.
  mod sealed
  {
    pub trait Sealed {}
    impl Sealed for unilang_types::Kind {}
    impl Sealed for unilang_types::ErrorSchema {}
  }

  /// `kind.check_value( &value )`: does a typed `Value` fit a `Kind`?
  ///
  /// Implemented for `Kind` only, and sealed.
  pub trait ValueConformance : sealed::Sealed
  {
    /// Checks that `value` is a value of this kind, all the way down.
    ///
    /// Each kind accepts its own `Value` variant. Text-shaped kinds (`String`, `Path`, `File`,
    /// `Directory`, `Url`, `DateTime`, `Pattern`, `Enum`, `Bytes`, `JsonString`) also accept a
    /// `Value::String` whose text parses as that kind, `Float` accepts an `Integer`, and
    /// `Record` and `Object` accept a `Map`. In a record, each required field must be present
    /// and non-null (unless its kind is `Nullable`), optional fields may be absent or null,
    /// and no undeclared field may appear.
    ///
    /// # Errors
    ///
    /// Describes the first mismatch, naming its position (`value.items[2].id`). A sensitive
    /// record field's mismatch never quotes its value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use unilang::data::{ Kind, ValueConformance };
    /// use unilang::types::Value;
    ///
    /// let kind : Kind = "List(Integer)".parse().unwrap();
    /// assert!( kind.check_value( &Value::List( vec![ Value::Integer( 1 ) ] ) ).is_ok() );
    /// assert!( kind.check_value( &Value::List( vec![ Value::String( "one".into() ) ] ) ).is_err() );
    /// ```
    fn check_value( &self, value : &Value ) -> Result< (), String >;
  }

  impl ValueConformance for Kind
  {
    fn check_value( &self, value : &Value ) -> Result< (), String >
    {
      check_value_at( self, value, "value" )
    }
  }

  /// Names a value's variant for mismatch messages, never its content.
  fn describe( value : &Value ) -> &'static str
  {
    match value
    {
      Value::String( _ ) => "a string",
      Value::Integer( _ ) => "an integer",
      Value::Float( _ ) => "a float",
      Value::Boolean( _ ) => "a boolean",
      Value::Path( _ ) => "a path",
      Value::File( _ ) => "a file path",
      Value::Directory( _ ) => "a directory path",
      Value::Enum( _ ) => "an enum choice",
      Value::Url( _ ) => "a URL",
      Value::DateTime( _ ) => "a date-time",
      Value::Pattern( _ ) => "a pattern",
      Value::List( _ ) => "a list",
      Value::Map( _ ) => "a map",
      Value::JsonString( _ ) => "a JSON string",
      #[ cfg( feature = "json_parser" ) ]
      Value::Object( _ ) => "a JSON object",
      Value::Bytes( _ ) => "bytes",
      Value::Null => "null",
      Value::Record( _ ) => "a record",
    }
  }

  fn check_value_at( kind : &Kind, value : &Value, path : &str ) -> Result< (), String >
  {
    let mismatch = || Err( format!( "{path}: expected {kind}, found {}", describe( value ) ) );
    match ( kind, value )
    {
      ( Kind::Nullable( _ ), Value::Null ) => Ok( () ),
      ( Kind::Nullable( inner ), _ ) => check_value_at( inner, value, path ),
      ( Kind::Union( members ), _ ) =>
      {
        if members.iter().any( | member | check_value_at( member, value, path ).is_ok() ) { Ok( () ) } else { mismatch() }
      },
      ( Kind::String, Value::String( _ ) )
      | ( Kind::Integer, Value::Integer( _ ) )
      | ( Kind::Float, Value::Float( _ ) | Value::Integer( _ ) )
      | ( Kind::Boolean, Value::Boolean( _ ) )
      | ( Kind::Path, Value::Path( _ ) )
      | ( Kind::File, Value::File( _ ) )
      | ( Kind::Directory, Value::Directory( _ ) )
      | ( Kind::Url, Value::Url( _ ) )
      | ( Kind::DateTime, Value::DateTime( _ ) )
      | ( Kind::Pattern, Value::Pattern( _ ) )
      | ( Kind::JsonString, Value::JsonString( _ ) )
      | ( Kind::Bytes, Value::Bytes( _ ) )
      | ( Kind::Object, Value::Map( _ ) | Value::Record( _ ) ) => Ok( () ),
      #[ cfg( feature = "json_parser" ) ]
      ( Kind::Object, Value::Object( serde_json::Value::Object( _ ) ) ) => Ok( () ),
      ( Kind::Enum( choices ), Value::Enum( choice ) | Value::String( choice ) ) =>
      {
        if choices.contains( choice )
        {
          Ok( () )
        }
        else
        {
          Err( format!( "{path}: expected one of {}, found '{choice}'", choices.join( ", " ) ) )
        }
      },
      ( Kind::Path | Kind::File | Kind::Directory | Kind::Url | Kind::DateTime | Kind::Pattern | Kind::Bytes | Kind::JsonString, Value::String( text ) ) =>
        crate::types::parse_value( text, kind ).map( | _ | () ).map_err( | error | format!( "{path}: {}", error.reason ) ),
      ( Kind::List( item, _ ), Value::List( items ) ) =>
      {
        for ( index, element ) in items.iter().enumerate()
        {
          check_value_at( item, element, &format!( "{path}[{index}]" ) )?;
        }
        Ok( () )
      },
      ( Kind::Map( _, value_kind, .. ), Value::Map( entries ) ) =>
      {
        for ( key, entry ) in entries
        {
          check_value_at( value_kind, entry, &format!( "{path}.{key}" ) )?;
        }
        Ok( () )
      },
      ( Kind::Record( fields ), Value::Record( entries ) | Value::Map( entries ) ) => check_record( fields, entries, path ),
      _ => mismatch(),
    }
  }

  fn check_record( fields : &[ FieldDefinition ], entries : &HashMap< String, Value >, path : &str ) -> Result< (), String >
  {
    for field in fields
    {
      let field_path = format!( "{path}.{}", field.name );
      match entries.get( &field.name )
      {
        None | Some( Value::Null ) if field.optional => {},
        None => return Err( format!( "{field_path}: required field is missing" ) ),
        Some( Value::Null ) if !matches!( field.kind, Kind::Nullable( _ ) ) => return Err( format!( "{field_path}: required field is null" ) ),
        Some( value ) => check_value_at( &field.kind, value, &field_path ).map_err( | problem | if field.sensitive
        {
          format!( "{field_path}: not a valid {} (value redacted — sensitive field)", field.kind )
        }
        else
        {
          problem
        })?,
      }
    }
    let mut undeclared : Vec< &String > = entries.keys().filter( | key | !fields.iter().any( | field | &field.name == *key ) ).collect();
    undeclared.sort();
    match undeclared.first()
    {
      Some( key ) => Err( format!( "{path}: field '{key}' isn't declared" ) ),
      None => Ok( () ),
    }
  }

  /// `schema.check_error( &error )`: does a routine's error fit the command's `ErrorSchema`?
  ///
  /// Implemented for `ErrorSchema` only, and sealed.
  pub trait ErrorConformance : sealed::Sealed
  {
    /// Checks a routine's error against this schema.
    ///
    /// A built-in code that isn't declared passes as it is; a `Custom` code must be declared.
    /// A declared code's details must match its declaration: none when it declares none,
    /// present and of the declared kind when it declares one (absent is fine only for a
    /// `Nullable` kind).
    ///
    /// # Errors
    ///
    /// Describes the mismatch.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use unilang::data::{ ErrorCode, ErrorConformance, ErrorData, ErrorDefinition, ErrorSchema, Kind };
    /// use unilang::types::Value;
    ///
    /// let busy = ErrorCode::custom( "queue.BUSY" ).unwrap();
    /// let schema = ErrorSchema::new( vec![ ErrorDefinition::new( busy.clone(), "" ).with_details( Kind::Integer ) ] ).unwrap();
    /// let error = ErrorData::new( busy, "busy".to_string() ).with_details( Value::Integer( 3 ) );
    /// assert!( schema.check_error( &error ).is_ok() );
    /// let undeclared = ErrorData::new( ErrorCode::custom( "queue.GONE" ).unwrap(), "gone".to_string() );
    /// assert!( schema.check_error( &undeclared ).is_err() );
    /// ```
    fn check_error( &self, error : &ErrorData ) -> Result< (), String >;
  }

  impl ErrorConformance for ErrorSchema
  {
    fn check_error( &self, error : &ErrorData ) -> Result< (), String >
    {
      let Some( declaration ) = self.get( &error.code ) else
      {
        return if error.code.is_builtin()
        {
          Ok( () )
        }
        else
        {
          Err( format!( "error code '{}' isn't declared in the command's error_schema", error.code ) )
        };
      };
      match ( &declaration.details, &error.details )
      {
        ( None, None ) | ( Some( Kind::Nullable( _ ) ), None ) => Ok( () ),
        ( None, Some( _ ) ) => Err( format!( "error '{}' carries details, but its declaration has none", error.code ) ),
        ( Some( kind ), None ) => Err( format!( "error '{}' declares details of kind {kind}, but carries none", error.code ) ),
        ( Some( kind ), Some( details ) ) => check_value_at( kind, details, "details" )
          .map_err( | problem | format!( "error '{}' has details that don't match its declaration: {problem}", error.code ) ),
      }
    }
  }
