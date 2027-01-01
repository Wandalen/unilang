//!
//! Tests for template generation functions
//!

use cargo_unilang::templates::*;

#[test]
fn test_cargo_toml_minimal()
{
  let content = cargo_toml( "my-cli", None, None );
  assert!( content.contains( "name = \"my-cli\"" ) );
  assert!( content.contains( "license = \"MIT\"" ) );
}

/// The pins are the versions this tool is built against, with `unilang_build` as the
/// build-dependency `build.rs` calls. A literal pin goes stale with the next release (BUG-133).
#[test]
fn test_cargo_toml_pins_the_versions_it_is_built_against()
{
  let manifest : toml_edit::DocumentMut = cargo_toml( "my-cli", None, None ).parse().expect( "the template is TOML" );
  assert_eq!( manifest[ "dependencies" ][ "unilang" ].as_str(), Some( unilang::VERSION ) );
  assert_eq!( manifest[ "build-dependencies" ][ "unilang_build" ].as_str(), Some( unilang_build::VERSION ) );
}

#[test]
fn test_cargo_toml_with_author()
{
  let content = cargo_toml( "my-cli", Some( "John Doe <john@example.com>" ), None );
  assert!( content.contains( "authors = [ \"John Doe <john@example.com>\" ]" ) );
}

#[test]
fn test_cargo_toml_with_license()
{
  let content = cargo_toml( "my-cli", None, Some( "Apache-2.0" ) );
  assert!( content.contains( "license = \"Apache-2.0\"" ) );
}

/// `.help` is built into every registry, so neither template declares it: a second `.help`
/// would be refused as a duplicate when the static registry converts.
#[test]
fn test_commands_yaml_minimal_has_example_command()
{
  let content = commands_yaml_minimal();
  assert!( content.contains( ".greet" ) );
  assert!( !content.contains( "name: \".help\"" ) );
}

#[test]
fn test_commands_yaml_full_has_multiple_commands()
{
  let content = commands_yaml_full();
  assert!( content.contains( ".greet" ) );
  assert!( content.contains( ".echo" ) );
  assert!( !content.contains( "name: \".help\"" ) );
}

/// Both templates read as unilang reads a manifest: every command with an `output_schema`, every
/// validation rule in its text form. A manifest unilang refuses fails the scaffolded project's
/// build, and a project that doesn't build would be the first thing a new user sees.
#[test]
fn test_commands_yaml_templates_read_as_manifests()
{
  for ( template, content ) in [ ( "minimal", commands_yaml_minimal() ), ( "full", commands_yaml_full() ) ]
  {
    let commands : Vec< unilang::data::CommandDefinition > = serde_yaml_ng::from_str( content )
      .unwrap_or_else( | error | panic!( "the {template} template isn't a manifest unilang reads: {error}" ) );
    assert!( !commands.is_empty(), "the {template} template defines no commands" );
    for command in &commands
    {
      assert_eq!( command.output_schema().kind, unilang::data::Kind::String, "{template} template: {} prints text", command.full_name() );
    }
  }
}

#[test]
fn test_build_rs_generates_the_registry()
{
  assert!( build_rs().contains( "unilang_build::generate_static_registry()" ) );
}

#[test]
fn test_main_rs_minimal_contains_key_elements()
{
  let content = main_rs_minimal();
  assert!( content.contains( "StaticCommandRegistry::from_commands" ) );
  assert!( content.contains( "include!" ) );
  assert!( content.contains( "STATIC_COMMANDS" ) );
  assert!( content.contains( "register_typed" ) );
  assert!( content.contains( "Pipeline::from_static" ) );
}

#[test]
fn test_main_rs_full_has_error_handling()
{
  let content = main_rs_full();
  assert!( content.contains( "process::exit" ) );
  assert!( content.contains( "match run()" ) );
}
