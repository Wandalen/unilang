//! `ValidationRule` — a constraint on an argument's value — and its text form.
//!
//! The build script compiles this file too (`#[path]` module in `build/main.rs`), so a
//! build-time manifest's rules are read by exactly the runtime's parser. Keep its
//! dependencies to `serde` and `crate::error::Error::Registration`, which `build/error.rs`
//! mirrors.

use crate::error::Error;

  /// Validation rule for argument values.
  ///
  /// Its text form is `min:<number>`, `max:<number>`, `minlength:<n>`, `maxlength:<n>`,
  /// `pattern:<regex>` or `minitems:<n>`. `Display` writes that form and `Serialize` writes
  /// `Display`, so serialize-then-deserialize round-trips.
  #[ derive( Debug, Clone, PartialEq ) ]
  pub enum ValidationRule
  {
    /// Minimum value for numeric types.
    Min( f64 ),
    /// Maximum value for numeric types.
    Max( f64 ),
    /// Minimum length for string types.
    MinLength( usize ),
    /// Maximum length for string types.
    MaxLength( usize ),
    /// Pattern that string values must match.
    Pattern( String ),
    /// Minimum number of items for collection types.
    MinItems( usize ),
  }

  impl core::str::FromStr for ValidationRule
  {
    type Err = Error;

    fn from_str( s : &str ) -> Result< Self, Self::Err >
    {
      let s = s.trim();
      if s.starts_with( "min:" )
      {
        let value_str = s.strip_prefix( "min:" ).unwrap();
        let value : f64 = value_str.parse().map_err( | e | Error::Registration( format!( "Invalid min value: {e}" ) ) )?;
        Ok( ValidationRule::Min( value ) )
      }
      else if s.starts_with( "max:" )
      {
        let value_str = s.strip_prefix( "max:" ).unwrap();
        let value : f64 = value_str.parse().map_err( | e | Error::Registration( format!( "Invalid max value: {e}" ) ) )?;
        Ok( ValidationRule::Max( value ) )
      }
      else if s.starts_with( "minlength:" )
      {
        let value_str = s.strip_prefix( "minlength:" ).unwrap();
        let value : usize = value_str.parse().map_err( | e | Error::Registration( format!( "Invalid minlength value: {e}" ) ) )?;
        Ok( ValidationRule::MinLength( value ) )
      }
      else if s.starts_with( "maxlength:" )
      {
        let value_str = s.strip_prefix( "maxlength:" ).unwrap();
        let value : usize = value_str.parse().map_err( | e | Error::Registration( format!( "Invalid maxlength value: {e}" ) ) )?;
        Ok( ValidationRule::MaxLength( value ) )
      }
      else if s.starts_with( "pattern:" )
      {
        let pattern = s.strip_prefix( "pattern:" ).unwrap();
        Ok( ValidationRule::Pattern( pattern.to_string() ) )
      }
      else if s.starts_with( "minitems:" )
      {
        let value_str = s.strip_prefix( "minitems:" ).unwrap();
        let value : usize = value_str.parse().map_err( | e | Error::Registration( format!( "Invalid minitems value: {e}" ) ) )?;
        Ok( ValidationRule::MinItems( value ) )
      }
      else
      {
        Err( Error::Registration( format!( "Unknown validation rule: {s}" ) ) )
      }
    }
  }

  /// The text form `from_str` reads: `minitems:1`, `pattern:^[a-z]+$`.
  impl core::fmt::Display for ValidationRule
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      match self
      {
        ValidationRule::Min( value ) => write!( f, "min:{value}" ),
        ValidationRule::Max( value ) => write!( f, "max:{value}" ),
        ValidationRule::MinLength( length ) => write!( f, "minlength:{length}" ),
        ValidationRule::MaxLength( length ) => write!( f, "maxlength:{length}" ),
        ValidationRule::Pattern( pattern ) => write!( f, "pattern:{pattern}" ),
        ValidationRule::MinItems( items ) => write!( f, "minitems:{items}" ),
      }
    }
  }

  impl ValidationRule
  {
    // BUG-146 task/unilang/bug/146_aggregator_drops_validation_rules.md — the renderer both generators use to write a rule
    /// This rule as a constant `StaticValidationRule` expression for generated code, with an
    /// absolute path, e.g. `::unilang::static_data::StaticValidationRule::MinItems( 1 )`.
    /// Both code generators use it, so a rule is rendered one way whichever path generates it.
    #[ must_use ]
    pub fn static_expr( &self ) -> String
    {
      let path = "::unilang::static_data::StaticValidationRule";
      let number = | value : f64 | if value.is_nan()
      {
        "f64::NAN".to_string()
      }
      else if value.is_infinite()
      {
        if value > 0.0 { "f64::INFINITY".to_string() } else { "f64::NEG_INFINITY".to_string() }
      }
      else
      {
        // Debug always writes a float literal (`1.0`, `1e21`), never a bare integer
        format!( "{value:?}" )
      };
      match self
      {
        ValidationRule::Min( value ) => format!( "{path}::Min( {} )", number( *value ) ),
        ValidationRule::Max( value ) => format!( "{path}::Max( {} )", number( *value ) ),
        ValidationRule::MinLength( length ) => format!( "{path}::MinLength( {length} )" ),
        ValidationRule::MaxLength( length ) => format!( "{path}::MaxLength( {length} )" ),
        ValidationRule::Pattern( pattern ) => format!( "{path}::Pattern( {pattern:?} )" ),
        ValidationRule::MinItems( items ) => format!( "{path}::MinItems( {items} )" ),
      }
    }
  }

  impl< 'de > serde::Deserialize< 'de > for ValidationRule
  {
    fn deserialize< D >( deserializer : D ) -> Result< Self, D::Error >
    where
      D : serde::Deserializer< 'de >,
    {
      let s = String::deserialize( deserializer )?;
      s.parse().map_err( serde::de::Error::custom )
    }
  }

  /// Writes the text form, the one `Deserialize` reads.
  impl serde::Serialize for ValidationRule
  {
    fn serialize< S >( &self, serializer : S ) -> Result< S::Ok, S::Error >
    where
      S : serde::Serializer,
    {
      serializer.collect_str( self )
    }
  }
