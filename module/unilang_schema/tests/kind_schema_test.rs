//! Tests for kind schemas: `kind_schema` and `kind_from_schema`.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Kind: each of the 19 variants, delimiters, and composites nesting them
//! - Record details: a field's description and sensitivity, at each position a record can sit
//! - JSON sample: one unilang converts to the kind, one it refuses
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect                   | Input                                        | Expected                                      |
//! |------|--------------------------|----------------------------------------------|-----------------------------------------------|
//! | K1.1 | every kind reads back    | all variants, delimiters, nested composites  | same kind; a valid draft 2020-12 schema       |
//! | K1.2 | record details survive   | described, sensitive fields at each position | same kind, though its text alone loses them   |
//! | K2.1 | schema agrees with unilang | accepted and refused JSON for each kind    | schema accepts exactly what `json_to_value` converts |
//! | K3.1 | foreign schemas refused  | no `x-unilang-kind`, text that isn't a kind  | `SchemaError` naming `x-unilang-kind`         |
//! | K3.2 | extensions stripped      | nested details, a field named like a keyword | no `x-unilang-*` keyword; same validation     |

#![ cfg( feature = "enabled" ) ]

use serde_json::{ json, Value };
use unilang::data::{ FieldDefinition, Kind };
use unilang::types::json_to_value;
use unilang_schema::{ kind_from_schema, kind_schema };

/// `kind_schema( kind )`, checked against the draft 2020-12 meta-schema.
fn valid_schema( kind : &Kind ) -> Value
{
  let schema = kind_schema( kind );
  assert!( jsonschema::draft202012::meta::is_valid( &schema ), "{kind}: not a valid draft 2020-12 schema: {schema}" );
  schema
}

fn kind( text : &str ) -> Kind
{
  text.parse().unwrap_or_else( | error | panic!( "'{text}' isn't a kind: {error}" ) )
}

/// A record whose fields carry what the kind text can't: a description and sensitivity.
fn described( label : &str ) -> Kind
{
  Kind::Record( vec!
  [
    FieldDefinition::new( "id", Kind::Integer ).with_description( format!( "{label} id" ) ),
    FieldDefinition::new( "token", Kind::String ).with_description( "Access token" ).with_sensitive( true ).with_optional( true ),
  ])
}

// K1.1
#[ test ]
fn every_kind_reads_back_unchanged()
{
  let mut kinds : Vec< Kind > =
  [
    "String", "Integer", "Float", "Boolean", "Path", "File", "Directory", "Enum(fit,fill)", "Url", "DateTime",
    "Pattern", "JsonString", "Object", "Bytes", "List(Integer)", "Map(String,Float)", "Nullable(Url)",
    "Union(Integer,Boolean,String)", "Record(name:String,count?:Integer)",
    "List(Record(tags:List(String),parent?:Nullable(Record(id:Integer))))", "Map(String,Union(Integer,List(Boolean)))",
  ].iter().map( | text | kind( text ) ).collect();
  kinds.push( Kind::Enum( vec![ "x,y".into(), "z(1)".into(), " padded ".into() ] ) );
  kinds.push( Kind::List( Box::new( Kind::String ), Some( ';' ) ) );
  kinds.push( Kind::Map( Box::new( Kind::String ), Box::new( Kind::Integer ), Some( ';' ), Some( ':' ) ) );

  for original in kinds
  {
    let schema = valid_schema( &original );
    assert_eq!( schema[ "x-unilang-kind" ], json!( original.to_string() ) );
    assert_eq!( kind_from_schema( &schema ).unwrap(), original, "schema: {schema}" );
  }
}

// K1.2
#[ test ]
fn record_details_survive_at_every_position()
{
  let positions = vec!
  [
    described( "top" ),
    Kind::List( Box::new( described( "item" ) ), None ),
    Kind::Map( Box::new( Kind::String ), Box::new( described( "value" ) ), None, None ),
    Kind::Map( Box::new( described( "key" ) ), Box::new( Kind::Integer ), None, None ),
    Kind::Nullable( Box::new( described( "inner" ) ) ),
    Kind::Union( vec![ Kind::Integer, described( "member" ) ] ),
    Kind::Record( vec![ FieldDefinition::new( "nested", described( "nested" ) ).with_description( "Outer field" ) ] ),
  ];

  for original in positions
  {
    let from_text : Kind = original.to_string().parse().unwrap();
    assert_ne!( from_text, original, "the text form alone loses field details, so this case tests the overlay" );

    let schema = valid_schema( &original );
    assert_eq!( kind_from_schema( &schema ).unwrap(), original, "schema: {schema}" );
  }
  let schema = valid_schema( &described( "top" ) );
  assert_eq!( schema[ "properties" ][ "token" ][ "x-unilang-sensitive" ], true );
  assert_eq!( schema[ "properties" ][ "id" ][ "description" ], "top id" );
  assert_eq!( schema[ "required" ], json!( [ "id" ] ) );
}

