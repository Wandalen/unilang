//! Which versions of a command a caller accepts.

  /// Which versions of a command a caller accepts — what `CommandRegistry::command_matching`
  /// checks, so a caller built against one version of a command doesn't silently run an
  /// incompatible one.
  ///
  /// The text forms follow Cargo's:
  ///
  /// | Form | Accepts |
  /// |------|---------|
  /// | `*` | any version |
  /// | `=1.4.2` | exactly the version text `1.4.2` |
  /// | `^1.4.2`, or bare `1.4.2` | `1.4.2` and later, before `2.0.0` (`^0.4.2`: before `0.5.0`; `^0.0.2`: only `0.0.2`) |
  /// | `^1.4`, `1.4` | `1.4.0` and later, before `2.0.0` |
  /// | `^1`, `1` | `1.0.0` and later, before `2.0.0` |
  ///
  /// A version is compared by its numeric `major[.minor[.patch]]` (missing parts are `0`); a
  /// version that isn't of that form only matches `*` and `=` with its exact text.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::registry::VersionRequirement;
  ///
  /// let requirement : VersionRequirement = "^1.4".parse().unwrap();
  /// assert!( requirement.matches( "1.9.0" ) );
  /// assert!( !requirement.matches( "2.0.0" ) && !requirement.matches( "1.3.9" ) );
  /// assert_eq!( requirement.to_string(), "^1.4" );
  /// ```
  #[ derive( Debug, Clone, PartialEq, Eq, Hash ) ]
  pub struct VersionRequirement
  {
    text : String,
    rule : Rule,
  }

  #[ derive( Debug, Clone, PartialEq, Eq, Hash ) ]
  enum Rule
  {
    Any,
    Exact( String ),
    Compatible { lowest : [ u64; 3 ], below : [ u64; 3 ] },
  }

  impl VersionRequirement
  {
    /// Whether `version` satisfies this requirement.
    #[ must_use ]
    pub fn matches( &self, version : &str ) -> bool
    {
      match &self.rule
      {
        Rule::Any => true,
        Rule::Exact( exact ) => version == exact,
        Rule::Compatible { lowest, below } => numeric_parts( version ).is_some_and( | parts |
        {
          let parts = padded( &parts );
          *lowest <= parts && parts < *below
        }),
      }
    }
  }

  /// `major[.minor[.patch]]` as numbers, or `None` when `text` isn't of that form.
  fn numeric_parts( text : &str ) -> Option< Vec< u64 > >
  {
    let parts : Vec< u64 > = text.split( '.' )
      .map( | part | if !part.is_empty() && part.bytes().all( | byte | byte.is_ascii_digit() ) { part.parse().ok() } else { None } )
      .collect::< Option< _ > >()?;
    ( 1..=3 ).contains( &parts.len() ).then_some( parts )
  }

  fn padded( parts : &[ u64 ] ) -> [ u64; 3 ]
  {
    [ parts[ 0 ], parts.get( 1 ).copied().unwrap_or( 0 ), parts.get( 2 ).copied().unwrap_or( 0 ) ]
  }

  /// The first version past what `^parts` accepts, by Cargo's caret rule: the leftmost
  /// non-zero part given (or the last part given, when all are zero) must not change.
  fn caret_upper_bound( parts : &[ u64 ] ) -> [ u64; 3 ]
  {
    match *parts
    {
      [ major, .. ] if major > 0 => [ major.saturating_add( 1 ), 0, 0 ],
      [ 0 ] => [ 1, 0, 0 ],
      [ 0, minor, .. ] if minor > 0 => [ 0, minor.saturating_add( 1 ), 0 ],
      [ 0, 0 ] => [ 0, 1, 0 ],
      [ 0, 0, patch ] => [ 0, 0, patch.saturating_add( 1 ) ],
      _ => unreachable!( "numeric_parts yields one to three parts" ),
    }
  }

  impl core::str::FromStr for VersionRequirement
  {
    type Err = String;

    fn from_str( text : &str ) -> Result< Self, String >
    {
      let trimmed = text.trim();
      let rule = if trimmed == "*"
      {
        Rule::Any
      }
      else if let Some( exact ) = trimmed.strip_prefix( '=' )
      {
        let exact = exact.trim();
        if exact.is_empty()
        {
          return Err( format!( "invalid version requirement '{text}': '=' needs a version" ) );
        }
        Rule::Exact( exact.to_string() )
      }
      else
      {
        let version = trimmed.strip_prefix( '^' ).unwrap_or( trimmed ).trim();
        let parts = numeric_parts( version ).ok_or_else( || format!(
          "invalid version requirement '{text}': expected '*', '=VERSION', or [^]MAJOR[.MINOR[.PATCH]] with numeric parts"
        ))?;
        Rule::Compatible { lowest : padded( &parts ), below : caret_upper_bound( &parts ) }
      };
      Ok( Self { text : trimmed.to_string(), rule } )
    }
  }

  impl core::fmt::Display for VersionRequirement
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.write_str( &self.text )
    }
  }
