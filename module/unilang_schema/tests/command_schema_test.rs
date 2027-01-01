//! Tests for command schemas: input, output and errors, the contract bundling them, and their
//! readers.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Argument: required, optional with a default, multiple, sensitive, interactive, record-typed
//! - Rule: `min`, `max`, `minlength`, `maxlength`, `pattern`, `minitems`, repeated
//! - Error declaration: custom or built-in code; details none, required, `Nullable`
//! - Serialized form: JSON, YAML
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect                       | Input                                     | Expected                                        |
//! |------|------------------------------|-------------------------------------------|-------------------------------------------------|
//! | C1.1 | arguments read back          | every attribute, rule, alias, tag         | same arguments in declaration order             |
//! | C1.2 | rules become keywords        | rules on numbers, text, lists, repeated   | standard keywords, the strictest bound kept     |
//! | C1.3 | input agrees with JSON calls | call samples through `verify_json_call`   | schema accepts what verifies; `null` for absent is the one stricter case |
//! | C2.1 | output reads back            | described, sensitive record output        | same `OutputSchema`                             |
//! | C3.1 | errors read back             | every declaration shape                   | same `ErrorSchema`, same order                  |
//! | C3.2 | errors agree with checks     | envelopes from `ErrorData::to_json`       | schema accepts what `check_error` passes        |
//! | C4.1 | contract round-trips         | full definition through JSON and YAML     | same contract; same parts as the definition     |
//! | C5.1 | damaged schemas refused      | missing order, property, bad rule, code   | `SchemaError` naming the problem                |

#![ cfg( feature = "enabled" ) ]

use serde_json::{ json, Value };
use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Effect, ErrorCode, ErrorConformance, ErrorData, ErrorDefinition, ErrorSchema, FieldDefinition, Kind, OutputSchema, ValidationRule };
use unilang::registry::CommandRegistry;
use unilang::semantic::SemanticAnalyzer;
use unilang::types::Value as UnilangValue;
use unilang_schema::{ error_from_schema, error_schema, input_from_schema, input_schema, output_from_schema, output_schema, CommandContract };

fn validator( schema : &Value ) -> jsonschema::Validator
{
  assert!( jsonschema::draft202012::meta::is_valid( schema ), "not a valid draft 2020-12 schema: {schema}" );
  jsonschema::draft202012::new( schema ).unwrap()
}

fn kind( text : &str ) -> Kind
{
  text.parse().unwrap_or_else( | error | panic!( "'{text}' isn't a kind: {error}" ) )
}

fn optional( default : Option< &str > ) -> ArgumentAttributes
{
  ArgumentAttributes { optional : true, default : default.map( str::to_string ), ..Default::default() }
}

/// Arguments using every attribute, rule, alias and tag.
fn every_argument() -> Vec< ArgumentDefinition >
{
  vec!
  [
    ArgumentDefinition::former()
      .name( "width" ).kind( Kind::Integer ).hint( "Pixels" ).description( "Target width" )
      .validation_rules( vec![ ValidationRule::Min( 1.0 ), ValidationRule::Max( 10000.0 ), ValidationRule::Min( 2.0 ) ] )
      .aliases( vec![ "w".into(), "wd".into() ] ).tags( vec![ "size".into() ] )
      .end(),
    ArgumentDefinition::former()
      .name( "password" ).kind( Kind::String )
      .attributes( ArgumentAttributes { interactive : true, sensitive : true, ..Default::default() } )
      .end(),
    ArgumentDefinition::former()
      .name( "files" ).kind( kind( "List(Path)" ) )
      .attributes( ArgumentAttributes { multiple : true, ..optional( Some( "a.txt" ) ) } )
      .validation_rules( vec![ ValidationRule::MinItems( 1 ), ValidationRule::MaxLength( 5 ) ] )
      .end(),
    ArgumentDefinition::former()
      .name( "name" ).kind( Kind::String ).attributes( optional( Some( "anon" ) ) )
      .validation_rules( vec!
      [
        ValidationRule::MinLength( 2 ), ValidationRule::MaxLength( 8 ),
        ValidationRule::Pattern( "^[a-z]+$".into() ), ValidationRule::Pattern( "o".into() ),
      ])
      .end(),
    ArgumentDefinition::former()
      .name( "ratio" ).kind( Kind::Float ).attributes( optional( Some( "1.5" ) ) )
      .validation_rules( vec![ ValidationRule::Min( 0.5 ) ] )
      .end(),
    ArgumentDefinition::former()
      .name( "owner" )
      .kind( Kind::Record( vec!
      [
        FieldDefinition::new( "login", Kind::String ).with_description( "Account" ),
        FieldDefinition::new( "key", Kind::String ).with_sensitive( true ).with_optional( true ),
      ]))
      .attributes( optional( None ) )
      .end(),
  ]
}

