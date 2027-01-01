//!
//! # `output_schema` Field Static -> Dynamic Conversion Tests
//!
//! ## What This Tests
//!
//! That `output_schema` survives the `From<&'static StaticCommandDefinition> for CommandDefinition`
//! conversion, for the bare-scalar, single-record, list-of-records and nested-record cases,
//! for the `Bytes`/`Nullable`/`Union` kinds, and for a definition built with the
//! `StaticCommandDefinition::new()` constructor.
//!
//! ## Why This Matters
//!
//! `src/static_data/private/conversions.rs` destructures `StaticCommandDefinition` by an
//! exhaustive `let & StaticCommandDefinition { .. } = static_cmd;` pattern specifically so
//! the compiler errors if a field is silently dropped here (the BUG-088 failure mode: a field
//! added to the struct but never wired into the conversion, so static commands silently lose
//! data that YAML-sourced dynamic commands keep). These tests are the behavioral counterpart
//! of that compile-time guarantee — they confirm the *value*, not just that a value compiles.
//!
//! ## Failure Interpretation
//!
//! - Any failure here means `output_schema` is being dropped or mistranslated somewhere in
//!   the static -> dynamic conversion chain in `src/static_data/private/conversions.rs`.

use unilang::static_data::{ StaticCommandDefinition, StaticOutputSchema, StaticFieldDefinition, StaticKind };
use unilang::data::{ CommandDefinition, FieldDefinition, Kind, OutputSchema };

/// IN-2: a schema passed to `StaticCommandDefinition::new()` converts to exactly its dynamic
/// equivalent — kind, field order, optionality, sensitivity, and descriptions.
// test_kind: in_spec(IN-2)  [invariant/08_mandatory_output_schema]
#[ test ]
fn constructor_schema_converts_to_its_dynamic_equivalent()
{
  static FIELDS : &[ StaticFieldDefinition ] = &[
    StaticFieldDefinition::new( "path", StaticKind::Path ).with_description( "where it lives" ),
    StaticFieldDefinition::new( "size", StaticKind::Integer ).with_optional( true ),
    StaticFieldDefinition::new( "owner_token", StaticKind::String ).with_sensitive( true ),
  ];
  static STATIC_CMD : StaticCommandDefinition = StaticCommandDefinition::new
  (
    ".s",
    "",
    "d",
    StaticOutputSchema::new( StaticKind::List( &StaticKind::Record( FIELDS ), None ) )
      .with_description( "one row per file" ),
  );

  let dynamic_cmd = CommandDefinition::from( &STATIC_CMD );

  let expected = OutputSchema::new( Kind::List( Box::new( Kind::Record( vec!
  [
    FieldDefinition::new( "path", Kind::Path ).with_description( "where it lives" ),
    FieldDefinition::new( "size", Kind::Integer ).with_optional( true ),
    FieldDefinition::new( "owner_token", Kind::String ).with_sensitive( true ),
  ])), None ) )
    .with_description( "one row per file" );
  assert_eq!( dynamic_cmd.output_schema(), &expected );
}

/// Every new kind converts to its dynamic twin, nested inside records and lists, and a
/// sensitive schema stays sensitive.
#[ test ]
fn nested_and_new_kinds_convert_exactly()
{
  static OWNER : &[ StaticFieldDefinition ] = &[
    StaticFieldDefinition::new( "login", StaticKind::String ),
    StaticFieldDefinition::new( "avatar", StaticKind::Nullable( &StaticKind::Bytes ) ),
  ];
  static FIELDS : &[ StaticFieldDefinition ] = &[
    StaticFieldDefinition::new( "id", StaticKind::Union( &[ StaticKind::Integer, StaticKind::String ] ) ),
    StaticFieldDefinition::new( "owner", StaticKind::Record( OWNER ) ).with_optional( true ),
  ];
  static STATIC_CMD : StaticCommandDefinition = StaticCommandDefinition::new
  (
    ".nested",
    "",
    "d",
    StaticOutputSchema::new( StaticKind::Record( FIELDS ) ).with_sensitive( true ),
  );

  let schema = CommandDefinition::from( &STATIC_CMD ).output_schema().clone();

  assert_eq!( schema.kind.to_string(), "Record(id:Union(Integer,String),owner?:Record(login:String,avatar:Nullable(Bytes)))" );
  assert!( schema.sensitive );
}

