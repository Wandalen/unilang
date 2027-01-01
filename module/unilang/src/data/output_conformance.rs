//! Output conformance (FR-SCHEMA-7): does a routine's actual output match its declared schema?
//!
//! A mandatory schema can still be wrong when an untyped routine returns `OutputData` that
//! says something else. `OutputConformance::check_output()` compares the two; the interpreter
//! runs it on every successful output in builds with `debug_assertions`. `output_json()` reads
//! a conforming output as the JSON value its kind describes.
//!
//! `OutputSchema` is defined in `unilang_types`, which knows nothing of `OutputData`, so these
//! are methods of a trait, `OutputConformance`, in unilang's prelude.

use unilang_types::{ Kind, OutputSchema };
#[ cfg( feature = "json_parser" ) ]
use unilang_types::FieldDefinition;
use super::namespace::OutputData;
use base64::Engine as _;

  /// Keeps `OutputConformance` implemented only here, so methods can be added to it.
  mod sealed
  {
    pub trait Sealed {}
    impl Sealed for unilang_types::OutputSchema {}
  }

  /// `schema.check_output( &output )` and `schema.output_json( &output )`: does a routine's
  /// output match its declared `OutputSchema`, and what JSON value does it stand for?
  ///
  /// Implemented for `OutputSchema` only, and sealed.
  pub trait OutputConformance : sealed::Sealed
  {
    /// Checks `output` against this schema (FR-SCHEMA-7).
    ///
    /// A `"json"` output must hold JSON matching `kind` all the way down: in every record,
    /// each required field present and non-null, no undeclared field, each value of its
    /// declared kind; a `Nullable` accepts null; a `Union` accepts what any member accepts;
    /// `Bytes` is a base64 string. Any other format is treated as text: structured kinds
    /// (`Object`, `Record`, `List`, `Map`) never match it, `Integer`/`Float`/`Boolean`/`Enum`
    /// must parse from the trimmed content, `Bytes` must be base64, and a `Nullable` also
    /// accepts empty content or `null`.
    ///
    /// Without the `json_parser` feature, JSON is checked only at the top level (the first
    /// character for strings, arrays and objects; a direct parse for numbers and booleans),
    /// and `JsonString` content isn't checked.
    ///
    /// The interpreter calls this automatically only in builds with `debug_assertions`; a
    /// release host can call it explicitly.
    ///
    /// # Errors
    ///
    /// Returns a description of the first mismatch found. For a `sensitive` schema it names
    /// only the kind missed, never the content, which `sensitive` keeps out of logs and
    /// displays.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use unilang::data::{ Kind, OutputConformance, OutputData, OutputSchema };
    ///
    /// let schema = OutputSchema::new( Kind::Integer );
    /// assert!( schema.check_output( &OutputData::new( "42", "text" ) ).is_ok() );
    /// assert!( schema.check_output( &OutputData::new( "forty-two", "text" ) ).is_err() );
    /// ```
    fn check_output( &self, output : &OutputData ) -> Result< (), String >;

    /// `output` as the JSON value its kind describes (feature `json_parser`) — what a JSON
    /// projection returns, such as an MCP tool's `structuredContent` or an HTTP body. It's
    /// read the way `check_output` checks it: `json` content parsed; text content as the
    /// kind's text form — a number, a boolean, the trimmed choice or base64, the parsed JSON of
    /// a `JsonString`, `null` for an empty or `null` `Nullable`, the first `Union` member that
    /// fits — and any other text as a string, unchanged.
    ///
    /// # Errors
    ///
    /// `check_output`'s mismatch when `output` doesn't conform, or a note that a number has no
    /// JSON form (NaN, an infinity); for a `sensitive` schema, as `check_output`, only the
    /// kind missed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use unilang::data::{ Kind, OutputConformance, OutputData, OutputSchema };
    ///
    /// let schema = OutputSchema::new( Kind::Integer );
    /// assert_eq!( schema.output_json( &OutputData::new( "42\n", "text" ) ).unwrap(), serde_json::json!( 42 ) );
    /// assert!( schema.output_json( &OutputData::new( "forty-two", "text" ) ).is_err() );
    /// ```
    #[ cfg( feature = "json_parser" ) ]
    fn output_json( &self, output : &OutputData ) -> Result< serde_json::Value, String >;
  }

  impl OutputConformance for OutputSchema
  {
    fn check_output( &self, output : &OutputData ) -> Result< (), String >
    {
      withheld_if_sensitive( self, check_content( &self.kind, output ) )
    }

    #[ cfg( feature = "json_parser" ) ]
    fn output_json( &self, output : &OutputData ) -> Result< serde_json::Value, String >
    {
      withheld_if_sensitive( self, check_content( &self.kind, output ).and_then( | () |
      {
        if output.format == "json"
        {
          return serde_json::from_str( &output.content ).map_err( | error | format!( "content is not valid JSON: {error}" ) );
        }
        text_json( &self.kind, &output.content, &output.format )
      }))
    }
  }

  /// A mismatch as `schema` may report it: whole, or for a `sensitive` schema naming only the
  /// kind, since the detail quotes the content.
  fn withheld_if_sensitive< T >( schema : &OutputSchema, outcome : Result< T, String > ) -> Result< T, String >
  {
    outcome.map_err( | mismatch |
    {
      if schema.sensitive
      {
        format!( "the content doesn't match kind '{}' (details withheld: the output is sensitive)", schema.kind )
      }
      else
      {
        mismatch
      }
    })
  }

  /// `output` checked against `kind`: `check_output`'s rules, with the mismatch in full.
  fn check_content( kind : &Kind, output : &OutputData ) -> Result< (), String >
  {
    if output.format == "json"
    {
      check_json_top_level( kind, &output.content )?;
      #[ cfg( feature = "json_parser" ) ]
      {
        let value : serde_json::Value = serde_json::from_str( &output.content )
          .map_err( | error | format!( "content is not valid JSON: {error}" ) )?;
        check_json_value( kind, &value, "output" )?;
      }
      Ok( () )
    }
    else
    {
      check_text( kind, &output.content, &output.format )
    }
  }

  /// Text content `check_text` accepted, as JSON.
  #[ cfg( feature = "json_parser" ) ]
  fn text_json( kind : &Kind, content : &str, format : &str ) -> Result< serde_json::Value, String >
  {
    use serde_json::Value as Json;

    let trimmed = content.trim();
    match kind
    {
      Kind::Nullable( _ ) if trimmed.is_empty() || trimmed == "null" => Ok( Json::Null ),
      Kind::Nullable( inner ) => text_json( inner, content, format ),
      Kind::Union( members ) => members.iter()
        .find( | member | check_text( member, content, format ).is_ok() )
        .map_or_else( || Err( format!( "'{trimmed}' matches no member of kind '{kind}'" ) ), | member | text_json( member, content, format ) ),
      Kind::Integer => trimmed.parse::< i64 >().map( Json::from )
        .or_else( | _ | trimmed.parse::< u64 >().map( Json::from ) )
        .or_else( | _ | finite_number( trimmed ) ),
      Kind::Float => finite_number( trimmed ),
      Kind::Boolean => Ok( Json::Bool( trimmed == "true" ) ),
      Kind::Enum( _ ) | Kind::Bytes => Ok( Json::String( trimmed.to_string() ) ),
      Kind::JsonString => serde_json::from_str( content ).map_err( | error | format!( "kind 'JsonString' needs valid JSON: {error}" ) ),
      _ => Ok( Json::String( content.to_string() ) ),
    }
  }

  /// A number text as a JSON number, which can't be NaN or infinite.
  #[ cfg( feature = "json_parser" ) ]
  fn finite_number( text : &str ) -> Result< serde_json::Value, String >
  {
    text.parse::< f64 >().ok()
      .and_then( serde_json::Number::from_f64 )
      .map( serde_json::Value::Number )
      .ok_or_else( || format!( "'{text}' has no JSON number form" ) )
  }

  /// Parses `content` as the scalar `kind` names, for the kinds that have one text form.
  /// `None` means `kind` places no constraint on the text.
  fn scalar_text_error( kind : &Kind, trimmed : &str ) -> Option< String >
  {
    match kind
    {
      Kind::Integer if trimmed.parse::< i128 >().is_err() => Some( format!( "expected an integer, found '{trimmed}'" ) ),
      Kind::Float if trimmed.parse::< f64 >().is_err() => Some( format!( "expected a number, found '{trimmed}'" ) ),
      Kind::Boolean if trimmed != "true" && trimmed != "false" => Some( format!( "expected true or false, found '{trimmed}'" ) ),
      _ => None,
    }
  }

  /// `Some( problem )` when `text` isn't standard, padded base64.
  fn base64_error( text : &str ) -> Option< String >
  {
    base64::engine::general_purpose::STANDARD.decode( text ).err().map( | error | format!( "expected base64 bytes: {error}" ) )
  }

  /// The top-level check that needs no JSON parser.
  fn check_json_top_level( kind : &Kind, content : &str ) -> Result< (), String >
  {
    let trimmed = content.trim();
    let ( opening, expected ) = match kind
    {
      Kind::Integer | Kind::Float | Kind::Boolean => return scalar_text_error( kind, trimmed ).map_or( Ok( () ), Err ),
      Kind::JsonString => return Ok( () ),
      Kind::Nullable( _ ) if trimmed == "null" => return Ok( () ),
      Kind::Nullable( inner ) => return check_json_top_level( inner, content ),
      Kind::Union( members ) =>
      {
        return if members.iter().any( | member | check_json_top_level( member, content ).is_ok() )
        {
          Ok( () )
        }
        else
        {
          Err( format!( "the content matches no member of kind '{kind}'" ) )
        };
      },
      Kind::List( .. ) => ( '[', "a JSON array" ),
      Kind::Map( .. ) | Kind::Object | Kind::Record( _ ) => ( '{', "a JSON object" ),
      Kind::String | Kind::Path | Kind::File | Kind::Directory | Kind::Url | Kind::DateTime | Kind::Pattern | Kind::Enum( _ ) | Kind::Bytes =>
        ( '"', "a JSON string" ),
    };
    if trimmed.starts_with( opening )
    {
      Ok( () )
    }
    else
    {
      Err( format!( "kind '{kind}' needs {expected}, but the content doesn't start with '{opening}'" ) )
    }
  }

  /// Text (any format other than `"json"`) can carry only an unstructured result.
  fn check_text( kind : &Kind, content : &str, format : &str ) -> Result< (), String >
  {
    let trimmed = content.trim();
    match kind
    {
      Kind::Object | Kind::Record( _ ) | Kind::List( .. ) | Kind::Map( .. ) => Err( format!(
        "kind '{kind}' is structured, so the output format must be 'json', not '{format}'"
      )),
      Kind::Enum( choices ) if !choices.iter().any( | choice | choice == trimmed ) => Err( format!(
        "expected one of {}, found '{trimmed}'", choices.join( ", " )
      )),
      Kind::Bytes => base64_error( trimmed ).map_or( Ok( () ), Err ),
      Kind::Nullable( _ ) if trimmed.is_empty() || trimmed == "null" => Ok( () ),
      Kind::Nullable( inner ) => check_text( inner, content, format ),
      Kind::Union( members ) =>
      {
        if members.iter().any( | member | check_text( member, content, format ).is_ok() )
        {
          Ok( () )
        }
        else
        {
          Err( format!( "'{trimmed}' matches no member of kind '{kind}'" ) )
        }
      },
      #[ cfg( feature = "json_parser" ) ]
      Kind::JsonString => serde_json::from_str::< serde_json::Value >( content )
        .map( | _ | () )
        .map_err( | error | format!( "kind 'JsonString' needs valid JSON: {error}" ) ),
      _ => scalar_text_error( kind, trimmed ).map_or( Ok( () ), Err ),
    }
  }

  /// Names a JSON value's type for mismatch messages.
  #[ cfg( feature = "json_parser" ) ]
  fn describe( value : &serde_json::Value ) -> &'static str
  {
    match value
    {
      serde_json::Value::Null => "null",
      serde_json::Value::Bool( _ ) => "a boolean",
      serde_json::Value::Number( _ ) => "a number",
      serde_json::Value::String( _ ) => "a string",
      serde_json::Value::Array( _ ) => "an array",
      serde_json::Value::Object( _ ) => "an object",
    }
  }

  /// Checks one JSON value against `kind`, recursing through every nested kind; an untyped
  /// `Object` accepts any object.
  #[ cfg( feature = "json_parser" ) ]
  fn check_json_value( kind : &Kind, value : &serde_json::Value, path : &str ) -> Result< (), String >
  {
    use serde_json::Value as Json;

    let mismatch = || Err( format!( "{path}: expected {kind}, found {}", describe( value ) ) );
    match ( kind, value )
    {
      ( Kind::JsonString, _ ) | ( Kind::Nullable( _ ), Json::Null ) => Ok( () ),
      ( Kind::Nullable( inner ), _ ) => check_json_value( inner, value, path ),
      ( Kind::Union( members ), _ ) =>
      {
        if members.iter().any( | member | check_json_value( member, value, path ).is_ok() )
        {
          Ok( () )
        }
        else
        {
          mismatch()
        }
      },
      ( Kind::String | Kind::Path | Kind::File | Kind::Directory | Kind::Url | Kind::DateTime | Kind::Pattern, Json::String( _ ) )
      | ( Kind::Float, Json::Number( _ ) )
      | ( Kind::Boolean, Json::Bool( _ ) ) => Ok( () ),
      ( Kind::Integer, Json::Number( number ) ) if number.is_i64() || number.is_u64() => Ok( () ),
      ( Kind::Bytes, Json::String( text ) ) => base64_error( text ).map_or( Ok( () ), | problem | Err( format!( "{path}: {problem}" ) ) ),
      ( Kind::Enum( choices ), Json::String( text ) ) =>
      {
        if choices.iter().any( | choice | choice == text )
        {
          Ok( () )
        }
        else
        {
          Err( format!( "{path}: expected one of {}, found '{text}'", choices.join( ", " ) ) )
        }
      },
      ( Kind::List( item, _ ), Json::Array( elements ) ) =>
      {
        for ( index, element ) in elements.iter().enumerate()
        {
          check_json_value( item, element, &format!( "{path}[{index}]" ) )?;
        }
        Ok( () )
      },
      ( Kind::Map( _, value_kind, .. ), Json::Object( entries ) ) =>
      {
        for ( key, entry ) in entries
        {
          check_json_value( value_kind, entry, &format!( "{path}.{key}" ) )?;
        }
        Ok( () )
      },
      ( Kind::Object, Json::Object( _ ) ) => Ok( () ),
      ( Kind::Record( fields ), Json::Object( entries ) ) => check_record( fields, entries, path ),
      _ => mismatch(),
    }
  }

  /// Checks a JSON object against a record's fields.
  #[ cfg( feature = "json_parser" ) ]
  fn check_record( fields : &[ FieldDefinition ], entries : &serde_json::Map< String, serde_json::Value >, path : &str ) -> Result< (), String >
  {
    for field in fields
    {
      match entries.get( &field.name )
      {
        None | Some( serde_json::Value::Null ) if field.optional => {},
        None => return Err( format!( "{path}: required field '{}' is missing", field.name ) ),
        Some( serde_json::Value::Null ) if !matches!( field.kind, Kind::Nullable( _ ) | Kind::JsonString ) =>
          return Err( format!( "{path}: required field '{}' is null", field.name ) ),
        Some( value ) => check_json_value( &field.kind, value, &format!( "{path}.{}", field.name ) )?,
      }
    }
    match entries.keys().find( | key | !fields.iter().any( | field | &field.name == *key ) )
    {
      Some( undeclared ) => Err( format!( "{path}: field '{undeclared}' isn't declared in the schema" ) ),
      None => Ok( () ),
    }
  }