fn declared_errors() -> ErrorSchema
{
  ErrorSchema::new( vec!
  [
    ErrorDefinition::new( ErrorCode::custom( "queue.BUSY" ).unwrap(), "The queue is full" ).with_details( Kind::Integer ),
    ErrorDefinition::new( ErrorCode::custom( "queue.GONE" ).unwrap(), "" ),
    ErrorDefinition::new( ErrorCode::InternalError, "A fault on our side" ).with_details( kind( "Nullable(String)" ) ),
    ErrorDefinition::new( ErrorCode::custom( "auth.DENIED" ).unwrap(), "Not allowed" )
      .with_details( Kind::Record( vec![ FieldDefinition::new( "needed", Kind::String ).with_description( "The missing permission" ) ] ) ),
  ]).unwrap()
}

// C1.1
#[ test ]
fn arguments_read_back_unchanged_and_in_order()
{
  let arguments = every_argument();
  let schema = input_schema( &arguments );
  validator( &schema );

  let read = input_from_schema( &schema ).unwrap();

  assert_eq!( format!( "{read:#?}" ), format!( "{arguments:#?}" ) );
}

// C1.2
#[ test ]
fn rules_and_attributes_become_standard_keywords()
{
  let schema = input_schema( &every_argument() );
  let property = | name : &str | schema[ "properties" ][ name ].clone();

  assert_eq!( schema[ "required" ], json!( [ "width", "password" ] ) );
  assert_eq!( schema[ "additionalProperties" ], false );
  assert_eq!( schema[ "x-unilang-order" ], json!( [ "width", "password", "files", "name", "ratio", "owner" ] ) );

  let width = property( "width" );
  assert_eq!( ( &width[ "type" ], &width[ "minimum" ], &width[ "maximum" ] ), ( &json!( "integer" ), &json!( 2 ), &json!( 10000 ) ), "the stricter minimum wins" );
  assert_eq!( ( &width[ "title" ], &width[ "description" ] ), ( &json!( "Pixels" ), &json!( "Target width" ) ) );
  assert_eq!( width[ "x-unilang-validation" ], json!( [ "min:1", "max:10000", "min:2" ] ) );
  assert_eq!( width[ "x-unilang-aliases" ], json!( [ "w", "wd" ] ) );

  let password = property( "password" );
  assert_eq!( ( &password[ "writeOnly" ], &password[ "x-unilang-sensitive" ], &password[ "x-unilang-interactive" ] ), ( &json!( true ), &json!( true ), &json!( true ) ) );

  let files = property( "files" );
  assert_eq!( ( &files[ "type" ], &files[ "items" ][ "x-unilang-kind" ], &files[ "minItems" ], &files[ "maxItems" ] ), ( &json!( "array" ), &json!( "List(Path)" ), &json!( 1 ), &json!( 5 ) ) );
  assert_eq!( files[ "x-unilang-multiple" ], true );
  assert_eq!( ( &files[ "x-unilang-default" ], files.get( "default" ) ), ( &json!( "a.txt" ), None ), "a multiple argument's default has no JSON form" );

  let name = property( "name" );
  assert_eq!( ( &name[ "minLength" ], &name[ "maxLength" ], &name[ "pattern" ] ), ( &json!( 2 ), &json!( 8 ), &json!( "^[a-z]+$" ) ) );
  assert_eq!( name[ "allOf" ], json!( [ { "pattern" : "o" } ] ) );
  assert_eq!( name[ "default" ], "anon" );

  let ratio = property( "ratio" );
  assert_eq!( ( &ratio[ "minimum" ], &ratio[ "default" ] ), ( &json!( 0.5 ), &json!( 1.5 ) ) );

  let owner = property( "owner" );
  assert_eq!( owner[ "properties" ][ "login" ][ "description" ], "Account" );
  assert_eq!( owner[ "properties" ][ "key" ][ "x-unilang-sensitive" ], true );
}

