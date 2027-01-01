//! `SchemaFingerprint`: a stable identity of a schema's shape, so identical schemas can be
//! recognized — and deduplicated — across commands, registries and processes (FR-REG-17).
//!
//! The pinned values in `fingerprints_are_stable` were derived from the encoding
//! `src/data/schema_fingerprint.rs` documents, outside this implementation, rather than copied
//! from its output: a plugin, client or cache that wrote a fingerprint down must keep getting
//! the same one.

use std::collections::{ HashMap, HashSet };
use unilang::data::{ ArgumentDefinition, CommandDefinition, Effect, ErrorCode, ErrorDefinition, ErrorSchema, FieldDefinition, Kind, OutputSchema, SchemaFingerprint, ValidationRule };

fn kind( text : &str ) -> Kind
{
  text.parse().unwrap()
}

fn code( text : &str ) -> ErrorCode
{
  ErrorCode::custom( text ).unwrap()
}

fn declared( errors : Vec< ErrorDefinition > ) -> ErrorSchema
{
  ErrorSchema::new( errors ).unwrap()
}

fn width() -> ArgumentDefinition
{
  ArgumentDefinition::new( "width", Kind::Integer )
}

fn height() -> ArgumentDefinition
{
  ArgumentDefinition::new( "height", Kind::Integer )
}

/// `.resize` with the given interface.
fn resize_with( arguments : Vec< ArgumentDefinition >, output : OutputSchema, errors : ErrorSchema ) -> CommandDefinition
{
  CommandDefinition::former()
    .name( ".resize" )
    .description( "Resizes an image" )
    .arguments( arguments )
    .output_schema( output )
    .error_schema( errors )
    .end()
}

/// `.resize( width ) -> String`, declaring no errors.
fn resize() -> CommandDefinition
{
  resize_with( vec![ width() ], OutputSchema::new( Kind::String ), ErrorSchema::default() )
}

#[ test ]
fn fingerprints_are_stable()
{
  assert_eq!( Kind::String.fingerprint().to_string(), "2324391467501dd4" );
  assert_eq!( kind( "Record(id:Integer,note?:String)" ).fingerprint().to_string(), "197238319143af9f" );
  assert_eq!( OutputSchema::new( Kind::String ).fingerprint().to_string(), "5f5bd6a958106dd2" );
  assert_eq!( resize().schema_fingerprint().to_string(), "9011ba32daa1545f" );
}

/// For every pair of these kinds, equal fingerprints and `has_same_shape` agree — so
/// different shapes, however close, get different fingerprints.
#[ test ]
fn fingerprints_agree_with_has_same_shape()
{
  let kinds = vec!
  [
    Kind::String, Kind::Integer, Kind::Float, Kind::Boolean, Kind::Path, Kind::File, Kind::Directory,
    Kind::Url, Kind::DateTime, Kind::Pattern, Kind::JsonString, Kind::Object, Kind::Bytes,
    kind( "Enum(low,high)" ), kind( "Enum(high,low)" ), kind( "Enum(low)" ), kind( "Enum(lo,whigh)" ),
    kind( "List(Integer)" ), kind( "List(Integer,;)" ), kind( "List(String)" ), kind( "List(List(Integer))" ),
    kind( "Map(String,Integer)" ), kind( "Map(String,Integer,;)" ), kind( "Map(String,Integer,,:)" ), kind( "Map(Integer,String)" ),
    kind( "Nullable(String)" ), kind( "Nullable(Integer)" ),
    kind( "Union(Integer,String)" ), kind( "Union(String,Integer)" ), kind( "Union(Integer,String,Bytes)" ),
    kind( "Record(id:Integer)" ), kind( "Record(id?:Integer)" ), kind( "Record(id:String)" ), kind( "Record(key:Integer)" ),
    kind( "Record(id:Integer,name:String)" ), kind( "Record(name:String,id:Integer)" ),
    Kind::Record( vec![ FieldDefinition::new( "id", Kind::Integer ).with_sensitive( true ) ] ),
    Kind::Record( vec![ FieldDefinition::new( "id", Kind::Integer ).with_description( "the key" ) ] ),
    kind( "List(Record(id:Integer))" ), kind( "List(Record(id?:Integer))" ),
  ];
  for a in &kinds
  {
    for b in &kinds
    {
      assert_eq!( a.has_same_shape( b ), a.fingerprint() == b.fingerprint(), "{a:?} vs {b:?}" );
    }
  }
}

