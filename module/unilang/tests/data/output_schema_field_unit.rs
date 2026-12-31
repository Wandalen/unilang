//!
//! # `OutputSchema` / `FieldDefinition` Unit Tests
//!
//! ## What This Tests
//!
//! Construction and builder-method behavior of `OutputSchema` and `FieldDefinition` in
//! isolation, and the YAML form of a schema: a record spelled out under `fields:` with
//! `Object` standing where it goes in `kind`, nested as deep as the data is.
//!
//! ## Why This Matters
//!
//! `OutputSchema` is a command's declared result shape and `FieldDefinition` is how a
//! `Kind::Record` names its fields. These tests pin the builder API (each `with_*` sets
//! exactly one thing) and the `fields:` form both ways: reading puts the record where the
//! `Object` stands, writing lifts it back out, so field descriptions survive a round trip.
//!
//! ## Failure Interpretation
//!
//! - A builder test fails: `src/data/output_schema.rs` or `FieldDefinition` in
//!   `src/data/kind.rs` changed its builder API.
//! - A `fields:` test fails: `Kind::with_record_fields` / `Kind::split_record_fields` in
//!   `src/data/kind.rs`, or the `DescribedOutput`/`DescribedField` serde forms, regressed.

use unilang::data::{ FieldDefinition, Kind, OutputSchema };

#[ test ]
fn new_schema_has_no_description_and_isnt_sensitive()
{
  let schema = OutputSchema::new( Kind::Integer );

  assert_eq!( schema.kind, Kind::Integer );
  assert_eq!( schema.description, "" );
  assert!( !schema.sensitive );
}

#[ test ]
fn with_description_sets_description_only()
{
  let schema = OutputSchema::new( Kind::String ).with_description( "the greeting text" );

  assert_eq!( schema.description, "the greeting text" );
  assert_eq!( schema.kind, Kind::String );
  assert!( !schema.sensitive );
}

#[ test ]
fn with_sensitive_sets_sensitive_only()
{
  let schema = OutputSchema::new( Kind::String ).with_sensitive( true );

  assert!( schema.sensitive );
  assert_eq!( schema.description, "" );
}

#[ test ]
fn a_record_kind_makes_a_record_shaped_schema()
{
  let schema = OutputSchema::new( Kind::Record( vec![ FieldDefinition::new( "count", Kind::Integer ) ] ) );

  let Kind::Record( fields ) = &schema.kind else { panic!( "expected a record, got {}", schema.kind ) };
  assert_eq!( fields.len(), 1 );
  assert_eq!( fields[ 0 ].name, "count" );
  assert_eq!( fields[ 0 ].kind, Kind::Integer );
}

#[ test ]
fn new_field_is_required_not_sensitive_with_no_description()
{
  let field = FieldDefinition::new( "id", Kind::String );

  assert_eq!( field.name, "id" );
  assert_eq!( field.kind, Kind::String );
  assert_eq!( field.description, "" );
  assert!( !field.optional );
  assert!( !field.sensitive );
}

#[ test ]
fn field_builders_each_set_one_thing()
{
  let field = FieldDefinition::new( "token", Kind::String )
    .with_description( "an access token" )
    .with_optional( true )
    .with_sensitive( true );

  assert_eq!( field.description, "an access token" );
  assert!( field.optional );
  assert!( field.sensitive );
}

#[ test ]
fn schema_and_field_derive_clone_eq_debug()
{
  let schema_a = OutputSchema::new( Kind::Boolean ).with_description( "ok flag" );
  let schema_b = schema_a.clone();

  assert_eq!( schema_a, schema_b );
  assert!( format!( "{schema_a:?}" ).contains( "OutputSchema" ) );
}