// C1.3
#[ test ]
fn input_schema_accepts_what_json_calls_verify()
{
  let resize = CommandDefinition::former()
    .name( ".resize" )
    .description( "Resizes" )
    .arguments( vec!
    [
      ArgumentDefinition::former().name( "width" ).kind( Kind::Integer ).aliases( vec![ "w".into() ] )
        .validation_rules( vec![ ValidationRule::Min( 1.0 ), ValidationRule::Max( 10000.0 ) ] ).end(),
      ArgumentDefinition::former().name( "ratio" ).kind( Kind::Float ).attributes( optional( None ) ).end(),
      ArgumentDefinition::former().name( "tags" ).kind( kind( "List(String)" ) ).attributes( optional( None ) )
        .validation_rules( vec![ ValidationRule::MinItems( 1 ), ValidationRule::MaxLength( 3 ) ] ).end(),
      ArgumentDefinition::former().name( "name" ).kind( Kind::String ).attributes( optional( None ) )
        .validation_rules( vec![ ValidationRule::MinLength( 2 ), ValidationRule::MaxLength( 8 ), ValidationRule::Pattern( "^[a-z]+$".into() ) ] ).end(),
      ArgumentDefinition::former().name( "mode" ).kind( kind( "Enum(fit,fill)" ) ).attributes( optional( Some( "fit" ) ) ).end(),
      ArgumentDefinition::former().name( "files" ).kind( kind( "List(Path)" ) ).attributes( ArgumentAttributes { multiple : true, ..optional( None ) } ).end(),
      ArgumentDefinition::former().name( "note" ).kind( kind( "Nullable(String)" ) ).attributes( optional( None ) ).end(),
      ArgumentDefinition::former().name( "token" ).kind( Kind::String ).attributes( ArgumentAttributes { sensitive : true, ..optional( None ) } ).end(),
    ])
    .output_schema( Kind::String )
    .end();
  let schema = validator( &input_schema( resize.arguments() ) );
  let mut registry = CommandRegistry::new();
  registry.register( resize ).unwrap();
  let analyzer = SemanticAnalyzer::new( &[], &registry );

  let agreeing =
  [
    json!( { "width" : 640 } ), json!( { "width" : 640.0 } ), json!( {} ), json!( { "width" : 0 } ), json!( { "width" : 20000 } ),
    json!( { "w" : 640 } ), json!( { "width" : "640" } ), json!( { "width" : 1, "extra" : 1 } ),
    json!( { "width" : 1, "tags" : [] } ), json!( { "width" : 1, "tags" : [ "a", "b", "c", "d" ] } ), json!( { "width" : 1, "tags" : [ "a" ] } ),
    json!( { "width" : 1, "name" : "ab" } ), json!( { "width" : 1, "name" : "a" } ), json!( { "width" : 1, "name" : "abcdefghi" } ),
    json!( { "width" : 1, "name" : "AB" } ), json!( { "width" : 1, "mode" : "fill" } ), json!( { "width" : 1, "mode" : "zoom" } ),
    json!( { "width" : 1, "files" : [ [ "a", "b" ], [ "c" ] ] } ), json!( { "width" : 1, "files" : [ "a" ] } ), json!( { "width" : 1, "files" : "a" } ),
    json!( { "width" : 1, "note" : null } ),
    json!( { "width" : 1, "token" : "s3cret" } ), json!( { "width" : 1, "ratio" : 0.25 } ),
  ];
  for call in agreeing
  {
    let verified = analyzer.verify_json_call( ".resize", call.as_object().unwrap() );
    assert_eq!( schema.is_valid( &call ), verified.is_ok(), "{call}: schema and unilang disagree ({verified:?})" );
  }

  // unilang reads `null` for an optional argument as "not given"; the schema doesn't offer it.
  let null_ratio = json!( { "width" : 1, "ratio" : null } );
  assert!( analyzer.verify_json_call( ".resize", null_ratio.as_object().unwrap() ).is_ok() );
  assert!( !schema.is_valid( &null_ratio ) );
}

// C2.1
#[ test ]
fn output_reads_back_unchanged()
{
  let outputs =
  [
    OutputSchema::new( Kind::Record( vec!
    [
      FieldDefinition::new( "total", Kind::Integer ).with_description( "How many" ),
      FieldDefinition::new( "cursor", Kind::String ).with_sensitive( true ).with_optional( true ),
    ]))
      .with_description( "Totals" )
      .with_sensitive( true ),
    OutputSchema::new( Kind::String ),
  ];

  for output in outputs
  {
    let schema = output_schema( &output );
    validator( &schema );
    assert_eq!( output_from_schema( &schema ).unwrap(), output );
  }
}

// C3.1
#[ test ]
fn errors_read_back_unchanged_and_in_order()
{
  let errors = declared_errors();
  let schema = error_schema( &errors );
  validator( &schema );

  assert_eq!( error_from_schema( &schema ).unwrap(), errors );
  assert_eq!( error_from_schema( &error_schema( &ErrorSchema::default() ) ).unwrap(), ErrorSchema::default() );
}