#[ test ]
fn bare_scalar_output_schema_is_preserved()
{
  static SCHEMA : StaticOutputSchema = StaticOutputSchema::new( StaticKind::Integer )
    .with_description( "the computed total" );

  static STATIC_CMD : StaticCommandDefinition = StaticCommandDefinition
  {
    name : ".test_output_schema_scalar",
    namespace : "",
    description : "Test command with a scalar output_schema",
    hint : "",
    arguments : &[],
    routine_link : None,
    status : "stable",
    version : "1.0.0",
    tags : &[],
    aliases : &[],
    permissions : &[],
    idempotent : true,
    deprecation_message : "",
    http_method_hint : "",
    examples : &[],
    auto_help_enabled : true,
    category : "",
    show_version_in_help : true,
    short_desc : "",
    hidden_from_list : false,
    priority : 0,
    group : "",
    output_schema : SCHEMA,
    error_schema : &[],
    effect : None,
    surfaces : &[],
    annotations : &[],
  };

  let dynamic_cmd : CommandDefinition = ( &STATIC_CMD ).into();

  let schema = dynamic_cmd.output_schema();
  assert_eq!( schema.kind, Kind::Integer );
  assert_eq!( schema.description, "the computed total" );
  assert!( !schema.sensitive );
}

#[ test ]
fn record_output_schema_with_fields_is_preserved()
{
  static OUTPUT_FIELDS : &[ StaticFieldDefinition ] = &[
    StaticFieldDefinition::new( "id", StaticKind::String ).with_description( "the record id" ),
    StaticFieldDefinition::new( "nickname", StaticKind::String ).with_optional( true ),
  ];
  static SCHEMA : StaticOutputSchema = StaticOutputSchema::new( StaticKind::Record( OUTPUT_FIELDS ) )
    .with_description( "a user record" );

  static STATIC_CMD : StaticCommandDefinition = StaticCommandDefinition
  {
    name : ".test_output_schema_record",
    namespace : "",
    description : "Test command with a record output_schema",
    hint : "",
    arguments : &[],
    routine_link : None,
    status : "stable",
    version : "1.0.0",
    tags : &[],
    aliases : &[],
    permissions : &[],
    idempotent : true,
    deprecation_message : "",
    http_method_hint : "",
    examples : &[],
    auto_help_enabled : true,
    category : "",
    show_version_in_help : true,
    short_desc : "",
    hidden_from_list : false,
    priority : 0,
    group : "",
    output_schema : SCHEMA,
    error_schema : &[],
    effect : None,
    surfaces : &[],
    annotations : &[],
  };

  let dynamic_cmd : CommandDefinition = ( &STATIC_CMD ).into();

  let schema = dynamic_cmd.output_schema();
  assert_eq!( schema.description, "a user record" );
  let Kind::Record( fields ) = &schema.kind else { panic!( "expected a record, got {}", schema.kind ) };
  assert_eq!( fields.len(), 2 );

  assert_eq!( fields[ 0 ].name, "id" );
  assert_eq!( fields[ 0 ].kind, Kind::String );
  assert_eq!( fields[ 0 ].description, "the record id" );
  assert!( !fields[ 0 ].optional );

  assert_eq!( fields[ 1 ].name, "nickname" );
  assert!( fields[ 1 ].optional );
}

#[ test ]
fn list_of_object_output_schema_with_fields_is_preserved()
{
  static OUTPUT_FIELDS : &[ StaticFieldDefinition ] = &[
    StaticFieldDefinition::new( "display_path", StaticKind::String ),
    StaticFieldDefinition::new( "conversations", StaticKind::Integer ),
  ];
  static SCHEMA : StaticOutputSchema = StaticOutputSchema::new( StaticKind::List( &StaticKind::Record( OUTPUT_FIELDS ), None ) )
    .with_description( "one row per project" );

  static STATIC_CMD : StaticCommandDefinition = StaticCommandDefinition
  {
    name : ".test_output_schema_list_of_objects",
    namespace : "",
    description : "Test command with a list-of-records output_schema",
    hint : "",
    arguments : &[],
    routine_link : None,
    status : "stable",
    version : "1.0.0",
    tags : &[],
    aliases : &[],
    permissions : &[],
    idempotent : true,
    deprecation_message : "",
    http_method_hint : "",
    examples : &[],
    auto_help_enabled : true,
    category : "",
    show_version_in_help : true,
    short_desc : "",
    hidden_from_list : false,
    priority : 0,
    group : "",
    output_schema : SCHEMA,
    error_schema : &[],
    effect : None,
    surfaces : &[],
    annotations : &[],
  };

  let dynamic_cmd : CommandDefinition = ( &STATIC_CMD ).into();

  let schema = dynamic_cmd.output_schema();
  let Kind::List( item, None ) = &schema.kind else { panic!( "List's item kind must survive conversion, got {}", schema.kind ) };
  let Kind::Record( fields ) = item.as_ref() else { panic!( "the item must stay a record, got {item}" ) };
  assert_eq!( fields.len(), 2 );
  assert_eq!( fields[ 0 ].name, "display_path" );
  assert_eq!( fields[ 1 ].name, "conversations" );
}