/// `kind: List(Object)` plus `fields:` reads as a list of records, and a field's own
/// `fields:` describes the record it holds — descriptions kept at every level.
#[ cfg( feature = "yaml_parser" ) ]
#[ test ]
fn fields_form_reads_nested_records_with_their_descriptions()
{
  let yaml = r#"
kind: List(Object)
description: One row per repository
fields:
  - name: name
    kind: String
    description: Repository name
  - name: owner
    kind: Nullable(Object)
    optional: true
    fields:
      - name: login
        kind: String
        description: Owner login
      - name: token
        kind: String
        sensitive: true
"#;
  let schema : OutputSchema = serde_yaml_ng::from_str( yaml ).unwrap();

  assert_eq!( schema.kind.to_string(), "List(Record(name:String,owner?:Nullable(Record(login:String,token:String))))" );
  let Kind::List( item, None ) = &schema.kind else { panic!( "expected a list, got {}", schema.kind ) };
  let Kind::Record( fields ) = item.as_ref() else { panic!( "expected record items, got {item}" ) };
  assert_eq!( fields[ 0 ].description, "Repository name" );
  let Kind::Nullable( owner ) = &fields[ 1 ].kind else { panic!( "expected a nullable owner" ) };
  let Kind::Record( owner_fields ) = owner.as_ref() else { panic!( "expected an owner record" ) };
  assert_eq!( owner_fields[ 0 ].description, "Owner login" );
  assert!( owner_fields[ 1 ].sensitive );
}

/// Writing lifts each level's one record back into `fields:`, so the YAML round-trips.
#[ cfg( feature = "yaml_parser" ) ]
#[ test ]
fn fields_form_round_trips_through_yaml()
{
  let schema = OutputSchema::new( Kind::List( Box::new( Kind::Record( vec![
    FieldDefinition::new( "id", Kind::Integer ).with_description( "Row id" ),
    FieldDefinition::new( "owner", Kind::Record( vec![
      FieldDefinition::new( "login", Kind::String ).with_description( "Owner login" ),
    ])).with_optional( true ),
  ])), None ) ).with_description( "Rows" );

  let yaml = serde_yaml_ng::to_string( &schema ).unwrap();
  assert!( yaml.contains( "kind: List(Object)" ), "the record is lifted into fields:\n{yaml}" );
  assert!( yaml.contains( "description: Owner login" ), "a nested field keeps its description:\n{yaml}" );
  let back : OutputSchema = serde_yaml_ng::from_str( &yaml ).unwrap();
  assert_eq!( back, schema );
}

/// `fields:` needs exactly one `Object` to stand for the record it describes.
#[ cfg( feature = "yaml_parser" ) ]
#[ test ]
fn fields_form_needs_exactly_one_object()
{
  let no_object = serde_yaml_ng::from_str::< OutputSchema >( "kind: String\nfields:\n  - name: a\n    kind: Integer\n" );
  let error = no_object.unwrap_err().to_string();
  assert!( error.contains( "has no Object to stand for it" ), "{error}" );

  let two_objects = serde_yaml_ng::from_str::< OutputSchema >( "kind: Map(String,Union(Object,Object))\nfields:\n  - name: a\n    kind: Integer\n" );
  let error = two_objects.unwrap_err().to_string();
  assert!( error.contains( "has 2 Objects" ), "{error}" );
}

/// A kind holding two records can't lift both into one `fields:`; it stays inline, which
/// keeps the shape — the round trip is exact except for the inline fields' descriptions.
#[ cfg( feature = "yaml_parser" ) ]
#[ test ]
fn two_records_at_one_level_stay_inline()
{
  let kind : Kind = "Union(Record(a:Integer),Record(b:String))".parse().unwrap();
  let schema = OutputSchema::new( kind.clone() );

  let yaml = serde_yaml_ng::to_string( &schema ).unwrap();
  assert!( !yaml.contains( "fields:" ), "{yaml}" );
  let back : OutputSchema = serde_yaml_ng::from_str( &yaml ).unwrap();
  assert_eq!( back.kind, kind );
}
