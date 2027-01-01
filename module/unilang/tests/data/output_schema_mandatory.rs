//!
//! # Mandatory `output_schema` Tests
//!
//! ## What This Tests
//!
//! That a command without an output schema can't reach a registry through any runtime
//! path, and that the schemas which do get through are well-formed: runtime YAML/JSON
//! loading rejects a missing or `null` schema, the smallest YAML declaration is a bare
//! kind, registration rejects malformed schemas, and framework-made commands declare one.
//!
//! ## Why This Matters
//!
//! `output_schema` is the one piece of a definition a machine consumer (web API, MCP,
//! another program) can't guess. It used to be `Option`, so most commands silently had
//! none. It is now mandatory on every authoring path; compile-time paths are covered by
//! `tests/compile_fail/t60_*`/`t61_*` and the build-time generator, `unilang_build`, by
//! `tests/build/output_schema_build_time.rs`. This file covers the paths only checkable
//! at runtime.
//!
//! ## Failure Interpretation
//!
//! - `missing_or_null_schema_*` fails: `CommandManifest`'s `output_schema` rejection
//!   (`unilang_types`, `src/command_manifest.rs`) regressed (an absent key defaulting
//!   again), or its message stopped naming the command.
//! - `bare_kind_*` fails: a `#[ serde( default ) ]` on the `DescribedOutput`/`DescribedField`
//!   YAML forms (`unilang_types`, `src/output_schema.rs` and `src/kind.rs`) was removed,
//!   making optional YAML keys required, or `fields:` stopped becoming the `Record` its
//!   `Object` stands for.
//! - `malformed_schema_*` fails: `validate_output_schema()` isn't called on that registration
//!   path, or `Kind::output_kind_error()` / `Kind::structure_error()` changed its rule.
//! - `framework_made_commands_*` fails: `.help` or a generated `.x.help` lost its schema.

use unilang::data::{ CommandDefinition, FieldDefinition, Kind, OutputData, OutputSchema };
use unilang::registry::{ CommandRegistry, CommandRoutine };
use unilang::error::Error;
use unilang::loader::load_command_definitions_from_yaml_str;
#[ cfg( feature = "json_parser" ) ]
use unilang::loader::load_command_definitions_from_json_str;

/// A command list where `.ok` declares a schema and `.missing` carries `missing_schema_line`
/// in place of one (empty for an absent key).
fn yaml_with_missing( missing_schema_line : &str ) -> String
{
  format!( r#"
- name: ".ok"
  description: "Declares its output"
  output_schema:
    kind: String
- name: ".missing"
  description: "Forgot its output"
{missing_schema_line}
"# )
}

/// FT-1: runtime YAML without an output schema, or with `null`, fails to load and names
/// the command; a list where every command declares one loads with the declared kind.
// test_kind: ft_spec(FT-1)  [feature/06_web_api_modality]
#[ test ]
fn missing_or_null_schema_in_yaml_fails_to_load()
{
  for missing_schema_line in [ "", "  output_schema: null" ]
  {
    let yaml = yaml_with_missing( missing_schema_line );
    let error = load_command_definitions_from_yaml_str( &yaml )
      .expect_err( "a command with no output_schema must not load" )
      .to_string();
    assert!( error.contains( ".missing" ), "error must name the offending command, got: {error}" );
    assert!( error.contains( "output_schema" ), "error must name the missing field, got: {error}" );
  }

  let complete = r#"
- name: ".ok"
  description: "Declares its output"
  output_schema:
    kind: String
- name: ".count"
  namespace: ".stats"
  description: "Counts things"
  output_schema:
    kind: Integer
"#;
  let commands = load_command_definitions_from_yaml_str( complete ).expect( "every command declares a schema" );
  assert_eq!( commands.len(), 2 );
  assert_eq!( commands[ 0 ].output_schema().kind, Kind::String );
  assert_eq!( commands[ 1 ].output_schema().kind, Kind::Integer );
}

/// FT-1: the JSON loader rejects a missing or `null` output schema the same way, naming the
/// namespaced command.
// test_kind: ft_spec(FT-1)  [feature/06_web_api_modality]
#[ cfg( feature = "json_parser" ) ]
#[ test ]
fn missing_or_null_schema_in_json_fails_to_load()
{
  let absent = r#"[
    { "name": ".ok", "description": "Declares its output", "output_schema": { "kind": "String" } },
    { "name": ".missing", "namespace": ".tools", "description": "Forgot its output" }
  ]"#;
  let null = r#"[
    { "name": ".missing", "namespace": ".tools", "description": "Forgot its output", "output_schema": null }
  ]"#;

  for json in [ absent, null ]
  {
    let error = load_command_definitions_from_json_str( json )
      .expect_err( "a command with no output_schema must not load" )
      .to_string();
    assert!( error.contains( ".tools.missing" ), "error must name the full command name, got: {error}" );
    assert!( error.contains( "output_schema" ), "error must name the missing field, got: {error}" );
  }

  let complete = r#"[
    { "name": ".ok", "description": "Declares its output", "output_schema": { "kind": "Boolean" } }
  ]"#;
  let commands = load_command_definitions_from_json_str( complete ).expect( "the schema is declared" );
  assert_eq!( commands[ 0 ].output_schema().kind, Kind::Boolean );
}

