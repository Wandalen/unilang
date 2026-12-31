//!
//! Tests for `CommandRegistry::register_or_replace()`.
//!
//! Covers: replacing an existing command and getting the old definition back, registering
//! a fresh name, validation running before anything is removed (an invalid replacement
//! leaves the existing command intact), help-companion regeneration from the replacement,
//! and the documented drop of the replaced command's routine.
//!
//! All tests use real implementations without mocking.

use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Kind, OutputData };
use unilang::registry::CommandRegistry;

fn command( name : &str, description : &str ) -> CommandDefinition
{
  CommandDefinition::former()
    .name( name )
    .description( description )
    .output_schema( Kind::String )
    .end()
}

/// Replacing a registered command stores the new definition and returns the old one.
// test_kind: ft_spec(FT-28)  [feature/01_command_registry]
#[ test ]
fn test_register_or_replace_swaps_definition_and_returns_previous()
{
  let mut registry = CommandRegistry::new();
  registry.register( command( ".test.swap", "original" ) ).unwrap();

  let previous = registry.register_or_replace( command( ".test.swap", "replacement" ) ).unwrap();

  assert_eq!( previous.expect( "replacing an existing command must return it" ).description(), "original" );
  assert_eq!( registry.command( ".test.swap" ).unwrap().description(), "replacement" );
}

/// On a name that was never registered it simply registers and returns `None`.
// test_kind: ft_spec(FT-28)  [feature/01_command_registry]
#[ test ]
fn test_register_or_replace_on_fresh_name_registers_and_returns_none()
{
  let mut registry = CommandRegistry::new();

  let previous = registry.register_or_replace( command( ".test.fresh", "new" ) ).unwrap();

  assert!( previous.is_none() );
  assert_eq!( registry.command( ".test.fresh" ).unwrap().description(), "new" );
}

/// Validation runs before removal: a replacement that fails validation under the same
/// full name must leave the existing command, its help companion, and its routine intact.
// test_kind: ft_spec(FT-28)  [feature/01_command_registry]
#[ test ]
fn test_register_or_replace_invalid_replacement_leaves_existing_untouched()
{
  let mut registry = CommandRegistry::new();
  registry
  .register_with_routine( &command( ".test.keep", "original" ), Box::new( | _cmd, _ctx | Ok( OutputData::new( "ok", "text" ) ) ) )
  .unwrap();

  // `multiple: true` on a non-List kind fails registration validation without changing the name.
  let invalid = CommandDefinition::former()
  .name( ".test.keep" )
  .description( "invalid replacement" )
  .arguments( vec!
  [
    ArgumentDefinition
    {
      name : "items".to_string(),
      kind : Kind::String,
      attributes : ArgumentAttributes { multiple : true, ..Default::default() },
      hint : String::new(),
      description : String::new(),
      validation_rules : vec![],
      aliases : vec![],
      tags : vec![],
    }
  ])
  .output_schema( Kind::String )
  .end();

  assert!( registry.register_or_replace( invalid ).is_err(), "invalid replacement must be rejected" );
  assert_eq!( registry.command( ".test.keep" ).unwrap().description(), "original" );
  assert!( registry.command( ".test.keep.help" ).is_some(), "help companion must survive a rejected replacement" );
  assert!( registry.routine( ".test.keep" ).is_some(), "routine must survive a rejected replacement" );
}

/// The help companion is regenerated from the replacement, and removed when the
/// replacement opts out of auto help.
// test_kind: ft_spec(FT-28)  [feature/01_command_registry]
#[ test ]
fn test_register_or_replace_regenerates_help_companion_from_replacement()
{
  let mut registry = CommandRegistry::new();
  registry.register( command( ".test.help_swap", "original" ) ).unwrap();
  assert!( registry.command( ".test.help_swap.help" ).is_some() );

  let no_help = CommandDefinition::former()
  .name( ".test.help_swap" )
  .description( "replacement without auto help" )
  .auto_help_enabled( false )
  .output_schema( Kind::String )
  .end();
  registry.register_or_replace( no_help ).unwrap();
  assert!( registry.command( ".test.help_swap.help" ).is_none(), "stale help companion must not outlive the replaced command" );

  registry.register_or_replace( command( ".test.help_swap", "auto help again" ) ).unwrap();
  assert!( registry.command( ".test.help_swap.help" ).is_some(), "help companion must be regenerated for the replacement" );
}

/// A successful replacement drops the old routine, same as `unregister()`.
// test_kind: ft_spec(FT-28)  [feature/01_command_registry]
#[ test ]
fn test_register_or_replace_drops_previous_routine()
{
  let mut registry = CommandRegistry::new();
  registry
  .register_with_routine( &command( ".test.routine_swap", "original" ), Box::new( | _cmd, _ctx | Ok( OutputData::new( "ok", "text" ) ) ) )
  .unwrap();

  registry.register_or_replace( command( ".test.routine_swap", "replacement" ) ).unwrap();

  assert!( registry.routine( ".test.routine_swap" ).is_none() );
}