/// Descriptions and record field order, nested ones included, don't change a fingerprint.
#[ test ]
fn descriptions_and_field_order_do_not_count()
{
  let described = Kind::Record( vec!
  [
    FieldDefinition::new( "name", Kind::String ).with_description( "display name" ),
    FieldDefinition::new( "id", Kind::Integer ).with_description( "primary key" ),
  ]);
  assert_eq!( described.fingerprint(), kind( "Record(id:Integer,name:String)" ).fingerprint() );
  assert_eq!
  (
    kind( "List(Union(Integer,Record(b:String,a?:Bytes)))" ).fingerprint(),
    kind( "List(Union(Integer,Record(a?:Bytes,b:String)))" ).fingerprint(),
  );
}

/// The text form is 16 hex digits and reads back; anything else is refused.
#[ test ]
fn text_form_reads_back()
{
  let fingerprint = kind( "Record(id:Integer,note?:String)" ).fingerprint();
  let text = fingerprint.to_string();
  assert_eq!( text.parse::< SchemaFingerprint >(), Ok( fingerprint ) );
  assert_eq!( text.to_uppercase().parse::< SchemaFingerprint >(), Ok( fingerprint ) );
  for bad in [ "", "197238319143af9", "197238319143af9f0", "+97238319143af9f", "197238319143af9g", " 97238319143af9f" ]
  {
    let error = bad.parse::< SchemaFingerprint >().unwrap_err();
    assert!( error.contains( "16 hex digits" ), "{bad:?}: {error}" );
  }
}

/// An output schema counts its kind and whole-result sensitivity, not its description, and
/// doesn't share its bare kind's fingerprint.
#[ test ]
fn output_schema_counts_kind_and_sensitivity()
{
  let plain = OutputSchema::new( Kind::String ).fingerprint();
  assert_eq!( OutputSchema::new( Kind::String ).with_description( "the new path" ).fingerprint(), plain );
  assert_ne!( OutputSchema::new( Kind::String ).with_sensitive( true ).fingerprint(), plain );
  assert_ne!( OutputSchema::new( Kind::Integer ).fingerprint(), plain );
  assert_ne!( Kind::String.fingerprint(), plain );
}

/// Declared errors count by code and details shape, not by order or description.
#[ test ]
fn error_schema_counts_codes_and_details()
{
  let locked = | description : &str, details : &str | ErrorDefinition::new( code( "ops.TARGET_LOCKED" ), description ).with_details( kind( details ) );
  let missing = || ErrorDefinition::new( code( "ops.NO_TARGET" ), "No such target" );
  let both = declared( vec![ locked( "Held by another deployment", "Record(holder:String)" ), missing() ] ).fingerprint();

  assert_eq!( declared( vec![ missing(), locked( "Held by another deployment", "Record(holder:String)" ) ] ).fingerprint(), both );
  assert_eq!( declared( vec![ locked( "Reworded", "Record(holder:String)" ), missing() ] ).fingerprint(), both );

  let mut seen = HashSet::from( [ both ] );
  for changed in
  [
    declared( vec![ locked( "", "Record(holder:String)" ) ] ),
    declared( vec![ ErrorDefinition::new( code( "ops.TARGET_LOCKED" ), "" ), missing() ] ),
    declared( vec![ locked( "", "Record(holder:Integer)" ), missing() ] ),
    declared( vec![ locked( "", "Record(holder:String)" ), ErrorDefinition::new( code( "ops.NO_HOST" ), "" ) ] ),
    ErrorSchema::default(),
  ]
  {
    assert!( seen.insert( changed.fingerprint() ), "{changed:?} must have a fingerprint of its own" );
  }
}

