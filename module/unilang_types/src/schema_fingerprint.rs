//! `SchemaFingerprint` — a stable 64-bit identity of a schema's shape, so a host can recognize
//! identical schemas, and deduplicate them, across commands, registries and processes.
//!
//! Each schema has one canonical byte encoding, hashed with FNV-1a. What the encoding includes
//! is what a fingerprint promises; what it leaves out (descriptions, record field order) can
//! change without changing the fingerprint. The encoding is part of the contract — changing it
//! changes every fingerprint — so `module/unilang/tests/data/schema_fingerprint.rs` pins known values.

use crate::error_schema::ErrorSchema;
use crate::kind::Kind;
use crate::output_schema::OutputSchema;

  ///
  /// A stable 64-bit identity of a schema's shape: equal for schemas that promise consumers
  /// the same data, different (barring a one-in-2⁶⁴ collision) for schemas that don't.
  ///
  /// Kinds share a fingerprint exactly when `Kind::has_same_shape` calls them the same: the
  /// same kinds throughout, records matching field for field by name, kind, optionality and
  /// sensitivity. Descriptions and record field order don't count. `OutputSchema`,
  /// `ErrorSchema` and unilang's `CommandDefinition` each have one too, so commands sharing a
  /// result shape, or a whole interface, can be grouped by it.
  ///
  /// The value depends on nothing but the schema — not the process, platform, Rust version or
  /// build — so one written down by one program (a plugin, a client, a cache) can be compared
  /// with one computed by another. Its text form is 16 lowercase hex digits.
  ///
  /// It identifies, it doesn't authenticate: FNV-1a isn't a cryptographic hash, so a matching
  /// fingerprint is no proof that a schema an adversary supplied is the expected one.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang_types::{ Kind, SchemaFingerprint };
  ///
  /// let a : Kind = "Record(id:Integer,name:String)".parse().unwrap();
  /// let b : Kind = "Record(name:String,id:Integer)".parse().unwrap();
  /// assert_eq!( a.fingerprint(), b.fingerprint() );
  /// assert_ne!( a.fingerprint(), Kind::String.fingerprint() );
  ///
  /// let text = a.fingerprint().to_string();
  /// assert_eq!( text.len(), 16 );
  /// assert_eq!( text.parse::< SchemaFingerprint >().unwrap(), a.fingerprint() );
  /// ```
  #[ derive( Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord ) ]
  pub struct SchemaFingerprint( u64 );

  impl core::fmt::Display for SchemaFingerprint
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      write!( f, "{:016x}", self.0 )
    }
  }

  impl core::str::FromStr for SchemaFingerprint
  {
    type Err = String;

    /// Reads the 16 hex digits `Display` writes, in either case.
    fn from_str( text : &str ) -> Result< Self, String >
    {
      // `from_str_radix` alone would also take a sign and fewer digits
      if text.len() != 16 || !text.bytes().all( | byte | byte.is_ascii_hexdigit() )
      {
        return Err( format!( "invalid schema fingerprint '{text}': expected 16 hex digits" ) );
      }
      u64::from_str_radix( text, 16 ).map( Self ).map_err( | error | format!( "invalid schema fingerprint '{text}': {error}" ) )
    }
  }

  impl Kind
  {
    /// This kind's `SchemaFingerprint`: equal exactly for kinds `has_same_shape` calls the
    /// same — descriptions and record field order don't count.
    #[ must_use ]
    pub fn fingerprint( &self ) -> SchemaFingerprint
    {
      let mut encoding = SchemaEncoding::new( "Kind" );
      encoding.kind( self );
      encoding.fingerprint()
    }
  }

  impl OutputSchema
  {
    /// This schema's `SchemaFingerprint`: its kind, compared as `Kind::fingerprint` compares
    /// kinds, and whether the whole result is sensitive. The description doesn't count.
    #[ must_use ]
    pub fn fingerprint( &self ) -> SchemaFingerprint
    {
      let mut encoding = SchemaEncoding::new( "OutputSchema" );
      encoding.output_schema( self );
      encoding.fingerprint()
    }
  }

  impl ErrorSchema
  {
    /// This schema's `SchemaFingerprint`: the declared codes, each with the shape of its
    /// details. Declaration order and descriptions don't count.
    #[ must_use ]
    pub fn fingerprint( &self ) -> SchemaFingerprint
    {
      let mut encoding = SchemaEncoding::new( "ErrorSchema" );
      encoding.error_schema( self );
      encoding.fingerprint()
    }
  }

  ///
  /// The canonical bytes a `SchemaFingerprint` hashes. Every string is length-prefixed and
  /// every kind starts with its name, so different schemas never encode alike.
  ///
  /// `Kind`, `OutputSchema` and `ErrorSchema` encode themselves through it; a schema built from
  /// them elsewhere — unilang's `CommandDefinition` — appends its own parts with the same
  /// primitives, so its fingerprint follows the same rules.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang_types::{ Kind, SchemaEncoding };
  ///
  /// let encode = | names : &[ &str ] |
  /// {
  ///   let mut encoding = SchemaEncoding::new( "Pair" );
  ///   encoding.kind( &Kind::Integer );
  ///   encoding.set( names.iter(), | encoding, name | encoding.text( name ) );
  ///   encoding.fingerprint()
  /// };
  /// assert_eq!( encode( &[ "a", "b" ] ), encode( &[ "b", "a" ] ) );
  /// assert_ne!( encode( &[ "a" ] ), encode( &[ "a", "b" ] ) );
  /// ```
  #[ derive( Debug ) ]
  pub struct SchemaEncoding
  {
    bytes : Vec< u8 >,
  }

  impl SchemaEncoding
  {
    /// An encoding that starts with `domain`, so a kind and an output schema of that kind
    /// don't share a fingerprint.
    #[ must_use ]
    pub fn new( domain : &str ) -> Self
    {
      let mut encoding = Self { bytes : Vec::new() };
      encoding.text( domain );
      encoding
    }

    /// The fingerprint of everything appended so far. FNV-1a, 64-bit: specified,
    /// platform-independent and dependency-free.
    #[ must_use ]
    pub fn fingerprint( &self ) -> SchemaFingerprint
    {
      const OFFSET_BASIS : u64 = 0xcbf2_9ce4_8422_2325;
      const PRIME : u64 = 0x0000_0100_0000_01b3;
      SchemaFingerprint( self.bytes.iter().fold( OFFSET_BASIS, | hash, byte | ( hash ^ u64::from( *byte ) ).wrapping_mul( PRIME ) ) )
    }

    /// Appends a count, such as how many parts follow.
    pub fn count( &mut self, count : usize )
    {
      self.bytes.extend_from_slice( &( count as u64 ).to_le_bytes() );
    }

    /// Appends `text`, length-prefixed.
    pub fn text( &mut self, text : &str )
    {
      self.count( text.len() );
      self.bytes.extend_from_slice( text.as_bytes() );
    }

    /// Appends a flag.
    pub fn flag( &mut self, flag : bool )
    {
      self.bytes.push( u8::from( flag ) );
    }

    fn delimiter( &mut self, delimiter : Option< char > )
    {
      match delimiter
      {
        None => self.flag( false ),
        Some( delimiter ) =>
        {
          self.flag( true );
          self.bytes.extend_from_slice( &u32::from( delimiter ).to_le_bytes() );
        },
      }
    }

    /// Appends `parts` so that the order they come in doesn't count: each is encoded on its
    /// own, by `encode`, and the encodings go in sorted.
    pub fn set< T >( &mut self, parts : impl Iterator< Item = T >, encode : impl Fn( &mut SchemaEncoding, T ) )
    {
      let mut encoded : Vec< Vec< u8 > > = parts.map( | part |
      {
        let mut encoding = SchemaEncoding { bytes : Vec::new() };
        encode( &mut encoding, part );
        encoding.bytes
      }).collect();
      encoded.sort();
      self.count( encoded.len() );
      for part in encoded
      {
        self.count( part.len() );
        self.bytes.extend_from_slice( &part );
      }
    }

    /// Appends `kind`: equal encodings exactly for kinds `Kind::has_same_shape` calls the same.
    pub fn kind( &mut self, kind : &Kind )
    {
      match kind
      {
        Kind::String => self.text( "String" ),
        Kind::Integer => self.text( "Integer" ),
        Kind::Float => self.text( "Float" ),
        Kind::Boolean => self.text( "Boolean" ),
        Kind::Path => self.text( "Path" ),
        Kind::File => self.text( "File" ),
        Kind::Directory => self.text( "Directory" ),
        Kind::Url => self.text( "Url" ),
        Kind::DateTime => self.text( "DateTime" ),
        Kind::Pattern => self.text( "Pattern" ),
        Kind::JsonString => self.text( "JsonString" ),
        Kind::Object => self.text( "Object" ),
        Kind::Bytes => self.text( "Bytes" ),
        // Choice and member order count, as they do for `has_same_shape`
        Kind::Enum( choices ) =>
        {
          self.text( "Enum" );
          self.count( choices.len() );
          for choice in choices
          {
            self.text( choice );
          }
        },
        Kind::Union( members ) =>
        {
          self.text( "Union" );
          self.count( members.len() );
          for member in members
          {
            self.kind( member );
          }
        },
        Kind::List( item, delimiter ) =>
        {
          self.text( "List" );
          self.delimiter( *delimiter );
          self.kind( item );
        },
        Kind::Map( key, value, entry, key_value ) =>
        {
          self.text( "Map" );
          self.delimiter( *entry );
          self.delimiter( *key_value );
          self.kind( key );
          self.kind( value );
        },
        Kind::Nullable( inner ) =>
        {
          self.text( "Nullable" );
          self.kind( inner );
        },
        Kind::Record( fields ) =>
        {
          self.text( "Record" );
          self.set( fields.iter(), | encoding, field |
          {
            encoding.text( &field.name );
            encoding.flag( field.optional );
            encoding.flag( field.sensitive );
            encoding.kind( &field.kind );
          });
        },
      }
    }

    /// Appends `output`'s kind and whether the whole result is sensitive.
    pub fn output_schema( &mut self, output : &OutputSchema )
    {
      self.flag( output.sensitive );
      self.kind( &output.kind );
    }

    /// Appends `errors`' codes, each with the shape of its details, in any order.
    pub fn error_schema( &mut self, errors : &ErrorSchema )
    {
      self.set( errors.errors().iter(), | encoding, error |
      {
        encoding.text( error.code.as_str() );
        match &error.details
        {
          None => encoding.flag( false ),
          Some( details ) =>
          {
            encoding.flag( true );
            encoding.kind( details );
          },
        }
      });
    }
  }
