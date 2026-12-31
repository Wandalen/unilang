//!
//! Tests for template generation functions
//!

use cargo_unilang::templates::*;

#[test]
fn test_cargo_toml_minimal()
{
  let content = cargo_toml( "my-cli", None, None );
  assert!( content.contains( "name = \"my-cli\"" ) );
  // BUG-133 task/cargo_unilang/bug/133_new_projects_never_compile.md — asserts the stale pin; should assert the current unilang version
  assert!( content.contains( "unilang = \"0.46\"" ) );
  assert!( content.contains( "Do NOT create build.rs" ) );
  assert!( content.contains( "license = \"MIT\"" ) );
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

#[test]
fn test_commands_yaml_minimal_has_example_command()
{
  let content = commands_yaml_minimal();
  assert!( content.contains( ".greet" ) );
  assert!( content.contains( ".help" ) );
  assert!( content.contains( "Unilang does ALL of this automatically" ) );
}

#[test]
fn test_commands_yaml_full_has_multiple_commands()
{
  let content = commands_yaml_full();
  assert!( content.contains( ".greet" ) );
  assert!( content.contains( ".echo" ) );
  assert!( content.contains( ".help" ) );
}

/// Every command in both `commands.yaml` templates declares an `output_schema` that unilang's
/// own `OutputSchema` accepts. A manifest command without one fails the build, and a scaffolded
/// project that doesn't build would be the first thing a new user sees.
#[test]
fn test_commands_yaml_templates_declare_output_schemas()
{
  for ( template, content ) in [ ( "minimal", commands_yaml_minimal() ), ( "full", commands_yaml_full() ) ]
  {
    let commands : Vec< serde_yaml_ng::Value > = serde_yaml_ng::from_str( content )
      .unwrap_or_else( | error | panic!( "the {template} template isn't valid YAML: {error}" ) );
    assert!( !commands.is_empty(), "the {template} template defines no commands" );
    for command in &commands
    {
      let name = command[ "name" ].as_str().unwrap_or_default();
      let schema : unilang::data::OutputSchema = serde_yaml_ng::from_value( command[ "output_schema" ].clone() )
        .unwrap_or_else( | error | panic!( "{template} template: {name} has no valid output_schema: {error}" ) );
      assert_eq!( schema.kind, unilang::data::Kind::String, "{template} template: {name} prints text" );
    }
  }
}

#[test]
fn test_main_rs_minimal_contains_key_elements()
{
  let content = main_rs_minimal();
  assert!( content.contains( "StaticCommandRegistry::from_commands" ) );
  assert!( content.contains( "include!" ) );
  assert!( content.contains( "STATIC_COMMANDS" ) );
  assert!( content.contains( "NO custom build.rs" ) );
}

#[test]
fn test_main_rs_full_has_error_handling()
{
  let content = main_rs_full();
  assert!( content.contains( "process::exit" ) );
  assert!( content.contains( "match run()" ) );
}
