//! `ErrorSchema` — the failures a command declares it can report, each with the shape of its
//! structured details.
//!
//! The build script compiles this file too (`#[path]` module in `build/main.rs`), so a
//! manifest's `error_schema` is read by exactly the runtime's deserializer. Keep its
//! dependencies to `serde`, `kind.rs` and `error_code.rs`.

use super::error_code::ErrorCode;
use super::kind::Kind;

  ///
  /// One failure a command may report.
  ///
  /// In a manifest:
  ///
  /// ```yaml
  /// error_schema:
  ///   - code: storage.ETAG_MISMATCH
  ///     description: The resource changed since it was read
  ///     details: Record(expected:String,actual:String)
  /// ```
  #[ derive( Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize ) ]
  pub struct ErrorDefinition
  {
    /// The code the failure is reported with.
    pub code : ErrorCode,
    /// When and why the command reports it.
    #[ serde( default ) ]
    pub description : String,
    /// The shape of `ErrorData::details` for this code; `None` when the failure carries none.
    #[ serde( default, skip_serializing_if = "Option::is_none" ) ]
    pub details : Option< Kind >,
  }

  impl ErrorDefinition
  {
    /// A declaration without details.
    #[ must_use ]
    pub fn new( code : ErrorCode, description : impl Into< String > ) -> Self
    {
      Self { code, description : description.into(), details : None }
    }

    /// Declares the shape of this failure's details.
    #[ must_use ]
    pub fn with_details( mut self, details : Kind ) -> Self
    {
      self.details = Some( details );
      self
    }
  }

  ///
  /// The failures a command declares, at most one declaration per code.
  ///
  /// Built-in codes may be reported by any command without being declared; a `Custom` code
  /// must be declared by the command reporting it (`ErrorSchema::check_error`, which the
  /// interpreter runs on every error in builds with `debug_assertions`).
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ ErrorCode, ErrorDefinition, ErrorSchema, Kind };
  ///
  /// let declined = ErrorCode::custom( "billing.CARD_DECLINED" ).unwrap();
  /// let schema = ErrorSchema::new( vec![
  ///   ErrorDefinition::new( declined.clone(), "The issuer declined the charge" ).with_details( Kind::String ),
  /// ]).unwrap();
  /// assert_eq!( schema.get( &declined ).unwrap().details, Some( Kind::String ) );
  /// assert!( ErrorSchema::new( vec![ ErrorDefinition::new( declined.clone(), "" ), ErrorDefinition::new( declined, "" ) ] ).is_err() );
  /// ```
  #[ derive( Debug, Clone, Default, PartialEq ) ]
  pub struct ErrorSchema
  {
    errors : Vec< ErrorDefinition >,
  }

  impl ErrorSchema
  {
    /// Collects `errors`, in the order given.
    ///
    /// # Errors
    ///
    /// Names the code when two declarations share one.
    pub fn new( errors : Vec< ErrorDefinition > ) -> Result< Self, String >
    {
      for ( index, error ) in errors.iter().enumerate()
      {
        if errors[ ..index ].iter().any( | earlier | earlier.code == error.code )
        {
          return Err( format!( "error code '{}' is declared more than once", error.code ) );
        }
      }
      Ok( Self { errors } )
    }

    /// The declarations, in declaration order.
    #[ must_use ]
    pub fn errors( &self ) -> &[ ErrorDefinition ]
    {
      &self.errors
    }

    /// The declaration for `code`, if there is one.
    #[ must_use ]
    pub fn get( &self, code : &ErrorCode ) -> Option< &ErrorDefinition >
    {
      self.errors.iter().find( | error | &error.code == code )
    }

    /// `true` when nothing is declared.
    #[ must_use ]
    pub fn is_empty( &self ) -> bool
    {
      self.errors.is_empty()
    }

    /// This schema as a `&'static [ StaticErrorDefinition ]` expression for generated code,
    /// with absolute paths. Both code generators use it.
    #[ must_use ]
    pub fn static_expr( &self ) -> String
    {
      let errors : Vec< String > = self.errors.iter().map( | error | format!(
        "::unilang::static_data::StaticErrorDefinition {{ code : {:?}, description : {:?}, details : {} }}",
        error.code.as_str(),
        error.description,
        error.details.as_ref().map_or_else( || "None".to_string(), | kind | format!( "Some( {} )", kind.static_expr() ) ),
      )).collect();
      if errors.is_empty()
      {
        "&[]".to_string()
      }
      else
      {
        format!( "&[ {} ]", errors.join( ", " ) )
      }
    }
  }

  /// Writes the declarations as a sequence, the form `Deserialize` reads.
  impl serde::Serialize for ErrorSchema
  {
    fn serialize< S >( &self, serializer : S ) -> Result< S::Ok, S::Error >
    where
      S : serde::Serializer,
    {
      self.errors.serialize( serializer )
    }
  }

  impl< 'de > serde::Deserialize< 'de > for ErrorSchema
  {
    fn deserialize< D >( deserializer : D ) -> Result< Self, D::Error >
    where
      D : serde::Deserializer< 'de >,
    {
      let errors = Vec::< ErrorDefinition >::deserialize( deserializer )?;
      Self::new( errors ).map_err( serde::de::Error::custom )
    }
  }
