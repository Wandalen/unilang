//! Output schema definitions
//!
//! Provides `OutputSchema`, describing the shape of a command's successful result the same
//! way unilang's `ArgumentDefinition` describes its inputs. Both use the one `Kind` language
//! (unilang's `docs/invariant/007_kind_description_language.md`); a record's fields are
//! `FieldDefinition`s inside its `Kind::Record`.

use crate::kind::{ Kind, FieldDefinition, is_false };

  ///
  /// Describes the shape of a command's successful result.
  ///
  /// `kind` is the whole description: a scalar (`Integer`), one record
  /// (`Record(id:Integer,name:String)`), a list of records (`List(Record(...))`), records
  /// nested in records — anything the `Kind` language nests. A record's fields keep their
  /// descriptions and flags in the `FieldDefinition`s inside `kind`.
  ///
  /// Every unilang `CommandDefinition` carries one: the field isn't an `Option` (FR-SCHEMA-1,
  /// unilang's `docs/invariant/008_mandatory_output_schema.md`). `kind` must pass
  /// `Kind::output_kind_error` (checked at registration and at build time), and unilang's
  /// `OutputConformance::check_output()` compares an actual `OutputData` with the declaration.
  ///
  /// In YAML/JSON only `kind` is required. A record can be spelled out under `fields:`, with
  /// `Object` standing where it goes in `kind`; a field holding a record does the same:
  ///
  /// ```yaml
  /// output_schema:
  ///   kind: List(Object)
  ///   description: One row per repository
  ///   fields:
  ///     - name: name
  ///       kind: String
  ///     - name: owner
  ///       kind: Object
  ///       fields:
  ///         - name: login
  ///           kind: String
  /// ```
  ///
  /// # Design Note: Not `ArgumentDefinition`
  ///
  /// An output field is a `FieldDefinition`, deliberately not an `ArgumentDefinition`. An
  /// output field has no CLI binding, no aliases, and no `ArgumentAttributes`
  /// (multiple/interactive/default are all about how CLI *input* behaves) — carrying those
  /// always-empty fields forward just to avoid one type would be worse for API clarity.
  ///
  #[ derive( Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize ) ]
  #[ serde( try_from = "DescribedOutput", into = "DescribedOutput" ) ]
  pub struct OutputSchema
  {
    /// The result's shape — see the struct-level doc.
    pub kind : Kind,
    /// A human-readable description of the result as a whole.
    pub description : String,
    /// When `true`, the whole result is a secret (a token, a password): hosts keep it out of
    /// logs and transcripts. A record's fields carry their own flag.
    pub sensitive : bool,
  }

  impl OutputSchema
  {
    /// Creates a schema for `kind` with an empty description, not sensitive.
    #[ must_use ]
    pub fn new( kind : Kind ) -> Self
    {
      Self { kind, description : String::new(), sensitive : false }
    }

    /// Sets the description (fluent API).
    #[ must_use ]
    pub fn with_description( mut self, description : impl Into< String > ) -> Self
    {
      self.description = description.into();
      self
    }

    /// Marks the whole result sensitive (fluent API).
    #[ must_use ]
    pub fn with_sensitive( mut self, sensitive : bool ) -> Self
    {
      self.sensitive = sensitive;
      self
    }

    /// `true` when `other` promises consumers the same output (`Kind::has_same_shape`, and
    /// the same sensitivity). Descriptions and field order are ignored — neither changes
    /// what a consumer receives. unilang uses it to bind a typed routine to a separately
    /// declared schema (FR-REG-14).
    #[ must_use ]
    pub fn has_same_shape( &self, other : &OutputSchema ) -> bool
    {
      self.sensitive == other.sensitive && self.kind.has_same_shape( &other.kind )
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

  /// An `OutputSchema` as YAML/JSON holds it: `kind` as text, with one record in it
  /// optionally spelled out under `fields` (`Kind::with_record_fields`).
  #[ derive( serde::Serialize, serde::Deserialize ) ]
  struct DescribedOutput
  {
    kind : Kind,
    #[ serde( default, skip_serializing_if = "Vec::is_empty" ) ]
    fields : Vec< FieldDefinition >,
    #[ serde( default, skip_serializing_if = "String::is_empty" ) ]
    description : String,
    #[ serde( default, skip_serializing_if = "is_false" ) ]
    sensitive : bool,
  }

  impl TryFrom< DescribedOutput > for OutputSchema
  {
    type Error = String;

    fn try_from( described : DescribedOutput ) -> Result< Self, Self::Error >
    {
      let DescribedOutput { kind, fields, description, sensitive } = described;
      Ok( Self { kind : kind.with_record_fields( fields )?, description, sensitive } )
    }
  }

  impl From< OutputSchema > for DescribedOutput
  {
    fn from( schema : OutputSchema ) -> Self
    {
      let ( kind, fields ) = schema.kind.split_record_fields();
      Self { kind, fields, description : schema.description, sensitive : schema.sensitive }
    }
  }
