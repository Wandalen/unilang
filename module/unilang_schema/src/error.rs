//! Why a schema couldn't be read back.

/// Why a schema couldn't be read back into unilang definitions: it wasn't written by this
/// crate, or was changed since in a way that loses information.
#[ derive( Debug, Clone, PartialEq, Eq ) ]
pub struct SchemaError
{
  message : String,
}

impl SchemaError
{
  pub( crate ) fn new( message : impl Into< String > ) -> Self
  {
    Self { message : message.into() }
  }

  /// What is wrong, naming the schema position or keyword involved.
  #[ must_use ]
  pub fn message( &self ) -> &str
  {
    &self.message
  }
}

impl core::fmt::Display for SchemaError
{
  fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
  {
    f.write_str( &self.message )
  }
}

impl std::error::Error for SchemaError {}