// K2.1
#[ test ]
fn schema_accepts_exactly_what_unilang_converts()
{
  let manifest = concat!( env!( "CARGO_MANIFEST_DIR" ), "/Cargo.toml" );
  let directory = env!( "CARGO_MANIFEST_DIR" );
  // ( kind, JSON unilang converts, JSON it refuses ). Text unilang refuses after parsing it
  // (a malformed URL, a missing file) stays out: JSON Schema's `format` doesn't assert.
  let samples : Vec< ( &str, Vec< Value >, Vec< Value > ) > = vec!
  [
    ( "Integer", vec![ json!( 5 ), json!( -3 ), json!( 5.0 ) ], vec![ json!( "5" ), json!( 5.5 ), json!( true ), json!( null ) ] ),
    ( "Float", vec![ json!( 2.5 ), json!( 3 ) ], vec![ json!( "2.5" ), json!( true ) ] ),
    ( "Boolean", vec![ json!( true ) ], vec![ json!( "true" ), json!( 1 ) ] ),
    ( "String", vec![ json!( "x" ), json!( "" ) ], vec![ json!( 1 ), json!( null ), json!( [ "x" ] ) ] ),
    ( "Path", vec![ json!( "a/b.txt" ) ], vec![ json!( 1 ) ] ),
    ( "File", vec![ json!( manifest ) ], vec![ json!( false ) ] ),
    ( "Directory", vec![ json!( directory ) ], vec![ json!( {} ) ] ),
    ( "Enum(fit,fill)", vec![ json!( "fit" ) ], vec![ json!( "zoom" ), json!( 1 ) ] ),
    ( "Url", vec![ json!( "https://example.com/a" ) ], vec![ json!( 1 ) ] ),
    ( "DateTime", vec![ json!( "2026-12-31T10:00:00Z" ) ], vec![ json!( 1 ) ] ),
    ( "Pattern", vec![ json!( "^a+$" ) ], vec![ json!( true ) ] ),
    ( "Bytes", vec![ json!( "aGk=" ) ], vec![ json!( [ 104, 105 ] ) ] ),
    ( "JsonString", vec![ json!( { "a" : 1 } ), json!( [ 1 ] ), json!( "x" ), json!( null ), json!( 1 ) ], vec![] ),
    ( "Object", vec![ json!( { "a" : 1 } ), json!( {} ) ], vec![ json!( [ 1 ] ), json!( "x" ) ] ),
    ( "List(Integer)", vec![ json!( [ 1, 2 ] ), json!( [] ) ], vec![ json!( [ "a" ] ), json!( 1 ), json!( { "0" : 1 } ) ] ),
    ( "Map(String,Integer)", vec![ json!( { "a" : 1 } ), json!( {} ) ], vec![ json!( { "a" : "x" } ), json!( [ 1 ] ) ] ),
    ( "Nullable(Integer)", vec![ json!( null ), json!( 1 ) ], vec![ json!( "x" ) ] ),
    ( "Union(Integer,Boolean)", vec![ json!( 1 ), json!( true ) ], vec![ json!( "x" ), json!( null ) ] ),
    (
      "Record(name:String,count?:Integer)",
      vec![ json!( { "name" : "x" } ), json!( { "name" : "x", "count" : 2 } ) ],
      vec![ json!( { "count" : 2 } ), json!( { "name" : "x", "extra" : 1 } ), json!( { "name" : 1 } ), json!( [ "x" ] ) ],
    ),
  ];

  for ( text, accepted, refused ) in samples
  {
    let kind = kind( text );
    let validator = jsonschema::draft202012::new( &valid_schema( &kind ) ).unwrap();
    for json in accepted
    {
      assert!( json_to_value( &json, &kind ).is_ok(), "{text}: unilang should convert {json}" );
      assert!( validator.is_valid( &json ), "{text}: the schema should accept {json}" );
    }
    for json in refused
    {
      assert!( json_to_value( &json, &kind ).is_err(), "{text}: unilang should refuse {json}" );
      assert!( !validator.is_valid( &json ), "{text}: the schema should refuse {json}" );
    }
  }
}

// K3.1
#[ test ]
fn foreign_schemas_are_refused()
{
  let error = kind_from_schema( &json!( { "type" : "string" } ) ).unwrap_err();
  assert!( error.message().contains( "x-unilang-kind" ), "got: {error}" );

  let error = kind_from_schema( &json!( { "x-unilang-kind" : "Lisst(Integer)" } ) ).unwrap_err();
  assert!( error.to_string().contains( "x-unilang-kind" ), "got: {error}" );
}

// K3.2
#[ test ]
fn stripping_extensions_keeps_validation_and_property_names()
{
  let kind = Kind::Record( vec!
  [
    FieldDefinition::new( "x-unilang-kind", Kind::List( Box::new( described( "item" ) ), None ) ).with_description( "A field named like a keyword" ),
    FieldDefinition::new( "plain", Kind::Map( Box::new( described( "key" ) ), Box::new( Kind::Nullable( Box::new( Kind::Integer ) ) ), None, None ) ),
  ]);
  let schema = valid_schema( &kind );

  let stripped = unilang_schema::strip_extensions( &schema );

  assert!( !stripped.to_string().contains( "\"x-unilang-sensitive\"" ) && !stripped.to_string().contains( "x-unilang-key" ), "{stripped}" );
  assert!( stripped.get( "x-unilang-kind" ).is_none() );
  assert!( stripped[ "properties" ].get( "x-unilang-kind" ).is_some(), "a property name isn't a keyword" );
  assert_eq!( stripped[ "properties" ][ "x-unilang-kind" ][ "items" ][ "properties" ][ "id" ][ "description" ], "item id" );
  let ( full, standard ) = ( jsonschema::draft202012::new( &schema ).unwrap(), jsonschema::draft202012::new( &stripped ).unwrap() );
  for json in [ json!( { "x-unilang-kind" : [ { "id" : 1 } ], "plain" : { "a" : null } } ), json!( { "x-unilang-kind" : [ { "id" : "1" } ], "plain" : {} } ), json!( { "plain" : {} } ) ]
  {
    assert_eq!( standard.is_valid( &json ), full.is_valid( &json ), "{json}" );
  }
}
