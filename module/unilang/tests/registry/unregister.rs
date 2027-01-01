//!
//! Tests for `CommandRegistry::unregister()` and `StaticCommandRegistry::unregister()`.
//!
//! Covers: removing a dynamically-registered command, cleanup of its auto-generated
//! `.help` companion, the unregister-then-reregister workflow the duplicate-registration
//! error message already recommends, and the static tier's runtime immutability.
//!
//! All tests use real implementations without mocking.

use unilang::data::{ CommandDefinition, Kind };
use unilang::registry::{ CommandRegistry, StaticCommandRegistry };
use unilang::static_data::{ StaticCommandDefinition, StaticCommandMap, StaticKind, StaticOutputSchema };

/// Removing a registered command returns its definition and makes it unresolvable.
// test_kind: ft_spec(FT-27)  [feature/01_command_registry]
#[ test ]
fn test_unregister_removes_command_from_dynamic_registry()
{
  let mut registry = CommandRegistry::new();
  let command = CommandDefinition::former()
    .name( ".test.gone" )
    .description( "To be removed" )
    .output_schema( Kind::String )
    .end();
  registry.register( command ).unwrap();

  assert!( registry.command( ".test.gone" ).is_some(), "Command must be present before unregister" );

  let removed = registry.unregister( ".test.gone" );

  assert!( removed.is_some(), "unregister must return the removed definition" );
  assert_eq!( removed.unwrap().name().as_str(), ".test.gone" );
  assert!( registry.command( ".test.gone" ).is_none(), "Command must be gone after unregister" );
}

/// Unregistering a command also removes its auto-generated `.help` companion.
// test_kind: ft_spec(FT-27)  [feature/01_command_registry]
#[ test ]
fn test_unregister_cleans_up_auto_generated_help_companion()
{
  let mut registry = CommandRegistry::new();
  let command = CommandDefinition::former()
    .name( ".test.withhelp" )
    .description( "Has an auto help companion" )
    .output_schema( Kind::String )
    .end();
  registry.register( command ).unwrap();

  assert!( registry.command( ".test.withhelp.help" ).is_some(), "Auto-help companion must exist after register" );

  registry.unregister( ".test.withhelp" );

  assert!( registry.command( ".test.withhelp.help" ).is_none(), "Auto-help companion must be removed with its parent command" );
}

/// Unregistering a name that was never registered returns `None` and is a no-op.
// test_kind: ft_spec(FT-27)  [feature/01_command_registry]
#[ test ]
fn test_unregister_nonexistent_command_returns_none()
{
  let mut registry = CommandRegistry::new();
  assert!( registry.unregister( ".never.existed" ).is_none() );
}

/// The exact workflow `register()`'s own duplicate-registration error message recommends —
/// `unregister()` then re-register under the same name — must actually succeed.
// test_kind: ft_spec(FT-27)  [feature/01_command_registry]
#[ test ]
fn test_unregister_then_reregister_same_name_succeeds()
{
  let mut registry = CommandRegistry::new();
  let original = CommandDefinition::former()
    .name( ".test.swap" )
    .description( "Original" )
    .output_schema( Kind::String )
    .end();
  registry.register( original ).unwrap();

  let duplicate = CommandDefinition::former()
    .name( ".test.swap" )
    .description( "Duplicate" )
    .output_schema( Kind::String )
    .end();
  assert!( registry.register( duplicate.clone() ).is_err(), "Duplicate registration must still be rejected" );

  registry.unregister( ".test.swap" );
  assert!( registry.register( duplicate ).is_ok(), "Re-registering after unregister must succeed" );
  assert_eq!( registry.command( ".test.swap" ).unwrap().description(), "Duplicate" );
}

const TEST_STATIC_COMMANDS_INTERNAL : phf::Map< &'static str, &'static StaticCommandDefinition > = phf::phf_map!
{
  ".test.static_only" => &StaticCommandDefinition
  {
    name: ".test.static_only",
    namespace: ".test",
    description: "A compile-time static command",
    hint: "",
    arguments: &[],
    routine_link: None,
    status: "stable",
    version: "1.0.0",
    tags: &[],
    aliases: &[],
    permissions: &[],
    idempotent: true,
    deprecation_message: "",
    http_method_hint: "GET",
    examples: &[],
    auto_help_enabled: true,
    category: "",
    show_version_in_help: true,
    short_desc: "",
    hidden_from_list: false,
    priority: 0,
    group: "",
    output_schema: StaticOutputSchema::new( StaticKind::String ),
    error_schema: &[],
    effect: None,
    surfaces: &[],
    annotations: &[],
  },
};

static TEST_STATIC_COMMANDS : StaticCommandMap = StaticCommandMap::from_phf_internal( &TEST_STATIC_COMMANDS_INTERNAL );

/// `StaticCommandRegistry::unregister()` removes a dynamically-added command.
// test_kind: ft_spec(FT-27)  [feature/01_command_registry]
#[ test ]
fn test_static_registry_unregister_removes_dynamic_command()
{
  let mut registry = StaticCommandRegistry::from_commands( &TEST_STATIC_COMMANDS );
  let command = CommandDefinition::former()
    .name( ".test.dynadd" )
    .description( "Added at runtime" )
    .output_schema( Kind::String )
    .end();
  registry.register( command ).expect( "a valid command registers" );

  assert!( registry.contains( ".test.dynadd" ) );
  let removed = registry.unregister( ".test.dynadd" );

  assert!( removed.is_some() );
  assert!( !registry.contains( ".test.dynadd" ) );
}

/// `StaticCommandRegistry::unregister()` cannot remove a compile-time (PHF) static command —
/// the static tier is a `&'static` reference and immutable at runtime by construction.
// test_kind: ft_spec(FT-27)  [feature/01_command_registry]
#[ test ]
fn test_static_registry_unregister_cannot_remove_static_tier_command()
{
  let mut registry = StaticCommandRegistry::from_commands( &TEST_STATIC_COMMANDS );

  assert!( registry.contains( ".test.static_only" ), "Static command must be present before the attempt" );
  let removed = registry.unregister( ".test.static_only" );

  assert!( removed.is_none(), "Static-tier commands cannot be removed at runtime" );
  assert!( registry.contains( ".test.static_only" ), "Static command must remain present after the no-op attempt" );
}