/// A command's fingerprint counts what a caller sends and gets back, and nothing else: each
/// change below gets a fingerprint of its own, while renaming, rewording, re-versioning and
/// reclassifying keep it.
#[ test ]
fn command_fingerprint_counts_the_interface_only()
{
  let base = resize().schema_fingerprint();

  let mut described = width().with_description( "pixels" );
  described.hint = "px".to_string();
  described.tags = vec![ "size".to_string() ];
  let restyled = CommandDefinition::former()
    .name( ".scale" )
    .description( "Scales an image" )
    .hint( "scale" )
    .version( "2.0.0" )
    .arguments( vec![ described ] )
    .output_schema( OutputSchema::new( Kind::String ).with_description( "the new path" ) )
    .effect( Effect::Mutating )
    .idempotent( true )
    .tags( vec![ "image".to_string() ] )
    .end();
  assert_eq!( restyled.schema_fingerprint(), base );

  let with_argument = | argument : ArgumentDefinition | resize_with( vec![ argument ], OutputSchema::new( Kind::String ), ErrorSchema::default() );
  let mut multiple = width();
  multiple.attributes.multiple = true;
  let mut aliased = width();
  aliased.aliases = vec![ "w".to_string() ];
  let mut seen = HashSet::from( [ base ] );
  for changed in
  [
    with_argument( ArgumentDefinition::new( "w", Kind::Integer ) ),
    with_argument( ArgumentDefinition::new( "width", Kind::Float ) ),
    with_argument( width().with_optional( None::< String > ) ),
    with_argument( width().with_optional( Some( "640" ) ) ),
    with_argument( width().with_optional( Some( "1024" ) ) ),
    with_argument( multiple ),
    with_argument( width().with_sensitive( true ) ),
    with_argument( width().with_interactive( true ) ),
    with_argument( width().with_validation_rules( vec![ ValidationRule::Min( 1.0 ) ] ) ),
    with_argument( aliased ),
    resize_with( vec![], OutputSchema::new( Kind::String ), ErrorSchema::default() ),
    resize_with( vec![ width(), height() ], OutputSchema::new( Kind::String ), ErrorSchema::default() ),
    resize_with( vec![ height(), width() ], OutputSchema::new( Kind::String ), ErrorSchema::default() ),
    resize_with( vec![ width() ], OutputSchema::new( Kind::Bytes ), ErrorSchema::default() ),
    resize_with( vec![ width() ], OutputSchema::new( Kind::String ).with_sensitive( true ), ErrorSchema::default() ),
    resize_with( vec![ width() ], OutputSchema::new( Kind::String ), declared( vec![ ErrorDefinition::new( code( "image.TOO_LARGE" ), "" ) ] ) ),
  ]
  {
    assert!( seen.insert( changed.schema_fingerprint() ), "{changed:?} must have a fingerprint of its own" );
  }
}

/// Every rule applies and an alias is just another name, so their order doesn't count.
#[ test ]
fn rule_and_alias_order_do_not_count()
{
  let constrained = | rules : Vec< ValidationRule >, aliases : &[ &str ] |
  {
    let mut argument = width().with_validation_rules( rules );
    argument.aliases = aliases.iter().map( | alias | ( *alias ).to_string() ).collect();
    resize_with( vec![ argument ], OutputSchema::new( Kind::String ), ErrorSchema::default() ).schema_fingerprint()
  };
  assert_eq!
  (
    constrained( vec![ ValidationRule::Min( 1.0 ), ValidationRule::Max( 4096.0 ) ], &[ "w", "wd" ] ),
    constrained( vec![ ValidationRule::Max( 4096.0 ), ValidationRule::Min( 1.0 ) ], &[ "wd", "w" ] ),
  );
}

/// Grouping a registry's commands by output fingerprint finds the shapes they share — the
/// deduplication a projection emitting each shared schema once performs.
#[ test ]
fn commands_sharing_a_shape_group_together()
{
  let job = kind( "Record(id:String,state:Enum(queued,running,done))" );
  let job_reordered = kind( "Record(state:Enum(queued,running,done),id:String)" );
  let mut registry = unilang::registry::CommandRegistry::new();
  for ( name, output ) in [ ( ".job.start", job.clone() ), ( ".job.status", job_reordered ), ( ".job.cancel", job ), ( ".job.count", Kind::Integer ) ]
  {
    registry.register( CommandDefinition::former().name( name ).description( "d" ).output_schema( output ).auto_help_enabled( false ).end() ).unwrap();
  }

  let mut by_shape : HashMap< SchemaFingerprint, Vec< String > > = HashMap::new();
  for ( name, command ) in registry.commands()
  {
    if name.starts_with( ".job." )
    {
      by_shape.entry( command.output_schema().fingerprint() ).or_default().push( name );
    }
  }
  let mut groups : Vec< Vec< String > > = by_shape.into_values().map( | mut names | { names.sort(); names } ).collect();
  groups.sort();
  assert_eq!( groups, vec![ vec![ ".job.cancel".to_string(), ".job.start".to_string(), ".job.status".to_string() ], vec![ ".job.count".to_string() ] ] );
}