/// FT-2: `kind` is the only required key — `fields`, `description`, `sensitive`, and a
/// field's `description`/`optional`/`sensitive` all default; `fields:` becomes the record
/// its `Object` stands for.
// test_kind: ft_spec(FT-2)  [feature/06_web_api_modality]
#[ test ]
fn bare_kind_is_the_smallest_yaml_declaration()
{
  let yaml = r#"
- name: ".total"
  description: "Sums things"
  output_schema:
    kind: Integer
- name: ".user"
  description: "Shows a user"
  output_schema:
    kind: Object
    fields:
      - name: id
        kind: String
"#;
  let commands = load_command_definitions_from_yaml_str( yaml ).expect( "bare kinds load" );

  let total = commands[ 0 ].output_schema();
  assert_eq!( total.kind, Kind::Integer );
  assert_eq!( total.description, "" );
  assert!( !total.sensitive );

  let user = commands[ 1 ].output_schema();
  assert_eq!( user.kind, Kind::Record( vec![ FieldDefinition::new( "id", Kind::String ) ] ) );
  let Kind::Record( fields ) = &user.kind else { unreachable!() };
  assert_eq!( fields[ 0 ].description, "" );
  assert!( !fields[ 0 ].optional );
  assert!( !fields[ 0 ].sensitive );
}

fn command_with_schema( name : &str, schema : OutputSchema ) -> CommandDefinition
{
  CommandDefinition::former()
    .name( name )
    .description( "Schema well-formedness probe" )
    .output_schema( schema )
    .end()
}

fn text_routine() -> CommandRoutine
{
  Box::new( | _, _ | Ok( OutputData::new( "ok", "text" ) ) )
}

/// FT-5: each malformed shape is rejected by both `register()` and `register_with_routine()`,
/// with a message naming the command and the specific problem.
// test_kind: ft_spec(FT-5)  [feature/06_web_api_modality]
#[ test ]
fn malformed_schema_is_rejected_at_registration()
{
  let id = || FieldDefinition::new( "id", Kind::String );
  let record = | fields : Vec< FieldDefinition > | OutputSchema::new( Kind::Record( fields ) );
  let malformed =
  [
    ( ".no_fields", OutputSchema::new( Kind::Object ), "needs at least one field" ),
    ( ".list_no_fields", OutputSchema::new( Kind::List( Box::new( Kind::Object ), None ) ), "needs at least one field" ),
    ( ".empty_record", record( vec![] ), "a Record needs at least one field" ),
    ( ".duplicate", record( vec![ id(), id() ] ), "declared more than once" ),
    ( ".empty_name", record( vec![ FieldDefinition::new( "", Kind::String ) ] ), "empty name" ),
    ( ".one_member_union", OutputSchema::new( Kind::Union( vec![ Kind::Integer ] ) ), "a Union needs at least two kinds" ),
    (
      ".nested_empty",
      OutputSchema::new( Kind::List( Box::new( Kind::Record( vec![ FieldDefinition::new( "inner", Kind::Record( vec![] ) ) ] ) ), None ) ),
      "record field 'inner': a Record needs at least one field",
    ),
  ];

  for ( name, schema, problem ) in malformed
  {
    let command = command_with_schema( name, schema );

    let mut registry = CommandRegistry::new();
    let via_register = registry.register( command.clone() ).expect_err( "register() must reject a malformed schema" );
    let via_routine = registry.register_with_routine( &command, text_routine() ).expect_err( "register_with_routine() must reject a malformed schema" );

    for error in [ via_register, via_routine ]
    {
      assert!( matches!( error, Error::Registration( _ ) ), "{name}: expected Error::Registration, got {error:?}" );
      let message = error.to_string();
      assert!( message.contains( name ), "{name}: message must name the command, got: {message}" );
      assert!( message.contains( problem ), "{name}: message must state '{problem}', got: {message}" );
    }
    assert!( registry.command( name ).is_none(), "{name} must stay unregistered" );
  }

  let mut registry = CommandRegistry::new();
  registry.register( command_with_schema( ".record", record( vec![ id() ] ) ) )
    .expect( "a record with one field is well-formed" );
  registry.register_with_routine( &command_with_schema( ".names", OutputSchema::new( Kind::List( Box::new( Kind::String ), None ) ) ), text_routine() )
    .expect( "List(String) is well-formed" );
  registry.register( command_with_schema( ".free_form", record( vec![ FieldDefinition::new( "extra", Kind::Object ) ] ) ) )
    .expect( "a nested Object is the escape hatch for free-form data" );
}

/// IN-1: the commands the framework makes itself — the global `.help` and an auto-generated
/// `.greet.help` — declare plain text, and every registered command carries a schema.
// test_kind: in_spec(IN-1)  [invariant/08_mandatory_output_schema]
#[ test ]
fn framework_made_commands_declare_text_output()
{
  let mut registry = CommandRegistry::new();
  let greet = CommandDefinition::former()
    .name( ".greet" )
    .description( "Greets someone" )
    .output_schema( Kind::String )
    .end();
  registry.register( greet ).expect( "valid command" );

  for name in [ ".help", ".greet.help" ]
  {
    let command = registry.command( name ).unwrap_or_else( || panic!( "{name} must exist" ) );
    assert_eq!( command.output_schema().kind, Kind::String, "{name} must declare text output" );
  }

  let commands = registry.commands();
  assert!( commands.len() >= 3, "expected .help, .greet, and .greet.help, got {:?}", commands.keys() );
  for ( name, command ) in &commands
  {
    assert!( command.output_schema().kind.output_kind_error().is_none(), "{name} must carry a well-formed schema" );
  }
}
