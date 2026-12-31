//! Static output schema definitions.

use super::*;

  ///
  /// Static, const-compatible version of `OutputSchema`.
  ///
  #[ derive( Debug, Clone, Copy ) ]
  pub struct StaticOutputSchema
  {
    /// The result's shape; records name their fields inside it (`StaticKind::Record`).
    pub kind : StaticKind,
    /// A human-readable description of the result as a whole.
    pub description : &'static str,
    /// When `true`, the whole result is a secret.
    pub sensitive : bool,
  }

  impl StaticOutputSchema
  {
    /// Creates a static output schema for `kind`, with an empty description, not sensitive.
    #[ must_use ]
    pub const fn new( kind : StaticKind ) -> Self
    {
      Self { kind, description : "", sensitive : false }
    }

    /// Sets the description for the result.
    #[ must_use ]
    pub const fn with_description( mut self, description : &'static str ) -> Self
    {
      self.description = description;
      self
    }

    /// Marks the whole result sensitive.
    #[ must_use ]
    pub const fn with_sensitive( mut self, sensitive : bool ) -> Self
    {
      self.sensitive = sensitive;
      self
    }
  }
