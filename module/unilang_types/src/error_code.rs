//! `ErrorCode` — the machine-readable identity of a failure — and `CustomCode`, the
//! namespaced form integrators use for codes of their own.
//!
//! Built-in codes are bare (`UNILANG_COMMAND_NOT_FOUND`, `HELP_REQUESTED`); a custom code
//! always has a namespace (`billing.CARD_DECLINED`). No built-in code contains a `.`, so the
//! two can't be spelled alike and every code survives a print/parse round trip.
//!
//! The runtime and `unilang_build` both use this crate, so a manifest's declared error codes
//! are checked by exactly these rules.

  /// The framework's own namespace: no custom code may start with it.
  pub const RESERVED_NAMESPACE : &str = "unilang";

  ///
  /// Why a text isn't a valid error code.
  ///
  #[ derive( Debug, Clone, PartialEq, Eq ) ]
  pub struct CustomCodeError
  {
    /// The rejected text.
    pub code : String,
    /// What's wrong with it.
    pub reason : String,
  }

  impl core::fmt::Display for CustomCodeError
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      write!( f, "invalid error code '{}': {}", self.code, self.reason )
    }
  }

  impl std::error::Error for CustomCodeError {}

  ///
  /// An integrator-defined error code: `namespace.NAME`.
  ///
  /// The namespace is one or more segments of lowercase letters, digits and `_`, each starting
  /// with a letter and joined by `.`; the name after the last `.` starts with a letter and holds
  /// ASCII letters, digits and `_`. `billing.CARD_DECLINED` and `storage.v2.EtagMismatch` are
  /// valid. The first namespace segment can't be `unilang`, which the framework keeps for itself.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang_types::CustomCode;
  ///
  /// let code = CustomCode::new( "billing.CARD_DECLINED" ).unwrap();
  /// assert_eq!( ( code.namespace(), code.name() ), ( "billing", "CARD_DECLINED" ) );
  /// assert!( CustomCode::new( "CARD_DECLINED" ).is_err() );             // no namespace
  /// assert!( CustomCode::new( "UNILANG_COMMAND_NOT_FOUND" ).is_err() ); // a built-in spelling
  /// assert!( CustomCode::new( "unilang.TIMEOUT" ).is_err() );           // reserved namespace
  /// ```
  #[ derive( Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord ) ]
  pub struct CustomCode( String );

  impl CustomCode
  {
    /// Checks `code` and wraps it.
    ///
    /// # Errors
    ///
    /// `CustomCodeError` naming the problem when `code` has no namespace, a malformed segment,
    /// or the reserved `unilang` namespace.
    pub fn new( code : impl Into< String > ) -> Result< Self, CustomCodeError >
    {
      let code = code.into();
      match custom_code_problem( &code )
      {
        None => Ok( Self( code ) ),
        Some( reason ) => Err( CustomCodeError { code, reason } ),
      }
    }

    /// The code as written: `billing.CARD_DECLINED`.
    #[ must_use ]
    pub fn as_str( &self ) -> &str
    {
      &self.0
    }

    /// Everything before the last `.`: `billing`.
    #[ must_use ]
    pub fn namespace( &self ) -> &str
    {
      self.0.rsplit_once( '.' ).map_or( "", | ( namespace, _ ) | namespace )
    }

    /// Everything after the last `.`: `CARD_DECLINED`.
    #[ must_use ]
    pub fn name( &self ) -> &str
    {
      self.0.rsplit_once( '.' ).map_or( self.0.as_str(), | ( _, name ) | name )
    }
  }

  impl core::fmt::Display for CustomCode
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.write_str( &self.0 )
    }
  }

  /// `None` when `code` is a valid custom code, otherwise what's wrong with it.
  fn custom_code_problem( code : &str ) -> Option< String >
  {
    let Some( ( namespace, name ) ) = code.rsplit_once( '.' ) else
    {
      return Some( format!( "a custom code needs a namespace, e.g. 'myapp.{code}'" ) );
    };
    let mut segments = namespace.split( '.' );
    if segments.clone().next() == Some( RESERVED_NAMESPACE )
    {
      return Some( format!( "the '{RESERVED_NAMESPACE}' namespace is reserved for the framework's own codes" ) );
    }
    if let Some( segment ) = segments.find( | segment | !is_namespace_segment( segment ) )
    {
      return Some( format!(
        "namespace segment '{segment}' must start with a lowercase letter and hold only lowercase letters, digits and '_'"
      ));
    }
    let mut chars = name.chars();
    let starts_with_letter = chars.next().is_some_and( | c | c.is_ascii_alphabetic() );
    if !starts_with_letter || !chars.all( | c | c.is_ascii_alphanumeric() || c == '_' )
    {
      return Some( format!( "name '{name}' must start with a letter and hold only ASCII letters, digits and '_'" ) );
    }
    None
  }

  fn is_namespace_segment( segment : &str ) -> bool
  {
    let mut chars = segment.chars();
    chars.next().is_some_and( | c | c.is_ascii_lowercase() )
      && chars.all( | c | c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' )
  }

  ///
  /// The machine-readable identity of a failure.
  ///
  /// The named variants are the framework's built-in codes, written bare
  /// (`UNILANG_COMMAND_NOT_FOUND`); `Custom` carries an integrator's namespaced `CustomCode`.
  /// `as_str()` and `FromStr` round-trip every value, and `Serialize`/`Deserialize` use the
  /// same text.
  ///
  /// `#[non_exhaustive]`: a `match` on `ErrorCode` outside this crate needs a wildcard arm, so
  /// adding a built-in code isn't a breaking change. See
  /// `module/unilang/tests/api/error_codes.rs::test_ap16_non_exhaustive_match_with_wildcard_arm_is_forward_compatible`,
  /// and `module/unilang/tests/compile_fail/t65_error_code_match_without_wildcard.rs`, which fails to
  /// compile without the wildcard.
  #[ derive( Debug, Clone, PartialEq, Eq, Hash ) ]
  #[ non_exhaustive ]
  pub enum ErrorCode
  {
    /// Command was not found in the registry.
    CommandNotFound,
    /// Required argument is missing.
    ArgumentMissing,
    /// Argument value has wrong type.
    ArgumentTypeMismatch,
    /// Interactive argument requires user input.
    ArgumentInteractiveRequired,
    /// Validation rule failed for argument value.
    ValidationRuleFailed,
    /// Too many positional arguments provided.
    TooManyArguments,
    /// Unknown named parameter provided.
    UnknownParameter,
    /// Command with same name already exists.
    CommandAlreadyExists,
    /// Command not implemented.
    CommandNotImplemented,
    /// Type conversion or mismatch error.
    TypeMismatch,
    /// Internal framework error.
    InternalError,
    /// Help information requested.
    HelpRequested,
    /// The command text couldn't be parsed.
    ParseError,
    /// The caller cancelled the command before it finished.
    Cancelled,
    /// The command's deadline passed before it finished.
    DeadlineExceeded,
    // Fix(BUG-140): `Custom` carries a `CustomCode`, which always has a namespace, instead of
    // any `String`.
    // Root cause: built-in and custom codes shared one string space, and `FromStr` resolved
    // the built-in spellings first, so `Custom( "HELP_REQUESTED" )` came back as `HelpRequested`.
    // Pitfall: an open enum's catch-all needs its own namespace, or text naming a known
    // variant can't be told apart from catch-all data spelled the same way.
    /// An integrator-defined code: `billing.CARD_DECLINED`.
    Custom( CustomCode ),
  }

  impl ErrorCode
  {
    /// Every built-in code, in declaration order.
    pub const BUILTIN : &'static [ ErrorCode ] = &[
      ErrorCode::CommandNotFound,
      ErrorCode::ArgumentMissing,
      ErrorCode::ArgumentTypeMismatch,
      ErrorCode::ArgumentInteractiveRequired,
      ErrorCode::ValidationRuleFailed,
      ErrorCode::TooManyArguments,
      ErrorCode::UnknownParameter,
      ErrorCode::CommandAlreadyExists,
      ErrorCode::CommandNotImplemented,
      ErrorCode::TypeMismatch,
      ErrorCode::InternalError,
      ErrorCode::HelpRequested,
      ErrorCode::ParseError,
      ErrorCode::Cancelled,
      ErrorCode::DeadlineExceeded,
    ];

    /// A `Custom` code, checked by `CustomCode::new`.
    ///
    /// # Errors
    ///
    /// `CustomCodeError` when `code` isn't a valid namespaced code.
    pub fn custom( code : impl Into< String > ) -> Result< Self, CustomCodeError >
    {
      CustomCode::new( code ).map( Self::Custom )
    }

    /// The code's text: `UNILANG_COMMAND_NOT_FOUND`, or a custom code as written.
    #[ must_use ]
    pub fn as_str( &self ) -> &str
    {
      match self
      {
        Self::CommandNotFound => "UNILANG_COMMAND_NOT_FOUND",
        Self::ArgumentMissing => "UNILANG_ARGUMENT_MISSING",
        Self::ArgumentTypeMismatch => "UNILANG_ARGUMENT_TYPE_MISMATCH",
        Self::ArgumentInteractiveRequired => "UNILANG_ARGUMENT_INTERACTIVE_REQUIRED",
        Self::ValidationRuleFailed => "UNILANG_VALIDATION_RULE_FAILED",
        Self::TooManyArguments => "UNILANG_TOO_MANY_ARGUMENTS",
        Self::UnknownParameter => "UNILANG_UNKNOWN_PARAMETER",
        Self::CommandAlreadyExists => "UNILANG_COMMAND_ALREADY_EXISTS",
        Self::CommandNotImplemented => "UNILANG_COMMAND_NOT_IMPLEMENTED",
        Self::TypeMismatch => "UNILANG_TYPE_MISMATCH",
        Self::InternalError => "UNILANG_INTERNAL_ERROR",
        Self::HelpRequested => "HELP_REQUESTED",
        Self::ParseError => "UNILANG_PARSE_ERROR",
        Self::Cancelled => "UNILANG_CANCELLED",
        Self::DeadlineExceeded => "UNILANG_DEADLINE_EXCEEDED",
        Self::Custom( code ) => code.as_str(),
      }
    }

    /// `true` for the framework's own codes, `false` for `Custom`.
    #[ must_use ]
    pub fn is_builtin( &self ) -> bool
    {
      !matches!( self, Self::Custom( _ ) )
    }
  }

  impl core::fmt::Display for ErrorCode
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.write_str( self.as_str() )
    }
  }

  impl core::str::FromStr for ErrorCode
  {
    type Err = CustomCodeError;

    /// A built-in code's spelling gives that code; any other text must be a valid
    /// `CustomCode`.
    fn from_str( s : &str ) -> Result< Self, Self::Err >
    {
      match Self::BUILTIN.iter().find( | code | code.as_str() == s )
      {
        Some( builtin ) => Ok( builtin.clone() ),
        None => Self::custom( s ),
      }
    }
  }

  /// Writes the code's text, the one `Deserialize` reads.
  impl serde::Serialize for ErrorCode
  {
    fn serialize< S >( &self, serializer : S ) -> Result< S::Ok, S::Error >
    where
      S : serde::Serializer,
    {
      serializer.serialize_str( self.as_str() )
    }
  }

  impl< 'de > serde::Deserialize< 'de > for ErrorCode
  {
    fn deserialize< D >( deserializer : D ) -> Result< Self, D::Error >
    where
      D : serde::Deserializer< 'de >,
    {
      let text = String::deserialize( deserializer )?;
      text.parse().map_err( serde::de::Error::custom )
    }
  }
