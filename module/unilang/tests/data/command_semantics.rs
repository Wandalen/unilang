//! A command's declared semantics: `effect`, the `surfaces` it's exposed on, and its open
//! `annotations` map — reading them from a manifest, the builder's checks, and registration's.

use unilang::data::{ CommandDefinition, Effect, Kind, SURFACE_CLI, SURFACE_MCP };
use unilang::registry::CommandRegistry;

fn manifest( extra : &str ) -> String
{
  format!( "- name: .deploy\n  description: Deploys\n  output_schema: {{ kind: String }}\n{extra}" )
}

#[ test ]
fn manifest_reads_effect_surfaces_and_annotations()
{
  let yaml = manifest( "  effect: destructive\n  surfaces: [ cli, mcp ]\n  annotations: { docs.url: \"https://example.com\", audit: high }\n" );
  let commands = unilang::loader::load_command_definitions_from_yaml_str( &yaml ).unwrap();
  let deploy = &commands[ 0 ];

  assert_eq!( deploy.effect(), Some( Effect::Destructive ) );
  assert_eq!( deploy.surfaces(), [ "cli".to_string(), "mcp".to_string() ] );
  assert_eq!( deploy.annotation( "docs.url" ), Some( "https://example.com" ) );
  assert_eq!( deploy.annotation( "audit" ), Some( "high" ) );
  assert!( deploy.is_exposed_on( SURFACE_MCP ) && !deploy.is_exposed_on( "http" ) );

  // What serializes is what loads.
  let again = unilang::loader::load_command_definitions_from_yaml_str( &serde_yaml_ng::to_string( &commands ).unwrap() ).unwrap();
  assert_eq!( format!( "{:?}", again[ 0 ] ), format!( "{deploy:?}" ) );
}

#[ test ]
fn omitted_semantics_mean_undeclared_and_everywhere()
{
  let commands = unilang::loader::load_command_definitions_from_yaml_str( &manifest( "" ) ).unwrap();
  let deploy = &commands[ 0 ];

  assert_eq!( deploy.effect(), None, "an omitted effect stays undeclared rather than guessed" );
  assert!( deploy.surfaces().is_empty() && deploy.annotations().is_empty() );
  for surface in [ SURFACE_CLI, SURFACE_MCP, "anything" ]
  {
    assert!( deploy.is_exposed_on( surface ), "no surfaces means every surface, including {surface}" );
  }
}

#[ test ]
fn effect_text_forms_round_trip()
{
  for effect in [ Effect::ReadOnly, Effect::Mutating, Effect::Destructive ]
  {
    assert_eq!( effect.as_str().parse::< Effect >(), Ok( effect ) );
  }
  assert_eq!( "read_only".parse::< Effect >(), Ok( Effect::ReadOnly ) );
  let error = "readonly".parse::< Effect >().unwrap_err();
  assert!( error.contains( "read_only, mutating or destructive" ), "got: {error}" );
}

#[ test ]
fn manifest_rejects_bad_semantics()
{
  for ( extra, problem ) in
  [
    ( "  effect: sometimes\n", "sometimes" ),
    ( "  surfaces: [ CLI ]\n", "CLI" ),
    ( "  surfaces: [ cli, cli ]\n", "more than once" ),
    ( "  annotations: { Docs: x }\n", "Docs" ),
  ]
  {
    let error = unilang::loader::load_command_definitions_from_yaml_str( &manifest( extra ) ).unwrap_err().to_string();
    assert!( error.contains( problem ), "{extra:?} must be rejected naming {problem:?}, got: {error}" );
  }
}

#[ test ]
fn registration_rejects_bad_semantics_set_in_code()
{
  let deploy = CommandDefinition::former()
    .name( ".deploy" )
    .description( "Deploys" )
    .output_schema( Kind::String )
    .surfaces( vec![ "cli".into(), "Not A Surface".into() ] )
    .end();
  let mut registry = CommandRegistry::new();

  let error = registry.register_with_routine( &deploy, Box::new( | _, _ | unreachable!() ) ).unwrap_err().to_string();

  assert!( error.contains( ".deploy" ) && error.contains( "Not A Surface" ), "got: {error}" );
}

#[ test ]
fn builder_and_setters_carry_semantics()
{
  let deploy = CommandDefinition::former()
    .name( ".deploy" )
    .description( "Deploys" )
    .output_schema( Kind::String )
    .effect( Effect::Mutating )
    .surfaces( vec![ SURFACE_CLI.into() ] )
    .annotation( "docs.url", "https://example.com" )
    .end();
  assert_eq!( deploy.effect(), Some( Effect::Mutating ) );
  assert!( deploy.is_exposed_on( SURFACE_CLI ) && !deploy.is_exposed_on( SURFACE_MCP ) );
  assert_eq!( deploy.annotation( "docs.url" ), Some( "https://example.com" ) );

  let changed = deploy.clone().with_effect( None ).with_surfaces( vec![] );
  assert_eq!( changed.effect(), None );
  assert!( changed.is_exposed_on( SURFACE_MCP ) );
}

#[ test ]
fn generated_help_is_read_only_and_follows_its_command()
{
  let deploy = CommandDefinition::former()
    .name( ".deploy" )
    .description( "Deploys" )
    .output_schema( Kind::String )
    .effect( Effect::Destructive )
    .surfaces( vec![ SURFACE_CLI.into() ] )
    .end();

  let help = deploy.generate_help_command();

  assert_eq!( help.effect(), Some( Effect::ReadOnly ), "reading help never changes anything" );
  assert_eq!( help.surfaces(), deploy.surfaces(), "help is exposed where its command is" );
}
