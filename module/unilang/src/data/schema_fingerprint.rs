//! `CommandDefinition::schema_fingerprint` — the `SchemaFingerprint` of a command's whole
//! interface, so a host can group commands sharing one and a caller can tell when the one it
//! was built against changed.
//!
//! `SchemaFingerprint` and its encoding, `SchemaEncoding`, live in `unilang_types` with the
//! kinds and schemas they encode; a command appends its arguments with the same primitives.
//! The encoding is part of the contract — changing it changes every fingerprint — so
//! `tests/data/schema_fingerprint.rs` pins known values.

use unilang_types::{ SchemaEncoding, SchemaFingerprint };
use super::argument_types::ArgumentDefinition;
use super::command_definition::CommandDefinition;

  impl CommandDefinition
  {
    /// The `SchemaFingerprint` of what a caller sends this command and gets back: the
    /// arguments in declaration order (positional binding depends on it), each with its name,
    /// kind, attributes, validation rules and aliases; the output schema; the declared errors.
    ///
    /// Descriptions, hints, tags and examples don't count, and neither do the command's name,
    /// version and semantics: commands with the same interface share a fingerprint, and a
    /// command whose interface changed without a version bump gets a new one — so a caller
    /// holding the fingerprint it was built against can tell before calling.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use unilang::data::{ ArgumentDefinition, CommandDefinition, Kind };
    ///
    /// let resize = | description : &str, width : Kind | CommandDefinition::former()
    ///   .name( ".resize" )
    ///   .description( description )
    ///   .arguments( vec![ ArgumentDefinition::former().name( "width" ).kind( width ).end() ] )
    ///   .output_schema( Kind::String )
    ///   .end();
    ///
    /// let built_against = resize( "Resizes an image", Kind::Integer ).schema_fingerprint();
    /// assert_eq!( resize( "Scales an image", Kind::Integer ).schema_fingerprint(), built_against );
    /// assert_ne!( resize( "Resizes an image", Kind::Float ).schema_fingerprint(), built_against );
    /// ```
    #[ must_use ]
    pub fn schema_fingerprint( &self ) -> SchemaFingerprint
    {
      let mut encoding = SchemaEncoding::new( "Command" );
      encoding.count( self.arguments().len() );
      for argument in self.arguments()
      {
        encode_argument( &mut encoding, argument );
      }
      encoding.output_schema( self.output_schema() );
      encoding.error_schema( self.error_schema() );
      encoding.fingerprint()
    }
  }

  /// Appends `argument`'s part of a command's interface: its name, kind and attributes, its
  /// validation rules and its aliases.
  fn encode_argument( encoding : &mut SchemaEncoding, argument : &ArgumentDefinition )
  {
    let attributes = &argument.attributes;
    encoding.text( &argument.name );
    encoding.kind( &argument.kind );
    encoding.flag( attributes.optional );
    encoding.flag( attributes.multiple );
    match &attributes.default
    {
      None => encoding.flag( false ),
      Some( default ) =>
      {
        encoding.flag( true );
        encoding.text( default );
      },
    }
    encoding.flag( attributes.sensitive );
    encoding.flag( attributes.interactive );
    // Every rule applies and an alias is just another name, so neither order counts
    encoding.set( argument.validation_rules.iter(), | encoding, rule | encoding.text( &rule.to_string() ) );
    encoding.set( argument.aliases.iter(), | encoding, alias | encoding.text( alias ) );
  }
