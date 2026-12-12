//! Static output schema definitions.

use super::*;

  ///
  /// Static, const-compatible version of `OutputSchema`.
  ///
  #[ derive( Debug, Clone, Copy ) ]
  pub struct StaticOutputSchema
  {
    /// The overall shape of the result.
    pub kind : StaticKind,
    /// Named fields when `kind` describes a record. Empty for a bare scalar result.
    pub fields : &'static [ StaticOutputFieldDefinition ],
    /// A human-readable description of the result as a whole.
    pub description : &'static str,
  }

  impl StaticOutputSchema
  {
    /// Creates a bare scalar static output schema (empty `fields`, empty `description`).
    #[ must_use ]
    pub const fn new( kind : StaticKind ) -> Self
    {
      Self { kind, fields : &[], description : "" }
    }

    /// Sets the description for the result.
    #[ must_use ]
    pub const fn with_description( mut self, description : &'static str ) -> Self
    {
      self.description = description;
      self
    }

    /// Sets the fields, implying a record-shaped result.
    #[ must_use ]
    pub const fn with_fields( mut self, fields : &'static [ StaticOutputFieldDefinition ] ) -> Self
    {
      self.fields = fields;
      self
    }
  }

  ///
  /// Static, const-compatible version of `OutputFieldDefinition`.
  ///
  #[ derive( Debug, Clone, Copy ) ]
  pub struct StaticOutputFieldDefinition
  {
    /// The field's name.
    pub name : &'static str,
    /// The field's data type.
    pub kind : StaticKind,
    /// A human-readable description of the field.
    pub description : &'static str,
    /// When `true`, the field may be absent from a given result.
    pub optional : bool,
  }

  impl StaticOutputFieldDefinition
  {
    /// Creates a new, required static output field with an empty description.
    #[ must_use ]
    pub const fn new( name : &'static str, kind : StaticKind ) -> Self
    {
      Self { name, kind, description : "", optional : false }
    }

    /// Sets the description for the field.
    #[ must_use ]
    pub const fn with_description( mut self, description : &'static str ) -> Self
    {
      self.description = description;
      self
    }

    /// Marks the field optional.
    #[ must_use ]
    pub const fn with_optional( mut self, optional : bool ) -> Self
    {
      self.optional = optional;
      self
    }
  }