/// A command gets the same fingerprint whether it was built in Rust, loaded from YAML, or
/// compiled into a static PHF entry.
#[ cfg( feature = "yaml_parser" ) ]
#[ test ]
fn every_definition_source_gives_the_same_fingerprint()
{
  use unilang::static_data::{ StaticArgumentAttributes, StaticArgumentDefinition, StaticCommandDefinition, StaticErrorDefinition, StaticFieldDefinition, StaticKind, StaticOutputSchema, StaticValidationRule };

  let built = resize_with
  (
    vec![ width().with_validation_rules( vec![ ValidationRule::Min( 1.0 ) ] ), height().with_optional( Some( "480" ) ) ],
    OutputSchema::new( kind( "Record(path:Path,bytes?:Integer)" ) ),
    declared( vec![ ErrorDefinition::new( code( "image.TOO_LARGE" ), "" ).with_details( Kind::Integer ) ] ),
  );

  let yaml = r#"
- name: .resize
  description: Resizes an image
  arguments:
    - name: width
      kind: Integer
      description: Target width
      hint: pixels
      attributes: { optional: false, multiple: false, sensitive: false, interactive: false }
      validation_rules: [ "min:1" ]
      aliases: []
      tags: []
    - name: height
      kind: Integer
      description: Target height
      hint: pixels
      attributes: { optional: true, multiple: false, default: "480", sensitive: false, interactive: false }
      validation_rules: []
      aliases: []
      tags: []
  output_schema: { kind: "Record(bytes?:Integer,path:Path)" }
  error_schema:
    - code: image.TOO_LARGE
      description: The result would exceed the limit
      details: Integer
"#;
  let loaded = unilang::loader::load_command_definitions_from_yaml_str( yaml ).unwrap().remove( 0 );

  static RULES : &[ StaticValidationRule ] = &[ StaticValidationRule::Min( 1.0 ) ];
  static ARGUMENTS : &[ StaticArgumentDefinition ] = &[
    StaticArgumentDefinition
    {
      name : "width",
      kind : StaticKind::Integer,
      attributes : StaticArgumentAttributes { optional : false, multiple : false, default : None, sensitive : false, interactive : false },
      hint : "",
      description : "",
      validation_rules : RULES,
      aliases : &[],
      tags : &[],
    },
    StaticArgumentDefinition
    {
      name : "height",
      kind : StaticKind::Integer,
      attributes : StaticArgumentAttributes { optional : true, multiple : false, default : Some( "480" ), sensitive : false, interactive : false },
      hint : "",
      description : "",
      validation_rules : &[],
      aliases : &[],
      tags : &[],
    },
  ];
  static FIELDS : &[ StaticFieldDefinition ] = &[
    StaticFieldDefinition::new( "path", StaticKind::Path ),
    StaticFieldDefinition::new( "bytes", StaticKind::Integer ).with_optional( true ),
  ];
  static ERRORS : &[ StaticErrorDefinition ] = &[
    StaticErrorDefinition { code : "image.TOO_LARGE", description : "", details : Some( StaticKind::Integer ) },
  ];
  static RESIZE : StaticCommandDefinition = StaticCommandDefinition::new( ".resize", "", "Resizes an image", StaticOutputSchema::new( StaticKind::Record( FIELDS ) ) )
    .with_arguments( ARGUMENTS )
    .with_error_schema( ERRORS );
  let compiled = CommandDefinition::from( &RESIZE );

  assert_eq!( loaded.schema_fingerprint(), built.schema_fingerprint() );
  assert_eq!( compiled.schema_fingerprint(), built.schema_fingerprint() );
}
