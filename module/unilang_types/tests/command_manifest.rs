//! `CommandManifest` and `ArgumentManifest`: the one reading of a manifest entry, which both
//! unilang's runtime loader and `unilang_build` go through.
//!
//! Required fields, defaults and name normalization are what the two paths used to disagree on
//! (BUG-122); the end-to-end check that both now give one verdict and one definition is
//! unilang's `tests/build/build_runtime_parity.rs`.
//!
//! ## If a test here fails
//!
//! - A default test: a default in `Entries::finish` (`src/command_manifest.rs`) or
//!   `ArgumentAttributes`/`ArgumentManifest`'s `#[ serde( default ) ]` changed — every manifest
//!   omitting that field now reads differently, at build time and at run time.
//! - A name test: the normalization in `Entries::finish` changed which full name an entry gets.
//! - A rejection test: a check stopped running, or its message lost the command's name.

use unilang_types::{ CommandManifest, CommandStatus, ValidationRule };

fn read( yaml : &str ) -> Result< CommandManifest, String >
{
  serde_yaml_ng::from_str::< Vec< CommandManifest > >( yaml ).map( | mut commands | commands.remove( 0 ) ).map_err( | error | error.to_string() )
}

/// Every field an entry may omit takes the default the runtime has always given it.
#[ test ]
fn omitted_fields_take_the_runtime_defaults()
{
  let command = read( "- { name: .greet, description: Greets, output_schema: { kind: String } }" ).expect( "a minimal entry reads" );
  assert_eq!( command.version, "1.0.0" );
  assert!( command.idempotent );
  assert_eq!( command.http_method_hint, "GET" );
  assert!( command.auto_help_enabled );
  assert!( command.show_version_in_help );
  assert!( !command.hidden_from_list );
  assert_eq!( command.priority, 0 );
  assert_eq!( command.hint, "" );
  assert_eq!( command.status, CommandStatus::Active );
  assert!( command.effect.is_none() );
  assert!( command.arguments.is_empty() && command.surfaces.is_empty() && command.annotations.is_empty() );
}

/// The compact form, the namespace-and-bare-name form and the namespace-and-name form name the
/// same command; an explicitly empty namespace keeps a compound name whole (BUG-103).
#[ test ]
fn name_forms_normalize_alike()
{
  for yaml in
  [
    "- { name: .session.list, description: d, output_schema: { kind: String } }",
    "- { name: list, namespace: .session, description: d, output_schema: { kind: String } }",
    "- { name: .list, namespace: .session, description: d, output_schema: { kind: String } }",
  ]
  {
    let command = read( yaml ).expect( "each form reads" );
    assert_eq!( ( command.namespace.as_str(), command.name.as_str(), command.full_name() ), ( ".session", ".list", ".session.list".to_string() ), "{yaml}" );
  }
  let whole = read( "- { name: .session.list, namespace: '', description: d, output_schema: { kind: String } }" ).expect( "reads" );
  assert_eq!( ( whole.namespace.as_str(), whole.name.as_str() ), ( "", ".session.list" ) );
}

/// Names and namespaces that can't form a dotted full name are rejected, naming the problem.
#[ test ]
fn invalid_names_are_rejected()
{
  let cases =
  [
    ( "- { name: greet, description: d, output_schema: { kind: String } }", "Invalid command name 'greet'" ),
    ( "- { name: '', namespace: .session, description: d, output_schema: { kind: String } }", "Command name cannot be empty" ),
    ( "- { name: status, namespace: session, description: d, output_schema: { kind: String } }", "Invalid namespace 'session'" ),
  ];
  for ( yaml, problem ) in cases
  {
    let error = read( yaml ).expect_err( "must not read" );
    assert!( error.contains( problem ), "{yaml}: expected {problem:?}, got: {error}" );
  }
}

/// An entry without an output schema, or with `null`, is rejected naming the command (FR-SCHEMA-1).
#[ test ]
fn missing_output_schema_names_the_command()
{
  for yaml in [ "- { name: .greet, description: d }", "- { name: .greet, description: d, output_schema: null }" ]
  {
    let error = read( yaml ).expect_err( "must not read" );
    assert!( error.contains( "command '.greet' has no output_schema" ), "{yaml}: {error}" );
  }
}

/// A field that fails to read names the command, when the entry has named it already.
#[ test ]
fn a_field_error_names_the_command()
{
  let error = read( "- { name: .greet, description: d, output_schema: { kind: Strng } }" ).expect_err( "must not read" );
  assert!( error.contains( "command '.greet'" ) && error.contains( "Unknown kind: Strng" ), "{error}" );
}

/// An unknown key is an error rather than ignored, so a misspelled field can't silently default.
#[ test ]
fn unknown_fields_are_rejected()
{
  let error = read( "- { name: .greet, description: d, output_schema: { kind: String }, idempotant: false }" ).expect_err( "must not read" );
  assert!( error.contains( "idempotant" ), "{error}" );
}

/// An argument's omitted fields, and each omitted attribute, take their defaults one by one.
#[ test ]
fn argument_entries_default_field_by_field()
{
  let command = read( "- { name: .greet, description: d, output_schema: { kind: String }, arguments: [ { name: who, kind: String, attributes: { optional: true } }, { name: whom, kind: String } ] }" )
    .expect( "partial arguments read" );
  let ( who, whom ) = ( &command.arguments[ 0 ], &command.arguments[ 1 ] );
  assert!( who.attributes.optional && !who.attributes.multiple && who.attributes.default.is_none() );
  assert_eq!( whom.attributes, Default::default() );
  assert!( whom.hint.is_empty() && whom.description.is_empty() && whom.validation_rules.is_empty() && whom.aliases.is_empty() && whom.tags.is_empty() );
}

/// Validation rules are text; the map form is rejected rather than read some other way.
#[ test ]
fn validation_rules_are_text()
{
  let command = read( "- { name: .age, description: d, output_schema: { kind: String }, arguments: [ { name: n, kind: Integer, validation_rules: [ 'min:0' ] } ] }" )
    .expect( "a text rule reads" );
  assert_eq!( command.arguments[ 0 ].validation_rules, vec![ "min:0".parse::< ValidationRule >().expect( "a rule" ) ] );
  assert!( read( "- { name: .age, description: d, output_schema: { kind: String }, arguments: [ { name: n, kind: Integer, validation_rules: [ { Min: 0 } ] } ] }" ).is_err() );
}

/// Unquoted scalars in text fields read as written, not as the number YAML would make them.
#[ test ]
fn scalars_read_as_written()
{
  let command = read( "- { name: .greet, description: d, version: 1.10, output_schema: { kind: String }, arguments: [ { name: n, kind: Float, attributes: { optional: true, default: 1.50 } } ] }" )
    .expect( "reads" );
  assert_eq!( command.version, "1.10" );
  assert_eq!( command.arguments[ 0 ].attributes.default.as_deref(), Some( "1.50" ) );
}

/// A JSON entry reads exactly as the same YAML entry does.
#[ test ]
fn json_reads_like_yaml()
{
  let yaml = read( "- { name: .greet, description: d, output_schema: { kind: String }, arguments: [ { name: who, kind: String } ] }" ).expect( "reads" );
  let json : Vec< CommandManifest > = serde_json::from_str( r#"[ { "name": ".greet", "description": "d", "output_schema": { "kind": "String" }, "arguments": [ { "name": "who", "kind": "String" } ] } ]"# )
    .expect( "reads" );
  assert_eq!( json[ 0 ], yaml );
}
