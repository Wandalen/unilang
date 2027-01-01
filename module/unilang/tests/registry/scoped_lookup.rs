//!
//! Tests for versioned and namespace-scoped lookup.
//!
//! `VersionRequirement` follows Cargo's requirement forms; `command_matching` returns a
//! command only when its version satisfies one, so version skew between a caller and the
//! registry is detected instead of running an incompatible command. `commands_in` and
//! `unregister_namespace` treat a namespace as the unit a plugin owns.
//!
//! All tests use real implementations without mocking.

use unilang::data::{ CommandDefinition, Kind, OutputData, VersionType };
use unilang::registry::{ CommandRegistry, VersionRequirement };

fn requirement( text : &str ) -> VersionRequirement
{
  text.parse().unwrap_or_else( | error | panic!( "{text} must parse: {error}" ) )
}

#[ test ]
fn caret_requirements_follow_cargo()
{
  for ( text, accepted, rejected ) in
  [
    ( "^1.4.2", [ "1.4.2", "1.9.0", "1.4.10" ], [ "1.4.1", "2.0.0", "0.9.9" ] ),
    ( "1.4", [ "1.4.0", "1.4", "1.99.1" ], [ "1.3.9", "2.0", "2" ] ),
    ( "^1", [ "1", "1.0.0", "1.9.9" ], [ "0.9", "2.0.0", "10.0.0" ] ),
    ( "^0.4.2", [ "0.4.2", "0.4.9", "0.4.10" ], [ "0.4.1", "0.5.0", "1.0.0" ] ),
    ( "^0.0.2", [ "0.0.2", "0.0.2", "0.0.2" ], [ "0.0.1", "0.0.3", "0.1.0" ] ),
    ( "^0.0", [ "0.0.0", "0.0.7", "0.0" ], [ "0.1.0", "1.0.0", "1" ] ),
    ( "^0", [ "0.0.1", "0.9.9", "0" ], [ "1.0.0", "1", "2.0" ] ),
  ]
  {
    let requirement = requirement( text );
    for version in accepted
    {
      assert!( requirement.matches( version ), "{text} must accept {version}" );
    }
    for version in rejected
    {
      assert!( !requirement.matches( version ), "{text} must reject {version}" );
    }
  }
}

#[ test ]
fn any_and_exact_requirements_handle_non_numeric_versions()
{
  assert!( requirement( "*" ).matches( "nightly" ) && requirement( "*" ).matches( "1.0.0" ) );
  assert!( requirement( "=nightly" ).matches( "nightly" ) );
  assert!( !requirement( "=1.0" ).matches( "1.0.0" ), "= compares the text exactly" );
  assert!( !requirement( "^1" ).matches( "1.0.0-beta" ), "a version with a suffix isn't numeric" );
  assert!( !requirement( "^1" ).matches( "+1" ) );
}

#[ test ]
fn requirement_text_round_trips_and_rejects_garbage()
{
  for text in [ "*", "=1.2.3", "^1.4", "2", "0.3.1" ]
  {
    assert_eq!( requirement( text ).to_string(), text );
  }
  for text in [ "", "=", "^", "1.2.3.4", "1..2", "x.1", "^+1", ">=1.0" ]
  {
    let error = text.parse::< VersionRequirement >().expect_err( text );
    assert!( error.contains( "invalid version requirement" ), "got: {error}" );
  }
}

fn command( name : &str, version : &str ) -> CommandDefinition
{
  CommandDefinition::former()
    .name( name )
    .description( "scoped lookup fixture" )
    .output_schema( Kind::String )
    .end()
    .with_version( VersionType::new( version ).unwrap() )
}

#[ test ]
fn command_matching_detects_version_skew()
{
  let mut registry = CommandRegistry::new();
  registry.register( command( ".deploy", "2.1.0" ) ).unwrap();

  assert_eq!( registry.command_matching( ".deploy", &requirement( "^2" ) ).unwrap().version().as_str(), "2.1.0" );
  assert!( registry.command_matching( ".deploy", &requirement( "^1.4" ) ).is_none(), "a 1.x caller must not get 2.1.0" );
  assert!( registry.command_matching( ".missing", &requirement( "*" ) ).is_none() );
}

#[ test ]
fn namespace_scope_respects_segment_boundaries()
{
  let mut registry = CommandRegistry::new();
  for name in [ ".video.play", ".video.cut.fast", ".videos.list", ".video" ]
  {
    registry.register( command( name, "1.0.0" ) ).unwrap();
  }

  let names : Vec< String > = registry.commands_in( ".video" ).iter().map( CommandDefinition::full_name ).collect();

  assert_eq!( names, [ ".video.cut.fast", ".video.cut.fast.help", ".video.play", ".video.play.help" ], "`.video` and its `.video.help` lie outside" );
  assert_eq!( registry.commands_in( ".video." ).len(), names.len(), "a trailing dot names the same namespace" );
}

#[ test ]
fn unregister_namespace_removes_what_a_plugin_owns()
{
  let mut registry = CommandRegistry::new();
  for name in [ ".plugin.a", ".plugin.b" ]
  {
    registry.register_with_routine( &command( name, "1.0.0" ), Box::new( | _, _ | Ok( OutputData::new( "", "text" ) ) ) ).unwrap();
  }
  registry.register( command( ".host", "1.0.0" ) ).unwrap();

  let removed : Vec< String > = registry.unregister_namespace( ".plugin" ).iter().map( CommandDefinition::full_name ).collect();

  assert_eq!( removed, [ ".plugin.a", ".plugin.b" ] );
  assert!( registry.commands_in( ".plugin" ).is_empty(), "commands and their help companions are gone" );
  assert!( registry.routine( ".plugin.a" ).is_none() && registry.routine( ".plugin.a.help" ).is_none() );
  assert!( registry.command( ".host" ).is_some() && registry.command( ".help" ).is_some() );
}

/// A clone shares routines but not later changes.
#[ test ]
fn clones_share_routines_not_changes()
{
  let mut original = CommandRegistry::new();
  original.register_with_routine( &command( ".ping", "1.0.0" ), Box::new( | _, _ | Ok( OutputData::new( "pong", "text" ) ) ) ).unwrap();

  let mut copy = original.clone();
  copy.register( command( ".only_in_copy", "1.0.0" ) ).unwrap();
  assert!( copy.unregister( ".ping" ).is_some() );

  assert!( original.command( ".only_in_copy" ).is_none() );
  assert!( original.routine( ".ping" ).is_some() );
  let result = unilang::pipeline::Pipeline::new( original ).process_command_simple( ".ping" );
  assert_eq!( result.outputs[ 0 ].content, "pong" );
}
