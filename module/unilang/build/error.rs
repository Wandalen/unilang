//! Build-time stand-in for `unilang::error::Error`.
//!
//! `src/data/kind.rs` is compiled into the build script unchanged (see `main.rs`), and its
//! parser reports failures as `crate::error::Error::Registration`. This is the one variant
//! it needs, so a build-time `output_schema` kind is parsed by exactly the runtime grammar.

/// A `Kind` string that failed to parse.
#[derive(Debug)]
pub enum Error
{
  /// Mirrors `unilang::error::Error::Registration`.
  Registration( String ),
}

impl core::fmt::Display for Error
{
  fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
  {
    match self
    {
      Error::Registration( message ) => write!( f, "{message}" ),
    }
  }
}