// C3.2
#[ test ]
fn error_schema_accepts_what_check_error_passes()
{
  let errors = declared_errors();
  let schema = validator( &error_schema( &errors ) );
  let error = | code : &str, details : Option< UnilangValue > |
  {
    let error = ErrorData::new( code.parse().unwrap(), "message".to_string() );
    match details
    {
      Some( details ) => error.with_details( details ),
      None => error,
    }
  };

  let samples =
  [
    error( "queue.BUSY", Some( UnilangValue::Integer( 3 ) ) ),
    error( "queue.BUSY", None ),
    error( "queue.BUSY", Some( UnilangValue::String( "three".into() ) ) ),
    error( "queue.GONE", None ),
    error( "queue.GONE", Some( UnilangValue::Integer( 1 ) ) ),
    error( "UNILANG_INTERNAL_ERROR", None ),
    error( "UNILANG_INTERNAL_ERROR", Some( UnilangValue::Null ) ),
    error( "UNILANG_INTERNAL_ERROR", Some( UnilangValue::Integer( 1 ) ) ),
    error( "UNILANG_COMMAND_NOT_FOUND", Some( UnilangValue::Boolean( true ) ) ),
    error( "queue.OTHER", None ),
  ];
  for sample in samples
  {
    let envelope = sample.to_json();
    assert_eq!( schema.is_valid( &envelope ), errors.check_error( &sample ).is_ok(), "{envelope}: schema and check_error disagree" );
  }
}

// C4.1
#[ test ]
fn contract_round_trips_through_json_and_yaml()
{
  let definition = CommandDefinition::former()
    .name( ".video.cut" )
    .description( "Cuts a clip" )
    .version( "2.1.0" )
    .arguments( every_argument() )
    .output_schema( OutputSchema::new( kind( "List(String)" ) ).with_description( "Written files" ) )
    .error_schema( declared_errors() )
    .effect( Effect::Destructive )
    .idempotent( true )
    .surfaces( vec![ "cli".into(), "mcp".into() ] )
    .annotation( "owner", "media" )
    .end();
  let contract = CommandContract::of( &definition );
  assert_eq!( ( contract.name.as_str(), contract.version.as_str(), contract.effect ), ( ".video.cut", "2.1.0", Some( Effect::Destructive ) ) );

  let from_json : CommandContract = serde_json::from_value( serde_json::to_value( &contract ).unwrap() ).unwrap();
  let yaml = serde_yaml_ng::to_string( &contract ).unwrap();
  let from_yaml : CommandContract = serde_yaml_ng::from_str( &yaml ).unwrap();

  for read in [ from_json, from_yaml ]
  {
    assert_eq!( read, contract );
    assert_eq!( format!( "{:?}", read.arguments().unwrap() ), format!( "{:?}", definition.arguments() ) );
    assert_eq!( read.output_schema().unwrap(), *definition.output_schema() );
    assert_eq!( read.error_schema().unwrap(), *definition.error_schema() );
  }
  assert!( yaml.contains( "effect: destructive" ) && yaml.contains( "owner: media" ), "{yaml}" );
}

// C5.1
#[ test ]
fn damaged_schemas_are_refused_with_the_reason()
{
  let message = | result : Result< Vec< ArgumentDefinition >, unilang_schema::SchemaError > | result.unwrap_err().to_string();

  assert!( message( input_from_schema( &json!( { "type" : "object" } ) ) ).contains( "x-unilang-order" ) );

  let mut schema = input_schema( &every_argument() );
  schema[ "x-unilang-order" ] = json!( [ "width", "ghost" ] );
  assert!( message( input_from_schema( &schema ) ).contains( "'ghost'" ) );

  let mut schema = input_schema( &every_argument() );
  schema[ "properties" ][ "width" ][ "x-unilang-validation" ] = json!( [ "min:lots" ] );
  let error = message( input_from_schema( &schema ) );
  assert!( error.contains( "width" ) && error.contains( "min:lots" ), "got: {error}" );

  let mut schema = error_schema( &declared_errors() );
  schema[ "anyOf" ][ 0 ][ "properties" ][ "code" ][ "const" ] = json!( "not a code" );
  assert!( error_from_schema( &schema ).unwrap_err().to_string().contains( "not a code" ) );

  let mut schema = error_schema( &declared_errors() );
  schema[ "anyOf" ][ 1 ][ "properties" ][ "code" ][ "const" ] = json!( "queue.BUSY" );
  assert!( error_from_schema( &schema ).unwrap_err().to_string().contains( "more than once" ) );
}
