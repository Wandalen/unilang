//! `TextFormError` — why a `Kind` or a `ValidationRule` text didn't parse.

  ///
  /// Why a text isn't a valid `Kind` or `ValidationRule`: the problem, with the text it was
  /// found in (`Unknown kind: Strng (in kind 'Strng')`, `Unknown validation rule: min_length:5`).
  ///
  /// unilang converts it into `unilang::Error::Registration`, so `?` carries it out of a
  /// function returning `unilang::Error`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang_types::{ Kind, TextFormError };
  ///
  /// let error : TextFormError = "Strng".parse::< Kind >().unwrap_err();
  /// assert_eq!( error.to_string(), "Unknown kind: Strng (in kind 'Strng')" );
  /// ```
  #[ derive( Debug, Clone, PartialEq, Eq ) ]
  pub struct TextFormError
  {
    message : String,
  }

  impl TextFormError
  {
    /// An error reporting `message`, which names the problem and the text.
    #[ must_use ]
    pub fn new( message : impl Into< String > ) -> Self
    {
      Self { message : message.into() }
    }

    /// The problem and the text it was found in.
    #[ must_use ]
    pub fn message( &self ) -> &str
    {
      &self.message
    }
  }

  impl core::fmt::Display for TextFormError
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.write_str( &self.message )
    }
  }

  impl std::error::Error for TextFormError {}
