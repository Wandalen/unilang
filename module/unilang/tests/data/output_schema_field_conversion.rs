//!
//! # `output_schema` Field Static -> Dynamic Conversion Tests
//!
//! ## What This Tests
//!
//! That `output_schema` survives the `From<&'static StaticCommandDefinition> for CommandDefinition`
//! conversion, for the bare-scalar, single-record, and list-of-records cases, and for a
//! definition built with the `StaticCommandDefinition::new()` constructor.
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

use unilang::static_data::{ StaticCommandDefinition, StaticOutputSchema, StaticOutputFieldDefinition, StaticKind };
use unilang::data::{ CommandDefinition, Kind, OutputFieldDefinition, OutputSchema };

/// IN-2: a schema passed to `StaticCommandDefinition::new()` converts to exactly its dynamic
/// equivalent — kind, field order, optionality, and descriptions.
// test_kind: in_spec(IN-2)  [invariant/08_mandatory_output_schema]
#[ test ]
fn constructor_schema_converts_to_its_dynamic_equivalent()
{
  static FIELDS : &[ StaticOutputFieldDefinition ] = &[
    StaticOutputFieldDefinition::new( "path", StaticKind::Path ).with_description( "where it lives" ),
    StaticOutputFieldDefinition::new( "size", StaticKind::Integer ).with_optional( true ),
  ];
  static STATIC_CMD : StaticCommandDefinition = StaticCommandDefinition::new
  (
    ".s",
    "",
    "d",
    StaticOutputSchema::new( StaticKind::List( &StaticKind::Object, None ) )
      .with_description( "one row per file" )
      .with_fields( FIELDS ),
  );

  let dynamic_cmd = CommandDefinition::from( &STATIC_CMD );

  let expected = OutputSchema::new( Kind::List( Box::new( Kind::Object ), None ) )
    .with_description( "one row per file" )
    .with_fields( vec!
    [
      OutputFieldDefinition::new( "path", Kind::Path ).with_description( "where it lives" ),
      OutputFieldDefinition::new( "size", Kind::Integer ).with_optional( true ),
    ]);
  assert_eq!( dynamic_cmd.output_schema(), &expected );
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
    output_schema : SCHEMA,
  };

  let dynamic_cmd : CommandDefinition = ( &STATIC_CMD ).into();

  let schema = dynamic_cmd.output_schema();
  assert!( matches!( schema.kind, Kind::Integer ) );
  assert_eq!( schema.description, "the computed total" );
  assert!( schema.fields.is_empty() );
}

#[ test ]
fn record_output_schema_with_fields_is_preserved()
{
  static OUTPUT_FIELDS : &[ StaticOutputFieldDefinition ] = &[
    StaticOutputFieldDefinition::new( "id", StaticKind::String ).with_description( "the record id" ),
    StaticOutputFieldDefinition::new( "nickname", StaticKind::String ).with_optional( true ),
  ];
  static SCHEMA : StaticOutputSchema = StaticOutputSchema::new( StaticKind::Object )
    .with_description( "a user record" )
    .with_fields( OUTPUT_FIELDS );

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
    output_schema : SCHEMA,
  };

  let dynamic_cmd : CommandDefinition = ( &STATIC_CMD ).into();

  let schema = dynamic_cmd.output_schema();
  assert!( matches!( schema.kind, Kind::Object ) );
  assert_eq!( schema.description, "a user record" );
  assert_eq!( schema.fields.len(), 2 );

  assert_eq!( schema.fields[ 0 ].name, "id" );
  assert!( matches!( schema.fields[ 0 ].kind, Kind::String ) );
  assert_eq!( schema.fields[ 0 ].description, "the record id" );
  assert!( !schema.fields[ 0 ].optional );

  assert_eq!( schema.fields[ 1 ].name, "nickname" );
  assert!( schema.fields[ 1 ].optional );
}

#[ test ]
fn list_of_object_output_schema_with_fields_is_preserved()
{
  static OUTPUT_FIELDS : &[ StaticOutputFieldDefinition ] = &[
    StaticOutputFieldDefinition::new( "display_path", StaticKind::String ),
    StaticOutputFieldDefinition::new( "conversations", StaticKind::Integer ),
  ];
  static SCHEMA : StaticOutputSchema = StaticOutputSchema::new( StaticKind::List( &StaticKind::Object, None ) )
    .with_description( "one row per project" )
    .with_fields( OUTPUT_FIELDS );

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
    output_schema : SCHEMA,
  };

  let dynamic_cmd : CommandDefinition = ( &STATIC_CMD ).into();

  let schema = dynamic_cmd.output_schema();
  assert!( matches!( schema.kind, Kind::List( ref item, None ) if **item == Kind::Object ), "List's item Kind must survive conversion as Object, not be lost or substituted" );
  assert_eq!( schema.fields.len(), 2 );
  assert_eq!( schema.fields[ 0 ].name, "display_path" );
  assert_eq!( schema.fields[ 1 ].name, "conversations" );
}
