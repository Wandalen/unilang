//! Output schema definitions
//!
//! Provides `OutputSchema` and `OutputFieldDefinition`, describing the shape of a
//! command's successful result the same way `ArgumentDefinition` describes its inputs.
//! See `docs/invariant/007_kind_description_language.md` for the `Kind` grammar both
//! input and output descriptions share.

use super::kind::Kind;

  ///
  /// Describes the shape of a command's successful result.
  ///
  /// Three interpretations, selected by `kind` alone (`fields` is read only in the
  /// two record-shaped cases; it is always empty otherwise):
  ///
  /// | `kind` | `fields` | Meaning |
  /// |---|---|---|
  /// | anything except `Object` or `List(Object, _)` | empty | Bare scalar/collection result (e.g. a single integer) |
  /// | `Kind::Object` | populated | A single named record |
  /// | `Kind::List(Box::new(Kind::Object), _)` | populated | A list whose items each have this shape — e.g. `.projects`-style "one row per X" results |
  ///
  /// In the list case, `fields` describes one *item*, not the list itself — there is
  /// no separate item-count or list-level metadata. Nesting stops there deliberately:
  /// a field's own `kind` can itself be `Object`/`List(Object, _)`, but `OutputFieldDefinition`
  /// has no `fields` of its own to describe a nested record's shape (YAGNI until a
  /// concrete need for two-level nesting exists; the escape hatch is `Kind::JsonString`/
  /// `Kind::Object`'s existing permissive fallback — see `docs/invariant/007_kind_description_language.md`).
  ///
  /// Every `CommandDefinition` carries one: the field isn't an `Option` (FR-SCHEMA-1,
  /// `docs/invariant/008_mandatory_output_schema.md`). `fields` must agree with `kind`
  /// (`Kind::output_fields_error`, checked at registration and at build time), and
  /// `check_output()` compares an actual `OutputData` with the declaration.
  ///
  /// In YAML/JSON only `kind` is required; `fields` and `description` default to empty:
  ///
  /// ```yaml
  /// output_schema:
  ///   kind: String
  /// ```
  ///
  /// # Design Note: Not `ArgumentDefinition`
  ///
  /// `OutputSchema`/`OutputFieldDefinition` are deliberately separate types from
  /// `ArgumentDefinition`, not a reuse of it. An output field has no CLI binding,
  /// no aliases, and no `ArgumentAttributes` (optional/multiple/sensitive/interactive
  /// are all about how CLI *input* behaves) — carrying those always-empty fields
  /// forward just to avoid one new type would be worse for API clarity, not better.
  ///
  #[ derive( Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize ) ]
  pub struct OutputSchema
  {
    /// The overall shape of the result — see the struct-level doc for the three
    /// `kind`/`fields` interpretations (bare value, single record, list of records).
    pub kind : Kind,
    /// Named fields describing one record: the record itself when `kind` is
    /// `Kind::Object`, or one list item when `kind` is `Kind::List(Box::new(Kind::Object), _)`.
    /// Empty for a bare scalar/collection result.
    #[ serde( default ) ]
    pub fields : Vec< OutputFieldDefinition >,
    /// A human-readable description of the result as a whole.
    #[ serde( default ) ]
    pub description : String,
  }

  impl OutputSchema
  {
    /// Creates a bare scalar output schema (empty `fields`, empty `description`).
    #[ must_use ]
    pub fn new( kind : Kind ) -> Self
    {
      Self { kind, fields : Vec::new(), description : String::new() }
    }

    /// Sets the description (fluent API).
    #[ must_use ]
    pub fn with_description( mut self, description : impl Into< String > ) -> Self
    {
      self.description = description.into();
      self
    }

    /// Sets the fields, implying a record-shaped result — a single record when
    /// `kind` is `Kind::Object`, or each list item's shape when `kind` is
    /// `Kind::List(Box::new(Kind::Object), _)` (fluent API).
    #[ must_use ]
    pub fn with_fields( mut self, fields : Vec< OutputFieldDefinition > ) -> Self
    {
      self.fields = fields;
      self
    }

    /// `true` when `other` promises consumers the same output: same `kind`, and the same
    /// fields by name with the same kind and optionality. Descriptions and field order are
    /// ignored — neither changes what a consumer receives. Used to bind a typed routine to
    /// a separately declared schema (FR-REG-14).
    #[ must_use ]
    pub( crate ) fn has_same_shape( &self, other : &OutputSchema ) -> bool
    {
      let covers = | left : &[ OutputFieldDefinition ], right : &[ OutputFieldDefinition ] |
      {
        left.iter().all( | field |
        {
          right.iter().any( | candidate |
            candidate.name == field.name && candidate.kind == field.kind && candidate.optional == field.optional
          )
        })
      };
      self.kind == other.kind && covers( &self.fields, &other.fields ) && covers( &other.fields, &self.fields )
    }
  }

  /// A bare schema for `kind`, so a text-only command can write `.output_schema( Kind::String )`.
  impl From< Kind > for OutputSchema
  {
    fn from( kind : Kind ) -> Self
    {
      Self::new( kind )
    }
  }

  ///
  /// Describes one named field of a record-shaped `OutputSchema`.
  ///
  #[ derive( Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize ) ]
  pub struct OutputFieldDefinition
  {
    /// The field's name.
    pub name : String,
    /// The field's data type.
    pub kind : Kind,
    /// A human-readable description of the field.
    #[ serde( default ) ]
    pub description : String,
    /// When `true`, the field may be absent from a given result.
    /// `false` (the default) means the field is required in the generated schema.
    #[ serde( default ) ]
    pub optional : bool,
  }

  impl OutputFieldDefinition
  {
    /// Creates a new, required output field with an empty description.
    #[ must_use ]
    pub fn new( name : impl Into< String >, kind : Kind ) -> Self
    {
      Self { name : name.into(), kind, description : String::new(), optional : false }
    }

    /// Sets the description (fluent API).
    #[ must_use ]
    pub fn with_description( mut self, description : impl Into< String > ) -> Self
    {
      self.description = description.into();
      self
    }

    /// Marks the field optional (fluent API).
    #[ must_use ]
    pub fn with_optional( mut self, optional : bool ) -> Self
    {
      self.optional = optional;
      self
    }
  }
