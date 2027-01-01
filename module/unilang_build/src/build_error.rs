//! `BuildError` — why the static registry couldn't be generated.

  /// Why the static registry couldn't be generated: a manifest that can't be read or parsed, a
  /// command the definition rules reject, a name defined twice, or an output file that can't be
  /// written. The message names the manifest file, and the command where there is one.
  ///
  /// Its `Debug` form is the message itself, so a `build.rs` that `.unwrap()`s the result fails
  /// the build with that message, as written.
  #[ derive( Clone, PartialEq, Eq ) ]
  pub struct BuildError
  {
    message : String,
  }

  impl BuildError
  {
    pub( crate ) fn new( message : impl Into< String > ) -> Self
    {
      Self { message : message.into() }
    }

    /// What went wrong.
    #[ must_use ]
    pub fn message( &self ) -> &str
    {
      &self.message
    }
  }

  impl core::fmt::Display for BuildError
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.write_str( &self.message )
    }
  }

  impl core::fmt::Debug for BuildError
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.write_str( &self.message )
    }
  }

  impl std::error::Error for BuildError {}
