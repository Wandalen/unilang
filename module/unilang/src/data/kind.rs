//! `Kind` — the one language describing arguments, outputs and error details — with
//! `FieldDefinition` (a record's named fields) and the reader and writer of its text form.
//!
//! The build script compiles this file too (`#[path]` module in `build/main.rs`), so a
//! build-time `output_schema` kind is parsed by exactly this grammar. Keep its dependencies
//! to `serde` and `crate::error::Error::Registration`, which `build/error.rs` mirrors.

use crate::error::Error;

  ///
  /// The data type and structure of an argument, an output, or an error's details.
  ///
  /// One recursive description language (`docs/invariant/007_kind_description_language.md`):
  /// `List`, `Map`, `Nullable`, `Union` and `Record` nest freely, so a `Kind` describes
  /// anything a JSON Schema export needs.
  ///
  /// The text form round-trips: for every kind the parser accepts, `kind.to_string()` parses
  /// back to the same kind. `Serialize` writes that text, so serialization round-trips too.
  ///
  /// `Kind` is deliberately exhaustive (no `#[ non_exhaustive ]`): a new variant is a breaking
  /// change, and every `match` on it — the code generators, the schema exporter — stops
  /// compiling until it handles the variant, instead of silently falling back.
  #[ derive( Debug, Clone, PartialEq, Eq ) ]
  pub enum Kind
  {
    /// A simple text string.
    String,
    /// An integer number (positive, negative, or zero).
    Integer,
    /// A floating-point number.
    Float,
    /// A boolean value (true or false).
    Boolean,
    /// A file system path (file or directory).
    Path,
    /// A file system path that must point to an existing file.
    File,
    /// A file system path that must point to an existing directory.
    Directory,
    /// An enumeration with a predefined set of allowed values.
    Enum( Vec< String > ),
    /// A URL (web address).
    Url,
    /// A date and time value.
    DateTime,
    /// A regular expression pattern.
    Pattern,
    /// A list (array) of values of the same type.
    /// The optional character specifies the delimiter used to separate list items.
    List( Box< Kind >, Option< char > ),
    /// A map (dictionary) of key-value pairs.
    /// The optional characters specify the entry delimiter and key-value delimiter.
    Map( Box< Kind >, Box< Kind >, Option< char >, Option< char > ),
    /// A JSON string that can be parsed into complex data structures.
    JsonString,
    /// Any JSON object, its fields undescribed. Use `Record` when the fields are known.
    Object,
    /// Binary data. Its text form is standard, padded base64 (RFC 4648).
    Bytes,
    /// A value of the inner kind, or null. As argument text, `null` means null.
    Nullable( Box< Kind > ),
    /// A value of any one of the member kinds, tried in order. Needs at least two members.
    Union( Vec< Kind > ),
    /// An object with named, typed fields. Needs at least one field; names are unique.
    Record( Vec< FieldDefinition > ),
  }

  ///
  /// One named, typed field of a `Kind::Record`.
  ///
  /// In YAML/JSON a field is a mapping where only `name` and `kind` are required. A field
  /// holding a record can describe it with `fields:` in place of an `Object` in its kind —
  /// the same form `OutputSchema` takes:
  ///
  /// ```yaml
  /// - name: owner
  ///   kind: Object
  ///   description: Who owns the repository
  ///   fields:
  ///     - name: login
  ///       kind: String
  /// ```
  #[ derive( Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize ) ]
  #[ serde( try_from = "DescribedField", into = "DescribedField" ) ]
  pub struct FieldDefinition
  {
    /// The field's name, unique within its record.
    pub name : String,
    /// The field's data type.
    pub kind : Kind,
    /// A human-readable description of the field.
    pub description : String,
    /// When `true`, the field may be absent or null.
    pub optional : bool,
    /// When `true`, the field holds a secret (a token, a password): hosts keep its value out
    /// of logs and transcripts.
    pub sensitive : bool,
  }

  impl FieldDefinition
  {
    /// Creates a required, non-sensitive field with an empty description.
    #[ must_use ]
    pub fn new( name : impl Into< String >, kind : Kind ) -> Self
    {
      Self { name : name.into(), kind, description : String::new(), optional : false, sensitive : false }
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

    /// Marks the field sensitive (fluent API).
    #[ must_use ]
    pub fn with_sensitive( mut self, sensitive : bool ) -> Self
    {
      self.sensitive = sensitive;
      self
    }
  }

  /// A `FieldDefinition` as YAML/JSON holds it: `kind` as text, and a record in it optionally
  /// spelled out under `fields` (`Kind::with_record_fields`), so nested records keep their
  /// field descriptions.
  #[ derive( serde::Serialize, serde::Deserialize ) ]
  struct DescribedField
  {
    name : String,
    kind : Kind,
    #[ serde( default, skip_serializing_if = "Vec::is_empty" ) ]
    fields : Vec< FieldDefinition >,
    #[ serde( default, skip_serializing_if = "String::is_empty" ) ]
    description : String,
    #[ serde( default, skip_serializing_if = "is_false" ) ]
    optional : bool,
    #[ serde( default, skip_serializing_if = "is_false" ) ]
    sensitive : bool,
  }

  /// `skip_serializing_if` predicate for flags that default to `false`.
  #[ allow( clippy::trivially_copy_pass_by_ref ) ] // serde passes the field by reference
  pub( crate ) fn is_false( flag : &bool ) -> bool
  {
    !*flag
  }

  impl TryFrom< DescribedField > for FieldDefinition
  {
    type Error = String;

    fn try_from( described : DescribedField ) -> Result< Self, Self::Error >
    {
      let DescribedField { name, kind, fields, description, optional, sensitive } = described;
      let kind = kind.with_record_fields( fields ).map_err( | problem | format!( "field '{name}': {problem}" ) )?;
      Ok( Self { name, kind, description, optional, sensitive } )
    }
  }

  impl From< FieldDefinition > for DescribedField
  {
    fn from( field : FieldDefinition ) -> Self
    {
      let ( kind, fields ) = field.kind.split_record_fields();
      Self { name : field.name, kind, fields, description : field.description, optional : field.optional, sensitive : field.sensitive }
    }
  }

  impl Kind
  {
    /// Checks the structure every use of a kind needs: each `Enum` has a choice, each `Union`
    /// at least two members, each `Record` at least one field, with non-empty, unique names.
    /// Returns the first problem found, or `None` when the kind is well formed.
    #[ must_use ]
    pub fn structure_error( &self ) -> Option< String >
    {
      match self
      {
        Kind::Enum( choices ) if choices.is_empty() => Some( "an Enum needs at least one choice".to_string() ),
        Kind::Enum( choices ) if choices.iter().any( String::is_empty ) => Some( "an Enum choice is empty".to_string() ),
        Kind::List( item, _ ) | Kind::Nullable( item ) => item.structure_error(),
        Kind::Map( key, value, .. ) => key.structure_error().or_else( || value.structure_error() ),
        Kind::Union( members ) if members.len() < 2 => Some( format!( "a Union needs at least two kinds, found {}", members.len() ) ),
        Kind::Union( members ) => members.iter().find_map( Kind::structure_error ),
        Kind::Record( fields ) if fields.is_empty() => Some( "a Record needs at least one field".to_string() ),
        Kind::Record( fields ) =>
        {
          for ( index, field ) in fields.iter().enumerate()
          {
            if field.name.is_empty()
            {
              return Some( format!( "record field {} of {} has an empty name", index + 1, fields.len() ) );
            }
            if fields[ ..index ].iter().any( | earlier | earlier.name == field.name )
            {
              return Some( format!( "record field '{}' is declared more than once", field.name ) );
            }
            if let Some( problem ) = field.kind.structure_error()
            {
              return Some( format!( "record field '{}': {problem}", field.name ) );
            }
          }
          None
        },
        _ => None,
      }
    }

    /// Checks this kind as a description of a command's output (FR-SCHEMA-5): the rules of
    /// `structure_error`, and the result can't be undescribed records — `Object` at the top,
    /// or as the items of a top-level `List`/`Nullable`, must name its fields as a `Record`.
    /// A nested `Object` (a field's value, a map's values) stays allowed as the escape hatch
    /// for genuinely free-form data.
    ///
    /// Shared by runtime registration and the build script, so both apply one rule.
    #[ must_use ]
    pub fn output_kind_error( &self ) -> Option< String >
    {
      let mut row = self;
      while let Kind::List( inner, _ ) | Kind::Nullable( inner ) = row
      {
        row = inner;
      }
      if *row == Kind::Object
      {
        return Some( format!(
          "kind '{self}' describes records, so it needs at least one field: list them under `fields:` or write Record(...)"
        ));
      }
      self.structure_error()
    }

    /// `true` when `other` promises consumers the same data: the same kinds throughout, with
    /// records matching field for field by name, kind, optionality and sensitivity.
    /// Descriptions and field order are ignored — neither changes what a consumer receives.
    #[ must_use ]
    pub fn has_same_shape( &self, other : &Kind ) -> bool
    {
      match ( self, other )
      {
        ( Kind::List( item, delimiter ), Kind::List( other_item, other_delimiter ) ) =>
          delimiter == other_delimiter && item.has_same_shape( other_item ),
        ( Kind::Map( key, value, entry, key_value ), Kind::Map( other_key, other_value, other_entry, other_key_value ) ) =>
          entry == other_entry && key_value == other_key_value && key.has_same_shape( other_key ) && value.has_same_shape( other_value ),
        ( Kind::Nullable( inner ), Kind::Nullable( other_inner ) ) => inner.has_same_shape( other_inner ),
        ( Kind::Union( members ), Kind::Union( other_members ) ) =>
          members.len() == other_members.len() && members.iter().zip( other_members ).all( | ( member, other_member ) | member.has_same_shape( other_member ) ),
        ( Kind::Record( fields ), Kind::Record( other_fields ) ) =>
        {
          fields.len() == other_fields.len() && fields.iter().all( | field |
          {
            other_fields.iter().any( | other_field |
            {
              other_field.name == field.name
              && other_field.optional == field.optional
              && other_field.sensitive == field.sensitive
              && other_field.kind.has_same_shape( &field.kind )
            })
          })
        },
        _ => self == other,
      }
    }

    // BUG-145 task/unilang/bug/145_aggregated_registry_source_does_not_compile.md — absolute paths, so generated files need no import list
    /// This kind as a constant `StaticKind` expression for generated code, with absolute paths
    /// (`::unilang::static_data::StaticKind::List( &::unilang::static_data::StaticKind::Integer, None )`)
    /// so it needs no import.
    ///
    /// Both code generators use it — the build script compiles this file too — so a kind is
    /// rendered one way whichever path generates it. Nested `&` operands are constant
    /// expressions (enum constructors and struct literals, never calls), which rustc promotes
    /// to `'static` however deeply records and lists nest.
    #[ must_use ]
    pub fn static_expr( &self ) -> String
    {
      let path = "::unilang::static_data::StaticKind";
      let delimiter = | delimiter : &Option< char > | delimiter.map_or_else( || "None".to_string(), | c | format!( "Some( {c:?} )" ) );
      match self
      {
        Kind::String => format!( "{path}::String" ),
        Kind::Integer => format!( "{path}::Integer" ),
        Kind::Float => format!( "{path}::Float" ),
        Kind::Boolean => format!( "{path}::Boolean" ),
        Kind::Path => format!( "{path}::Path" ),
        Kind::File => format!( "{path}::File" ),
        Kind::Directory => format!( "{path}::Directory" ),
        Kind::Url => format!( "{path}::Url" ),
        Kind::DateTime => format!( "{path}::DateTime" ),
        Kind::Pattern => format!( "{path}::Pattern" ),
        Kind::JsonString => format!( "{path}::JsonString" ),
        Kind::Object => format!( "{path}::Object" ),
        Kind::Bytes => format!( "{path}::Bytes" ),
        Kind::Enum( choices ) =>
        {
          let choices : Vec< String > = choices.iter().map( | choice | format!( "{choice:?}" ) ).collect();
          format!( "{path}::Enum( &[ {} ] )", choices.join( ", " ) )
        },
        Kind::List( item, item_delimiter ) => format!( "{path}::List( &{}, {} )", item.static_expr(), delimiter( item_delimiter ) ),
        Kind::Map( key, value, entry, key_value ) => format!(
          "{path}::Map( &{}, &{}, {}, {} )",
          key.static_expr(),
          value.static_expr(),
          delimiter( entry ),
          delimiter( key_value ),
        ),
        Kind::Nullable( inner ) => format!( "{path}::Nullable( &{} )", inner.static_expr() ),
        Kind::Union( members ) =>
        {
          let members : Vec< String > = members.iter().map( Kind::static_expr ).collect();
          format!( "{path}::Union( &[ {} ] )", members.join( ", " ) )
        },
        Kind::Record( fields ) =>
        {
          let fields : Vec< String > = fields.iter().map( | field | format!(
            "::unilang::static_data::StaticFieldDefinition {{ name : {:?}, kind : {}, description : {:?}, optional : {}, sensitive : {} }}",
            field.name,
            field.kind.static_expr(),
            field.description,
            field.optional,
            field.sensitive,
          )).collect();
          format!( "{path}::Record( &[ {} ] )", fields.join( ", " ) )
        },
      }
    }

    /// The kinds nested directly in this one, at its own description level: a record's
    /// fields are excluded, since each `FieldDefinition` describes its own kind.
    fn children( &self ) -> Vec< &Kind >
    {
      match self
      {
        Kind::List( item, _ ) | Kind::Nullable( item ) => vec![ item.as_ref() ],
        Kind::Map( key, value, .. ) => vec![ key.as_ref(), value.as_ref() ],
        Kind::Union( members ) => members.iter().collect(),
        _ => Vec::new(),
      }
    }

    /// How many positions at this description level match `target`.
    fn count_at_level( &self, target : fn( &Kind ) -> bool ) -> usize
    {
      usize::from( target( self ) ) + self.children().into_iter().map( | child | child.count_at_level( target ) ).sum::< usize >()
    }

    /// The first position at this description level matching `target`.
    fn find_at_level( &self, target : fn( &Kind ) -> bool ) -> Option< &Kind >
    {
      if target( self )
      {
        return Some( self );
      }
      self.children().into_iter().find_map( | child | child.find_at_level( target ) )
    }

    /// Rebuilds this kind with the first position at its description level matching
    /// `target` replaced by `replacement`, which is used up on that first match.
    fn replace_at_level( self, target : fn( &Kind ) -> bool, replacement : &mut Option< Kind > ) -> Kind
    {
      if target( &self )
      {
        if let Some( kind ) = replacement.take()
        {
          return kind;
        }
      }
      match self
      {
        Kind::List( item, delimiter ) => Kind::List( Box::new( ( *item ).replace_at_level( target, replacement ) ), delimiter ),
        Kind::Nullable( item ) => Kind::Nullable( Box::new( ( *item ).replace_at_level( target, replacement ) ) ),
        Kind::Map( key, value, entry, key_value ) =>
        {
          let key = ( *key ).replace_at_level( target, replacement );
          let value = ( *value ).replace_at_level( target, replacement );
          Kind::Map( Box::new( key ), Box::new( value ), entry, key_value )
        },
        Kind::Union( members ) => Kind::Union( members.into_iter().map( | member | member.replace_at_level( target, replacement ) ).collect() ),
        other => other,
      }
    }

    /// Reads the `fields:` form: puts `Record( fields )` where this kind's one `Object`
    /// stands (`Object`, `List(Object)`, `Nullable(Object)`, ...). No fields leaves the kind
    /// as it is.
    ///
    /// # Errors
    ///
    /// Fails when there are fields but this kind's level has no `Object`, or more than one.
    pub( crate ) fn with_record_fields( self, fields : Vec< FieldDefinition > ) -> Result< Kind, String >
    {
      if fields.is_empty()
      {
        return Ok( self );
      }
      match self.count_at_level( | kind | *kind == Kind::Object )
      {
        1 => Ok( self.replace_at_level( | kind | *kind == Kind::Object, &mut Some( Kind::Record( fields ) ) ) ),
        0 => Err( format!( "`fields` describes a record, but kind '{self}' has no Object to stand for it" ) ),
        count => Err( format!(
          "kind '{self}' has {count} Objects, so `fields` can't say which record it describes; write the records as Record(...) instead"
        )),
      }
    }

    /// Writes the `fields:` form: when this kind's level holds exactly one `Record` and no
    /// `Object`, returns the kind with that record as `Object`, plus the record's fields.
    /// Otherwise returns the kind unchanged and no fields — the record stays inline in the
    /// text, which keeps its shape but not its field descriptions.
    pub( crate ) fn split_record_fields( self ) -> ( Kind, Vec< FieldDefinition > )
    {
      let is_record = | kind : &Kind | matches!( kind, Kind::Record( _ ) );
      if self.count_at_level( is_record ) != 1 || self.count_at_level( | kind | *kind == Kind::Object ) != 0
      {
        return ( self, Vec::new() );
      }
      let fields = match self.find_at_level( is_record )
      {
        Some( Kind::Record( fields ) ) => fields.clone(),
        _ => return ( self, Vec::new() ),
      };
      ( self.replace_at_level( is_record, &mut Some( Kind::Object ) ), fields )
    }
  }

  // Fix(BUG-139): a recursive-descent reader with escapable slots replaces the comma-split
  // matcher, and `Display` below writes exactly what it reads.
  // Root cause: the old reader split the parenthesized text on every comma and dropped empty
  // pieces, so a nested `Enum`/`Map` lost its commas and `Map(K,V,,k)` lost the empty slot;
  // `Display` pushed `Map`'s delimiters after the closing parenthesis.
  // Pitfall: the reader and `Display` are one contract — a slot `Display` writes must be one
  // the reader takes back (escapes included), or the text form stops round-tripping.
  /// Reads `Kind`'s text form (`docs/invariant/007_kind_description_language.md`).
  struct KindReader< 'a >
  {
    text : &'a str,
    chars : Vec< char >,
    position : usize,
  }

  impl KindReader< '_ >
  {
    fn error( &self, problem : impl core::fmt::Display ) -> Error
    {
      Error::Registration( format!( "{problem} (in kind '{}')", self.text ) )
    }

    fn peek( &self ) -> Option< char >
    {
      self.chars.get( self.position ).copied()
    }

    fn skip_whitespace( &mut self )
    {
      while self.peek().is_some_and( char::is_whitespace )
      {
        self.position += 1;
      }
    }

    /// Consumes `expected` (after any whitespace) when it comes next.
    fn eat( &mut self, expected : char ) -> bool
    {
      self.skip_whitespace();
      let found = self.peek() == Some( expected );
      if found
      {
        self.position += 1;
      }
      found
    }

    fn expect( &mut self, expected : char ) -> Result< (), Error >
    {
      if self.eat( expected )
      {
        return Ok( () );
      }
      Err( match self.peek()
      {
        Some( found ) => self.error( format!( "expected '{expected}', found '{found}'" ) ),
        None => self.error( format!( "expected '{expected}', found the end of the text" ) ),
      })
    }

    /// Reads a kind's name: the ASCII letters and digits before its `(`, if any.
    fn name( &mut self ) -> String
    {
      self.skip_whitespace();
      let start = self.position;
      while self.peek().is_some_and( | c | c.is_ascii_alphanumeric() )
      {
        self.position += 1;
      }
      self.chars[ start..self.position ].iter().collect()
    }

    /// Reads one text slot — an enum choice, a field name, a delimiter — up to the first
    /// unescaped character in `stops`. `\` takes the next character literally; unescaped
    /// whitespace around the slot is trimmed; an unescaped `(` is an error.
    fn slot( &mut self, stops : &[ char ] ) -> Result< String, Error >
    {
      let mut pieces : Vec< ( char, bool ) > = Vec::new();
      while let Some( c ) = self.peek()
      {
        if stops.contains( &c )
        {
          break;
        }
        self.position += 1;
        match c
        {
          '\\' =>
          {
            let escaped = self.peek().ok_or_else( || self.error( "'\\' at the end of the text escapes nothing" ) )?;
            self.position += 1;
            pieces.push( ( escaped, true ) );
          },
          '(' => return Err( self.error( "an unescaped '(' can't appear in a name or a choice; write '\\('" ) ),
          _ => pieces.push( ( c, false ) ),
        }
      }
      let kept = | piece : &( char, bool ) | piece.1 || !piece.0.is_whitespace();
      let start = pieces.iter().position( kept ).unwrap_or( pieces.len() );
      let end = pieces.iter().rposition( kept ).map_or( start, | last | last + 1 );
      Ok( pieces[ start..end ].iter().map( | piece | piece.0 ).collect() )
    }

    /// Reads a delimiter slot: empty means none.
    fn delimiter( &mut self ) -> Result< Option< char >, Error >
    {
      let slot = self.slot( &[ ',', ')' ] )?;
      let mut chars = slot.chars();
      match ( chars.next(), chars.next() )
      {
        ( None, _ ) => Ok( None ),
        ( Some( delimiter ), None ) => Ok( Some( delimiter ) ),
        _ => Err( self.error( format!( "a delimiter is one character, found '{slot}'" ) ) ),
      }
    }

    fn kind( &mut self ) -> Result< Kind, Error >
    {
      let name = self.name();
      if !self.eat( '(' )
      {
        return match name.as_str()
        {
          "String" => Ok( Kind::String ),
          "Integer" => Ok( Kind::Integer ),
          "Float" => Ok( Kind::Float ),
          "Boolean" => Ok( Kind::Boolean ),
          "Path" => Ok( Kind::Path ),
          "File" => Ok( Kind::File ),
          "Directory" => Ok( Kind::Directory ),
          "Url" => Ok( Kind::Url ),
          "DateTime" => Ok( Kind::DateTime ),
          "Pattern" => Ok( Kind::Pattern ),
          "JsonString" => Ok( Kind::JsonString ),
          "Object" => Ok( Kind::Object ),
          "Bytes" => Ok( Kind::Bytes ),
          "Enum" | "List" | "Map" | "Nullable" | "Union" | "Record" => Err( self.error( format!( "{name} needs parameters: {name}(...)" ) ) ),
          "" => Err( match self.peek()
          {
            Some( found ) => self.error( format!( "expected a kind, found '{found}'" ) ),
            None => self.error( "expected a kind, found the end of the text" ),
          }),
          // "Unknown kind: <name>" is the documented message (invariant 007)
          _ => Err( self.error( format!( "Unknown kind: {name}" ) ) ),
        };
      }
      let kind = match name.as_str()
      {
        "Enum" =>
        {
          let mut choices = Vec::new();
          loop
          {
            let choice = self.slot( &[ ',', ')' ] )?;
            if choice.is_empty()
            {
              return Err( self.error( "an Enum choice is empty" ) );
            }
            choices.push( choice );
            if !self.eat( ',' )
            {
              break;
            }
          }
          Kind::Enum( choices )
        },
        "List" =>
        {
          let item = self.kind()?;
          let delimiter = if self.eat( ',' ) { self.delimiter()? } else { None };
          Kind::List( Box::new( item ), delimiter )
        },
        "Map" =>
        {
          let key = self.kind()?;
          self.expect( ',' )?;
          let value = self.kind()?;
          let ( mut entry, mut key_value ) = ( None, None );
          if self.eat( ',' )
          {
            entry = self.delimiter()?;
            if self.eat( ',' )
            {
              key_value = self.delimiter()?;
            }
          }
          Kind::Map( Box::new( key ), Box::new( value ), entry, key_value )
        },
        "Nullable" => Kind::Nullable( Box::new( self.kind()? ) ),
        "Union" =>
        {
          let mut members = vec![ self.kind()? ];
          while self.eat( ',' )
          {
            members.push( self.kind()? );
          }
          if members.len() < 2
          {
            return Err( self.error( "a Union needs at least two kinds" ) );
          }
          Kind::Union( members )
        },
        "Record" =>
        {
          let mut fields = Vec::new();
          loop
          {
            let field_name = self.slot( &[ ',', ')', ':', '?' ] )?;
            if field_name.is_empty()
            {
              return Err( self.error( "a Record field needs a name" ) );
            }
            let optional = self.eat( '?' );
            self.expect( ':' )?;
            let field_kind = self.kind()?;
            fields.push( FieldDefinition::new( field_name, field_kind ).with_optional( optional ) );
            if !self.eat( ',' )
            {
              break;
            }
          }
          Kind::Record( fields )
        },
        _ => return Err( self.error( format!( "Unknown kind: {name}" ) ) ),
      };
      self.expect( ')' )?;
      Ok( kind )
    }
  }

  impl core::str::FromStr for Kind
  {
    type Err = Error;

    fn from_str( text : &str ) -> Result< Self, Self::Err >
    {
      let mut reader = KindReader { text, chars : text.chars().collect(), position : 0 };
      let kind = reader.kind()?;
      reader.skip_whitespace();
      match reader.peek()
      {
        Some( extra ) => Err( reader.error( format!( "unexpected '{extra}' after the kind" ) ) ),
        None => Ok( kind ),
      }
    }
  }

  impl core::convert::TryFrom< String > for Kind
  {
    type Error = crate::error::Error;

    fn try_from( s : String ) -> Result< Self, Self::Error >
    {
      s.parse()
    }
  }

  impl< 'de > serde::Deserialize< 'de > for Kind
  {
    fn deserialize< D >( deserializer : D ) -> Result< Self, D::Error >
    where
      D : serde::Deserializer< 'de >,
    {
      let s = String::deserialize( deserializer )?;
      s.parse().map_err( serde::de::Error::custom )
    }
  }

  /// Writes the text form, the one `Deserialize` reads: serialize-then-deserialize round-trips.
  impl serde::Serialize for Kind
  {
    fn serialize< S >( &self, serializer : S ) -> Result< S::Ok, S::Error >
    where
      S : serde::Serializer,
    {
      serializer.collect_str( self )
    }
  }

  /// Writes `text` as one slot `KindReader::slot` reads back unchanged: `\`, `,`, `(`, `)`,
  /// each of `specials`, and whitespace at either end are escaped with `\`.
  fn write_slot( f : &mut core::fmt::Formatter< '_ >, text : &str, specials : &[ char ] ) -> core::fmt::Result
  {
    let last = text.chars().count().saturating_sub( 1 );
    for ( index, c ) in text.chars().enumerate()
    {
      let at_edge = index == 0 || index == last;
      if matches!( c, '\\' | ',' | '(' | ')' ) || specials.contains( &c ) || ( at_edge && c.is_whitespace() )
      {
        f.write_str( "\\" )?;
      }
      write!( f, "{c}" )?;
    }
    Ok( () )
  }

  fn write_delimiter( f : &mut core::fmt::Formatter< '_ >, delimiter : Option< char > ) -> core::fmt::Result
  {
    match delimiter
    {
      Some( delimiter ) => write_slot( f, &delimiter.to_string(), &[] ),
      None => Ok( () ),
    }
  }

  /// The text form: `Map(String,Integer,,:)`, `Record(id:Integer,note?:String)`. Parses back
  /// to the same kind; a record's field descriptions and sensitivity aren't part of it.
  impl core::fmt::Display for Kind
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      match self
      {
        Kind::String => f.write_str( "String" ),
        Kind::Integer => f.write_str( "Integer" ),
        Kind::Float => f.write_str( "Float" ),
        Kind::Boolean => f.write_str( "Boolean" ),
        Kind::Path => f.write_str( "Path" ),
        Kind::File => f.write_str( "File" ),
        Kind::Directory => f.write_str( "Directory" ),
        Kind::Url => f.write_str( "Url" ),
        Kind::DateTime => f.write_str( "DateTime" ),
        Kind::Pattern => f.write_str( "Pattern" ),
        Kind::JsonString => f.write_str( "JsonString" ),
        Kind::Object => f.write_str( "Object" ),
        Kind::Bytes => f.write_str( "Bytes" ),
        Kind::Enum( choices ) =>
        {
          f.write_str( "Enum(" )?;
          for ( index, choice ) in choices.iter().enumerate()
          {
            if index > 0
            {
              f.write_str( "," )?;
            }
            write_slot( f, choice, &[] )?;
          }
          f.write_str( ")" )
        },
        Kind::List( item, delimiter ) =>
        {
          write!( f, "List({item}" )?;
          if delimiter.is_some()
          {
            f.write_str( "," )?;
            write_delimiter( f, *delimiter )?;
          }
          f.write_str( ")" )
        },
        Kind::Map( key, value, entry, key_value ) =>
        {
          write!( f, "Map({key},{value}" )?;
          if entry.is_some() || key_value.is_some()
          {
            f.write_str( "," )?;
            write_delimiter( f, *entry )?;
          }
          if key_value.is_some()
          {
            f.write_str( "," )?;
            write_delimiter( f, *key_value )?;
          }
          f.write_str( ")" )
        },
        Kind::Nullable( inner ) => write!( f, "Nullable({inner})" ),
        Kind::Union( members ) =>
        {
          f.write_str( "Union(" )?;
          for ( index, member ) in members.iter().enumerate()
          {
            if index > 0
            {
              f.write_str( "," )?;
            }
            write!( f, "{member}" )?;
          }
          f.write_str( ")" )
        },
        Kind::Record( fields ) =>
        {
          f.write_str( "Record(" )?;
          for ( index, field ) in fields.iter().enumerate()
          {
            if index > 0
            {
              f.write_str( "," )?;
            }
            write_slot( f, &field.name, &[ ':', '?' ] )?;
            if field.optional
            {
              f.write_str( "?" )?;
            }
            write!( f, ":{}", field.kind )?;
          }
          f.write_str( ")" )
        },
      }
    }
  }
