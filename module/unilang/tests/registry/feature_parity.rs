//! Tests for `StaticCommandRegistry` feature parity with `CommandRegistry`.
//!
//! ## Test Matrix
//!
//! | Test | Feature | Expected | Status |
//! |------|---------|----------|--------|
//! | `test_static_register_validates_command_name` | H2 Validation | Err for invalid | TBD |
//! | `test_static_register_validates_namespace` | H2 Validation | Err for invalid | TBD |
//! | `test_static_register_validates_storage_types` | H2 Validation | Err for multiple+scalar | TBD |
//! | `test_static_registry_generates_auto_help` | Auto-help | .cmd.help exists | TBD |
//! | `test_static_registry_auto_help_content` | Auto-help | Help has description | TBD |
//! | `test_static_registry_no_help_for_help` | Auto-help | No .help.help | TBD |
//! | `test_alias_resolution_works_for_static` | H8 Alias | Alias maps to command | TBD |
//!
//! ## Design Rationale
//!
//! FR-REG-8 requires complete feature parity between `StaticCommandRegistry` and
//! `CommandRegistry`. These tests verify:
//!
//! 1. **Validation (H2)**: `StaticCommandRegistry::register()` must validate using
//!    the same rules as `CommandRegistry::register()` - dot prefix, namespace, storage types
//!
//! 2. **Auto-Help Generation**: Static commands must automatically generate
//!    `.command.help` counterparts just like dynamic commands
//!
//! 3. **Alias Resolution (H8)**: Command aliases defined on static commands must
//!    be resolvable during lookup
//!
//! ## Related Hypotheses
//!
//! - H2: `StaticCommandRegistry::register()` does NOT validate commands
//! - H8: Command alias resolution not tested for static commands
//!
//! ## Root Cause
//!
//! `StaticCommandRegistry::register()` was implemented as simple `HashMap` insert
//! without borrowing validation logic from `CommandRegistry`.
//!
//! ## Why Not Caught
//!
//! No tests existed comparing behavior between the two registry implementations.
//!
//! ## Fix Applied
//!
//! Aligning `StaticCommandRegistry::register()` with `CommandRegistry::register()` validation.
//!
//! ## Prevention
//!
//! All registry variants must share core validation via `command_validation` module.
//!
//! ## Pitfall
//!
//! Different registry implementations can have subtle behavioral differences that
//! only manifest in specific usage patterns (e.g., validation only matters for
//! runtime-registered commands, not build-time validated static commands).

use unilang::prelude::*;

// ============================================================================
// H2: StaticCommandRegistry::register() validation tests
// ============================================================================

/// FT-3: Dot prefix is mandatory; command without leading dot is rejected.
///
/// The `CommandDefinition` builder rejects a name without its dot, so such a command never
/// reaches `StaticCommandRegistry::register()`. The builder doesn't check everything (it
/// accepts an object output schema with no fields), so `register()` validates too (BUG-128).
// test_kind: ft_spec(FT-3)  [feature/01_command_registry]
#[cfg(feature = "static_registry")]
#[test]
fn test_static_register_validates_command_name()
{
  use std::panic;

  // Attempting to create a command with invalid name should panic in the builder
  let result = panic::catch_unwind( || {
    CommandDefinition::former()
      .name( "invalid_no_dot" )  // INVALID: missing dot prefix
      .description( "Invalid command" )
      .version( "1.0.0" )
      .output_schema( Kind::String )
      .end()
  });

  assert!(
    result.is_err(),
    "CommandDefinition builder should panic on invalid command name (missing dot prefix). \
    This is correct H2 behavior - validation at build time prevents invalid commands."
  );

  // Verify the error message mentions dot prefix
  if let Err( panic_value ) = result
  {
    let panic_msg = panic_value
      .downcast_ref::< String >()
      .map( std::string::String::as_str )
      .or_else( || panic_value.downcast_ref::< &str >().copied() )
      .unwrap_or( "" );

    assert!(
      panic_msg.contains( "MissingDotPrefix" ) || panic_msg.contains( "dot" ),
      "Error message should reference dot prefix requirement: {panic_msg}"
    );
  }
}

/// `StaticCommandRegistry::register()` must validate namespaces have dot prefix.
#[cfg(feature = "static_registry")]
#[test]
fn test_static_register_validates_namespace()
{
  use unilang::registry::StaticCommandRegistry;

  let mut static_reg = StaticCommandRegistry::new();

  // Create command with invalid namespace (non-empty without dot prefix)
  let invalid_cmd = CommandDefinition::former()
    .name( ".valid" )
    .namespace( "invalid_namespace" )  // INVALID: non-empty without dot prefix
    .description( "Command with invalid namespace" )
    .version( "1.0.0" )
    .output_schema( Kind::String )
    .end();

  // CommandRegistry correctly rejects this
  let mut dynamic_reg = unilang::registry::CommandRegistry::new();
  let result = dynamic_reg.register( invalid_cmd.clone() );

  assert!(
    result.is_err(),
    "CommandRegistry correctly rejects invalid namespace"
  );

  let result = static_reg.register( invalid_cmd );

  assert!(
    result.is_err(),
    "StaticCommandRegistry rejects an invalid namespace as CommandRegistry does"
  );
}

// ============================================================================
// Auto-help generation tests
// ============================================================================

/// Static commands must automatically generate .command.help counterparts.
/// This is core FR-REG-8 functionality - static and dynamic should behave identically.
#[cfg(feature = "static_registry")]
#[test]
fn test_static_registry_generates_auto_help()
{
  use unilang::registry::StaticCommandRegistry;

  let mut static_reg = StaticCommandRegistry::new();

  // Register a valid command
  let cmd = CommandDefinition::former()
    .name( ".test.autohelp" )
    .description( "Test command for auto-help verification" )
    .version( "1.0.0" )
    .auto_help_enabled( true )
    .output_schema( Kind::String )
    .end();

  static_reg.register( cmd ).expect( "a valid command registers" );

  // Convert to CommandRegistry to check help commands
  let command_reg = unilang::registry::CommandRegistry::try_from( static_reg ).expect( "every static command registers" );

  // The help command should exist
  let help_exists = command_reg.command( ".test.autohelp.help" ).is_some();

  assert!(
    help_exists,
    "Auto-help command '.test.autohelp.help' should be generated for static commands. \
    This is required by FR-REG-8 for feature parity with CommandRegistry."
  );
}

/// Help command content should include the original command's description.
#[cfg(feature = "static_registry")]
#[test]
fn test_static_registry_auto_help_content()
{
  use unilang::registry::StaticCommandRegistry;

  let mut static_reg = StaticCommandRegistry::new();

  let cmd = CommandDefinition::former()
    .name( ".mycommand" )
    .description( "This is my unique description for testing" )
    .version( "1.0.0" )
    .auto_help_enabled( true )
    .output_schema( Kind::String )
    .end();

  static_reg.register( cmd ).expect( "a valid command registers" );

  let command_reg = unilang::registry::CommandRegistry::try_from( static_reg ).expect( "every static command registers" );

  // Get help content
  if let Some( help_text ) = command_reg.help_for_command( ".mycommand" )
  {
    assert!(
      help_text.contains( "unique description" ),
      "Help text should contain command description. Got: {help_text}"
    );
  }
  else
  {
    panic!( "help_for_command should return help for registered command" );
  }
}

/// Help commands should not generate their own help commands (prevent recursion).
#[cfg(feature = "static_registry")]
#[test]
fn test_static_registry_no_help_for_help()
{
  use unilang::registry::StaticCommandRegistry;

  let mut static_reg = StaticCommandRegistry::new();

  let cmd = CommandDefinition::former()
    .name( ".recursive" )
    .description( "Test for help recursion prevention" )
    .version( "1.0.0" )
    .auto_help_enabled( true )
    .output_schema( Kind::String )
    .end();

  static_reg.register( cmd ).expect( "a valid command registers" );

  let command_reg = unilang::registry::CommandRegistry::try_from( static_reg ).expect( "every static command registers" );

  // .recursive.help should NOT have .recursive.help.help
  let help_help_exists = command_reg.command( ".recursive.help.help" ).is_some();

  assert!(
    !help_help_exists,
    "Help commands should not generate their own help commands (prevent infinite recursion)"
  );
}

// ============================================================================
// H8: Alias resolution tests
// ============================================================================

/// FT-4: Alias resolution returns canonical command definition.
///
/// Command aliases should be resolvable for static commands.
// test_kind: ft_spec(FT-4)  [feature/01_command_registry]
#[cfg(feature = "static_registry")]
#[test]
fn test_alias_resolution_works_for_static()
{
  use unilang::registry::StaticCommandRegistry;

  let mut static_reg = StaticCommandRegistry::new();

  let cmd = CommandDefinition::former()
    .name( ".long.command.name" )
    .description( "Command with aliases" )
    .version( "1.0.0" )
    .aliases( vec![ ".lcn".to_string(), ".lc".to_string() ] )
    .output_schema( Kind::String )
    .end();

  static_reg.register( cmd ).expect( "a valid command registers" );

  let command_reg = unilang::registry::CommandRegistry::try_from( static_reg ).expect( "every static command registers" );

  // Build alias map like the CLI does
  let mut alias_map = std::collections::HashMap::new();
  for ( full_name, cmd_def ) in &command_reg.commands()
  {
    for alias in cmd_def.aliases()
    {
      alias_map.insert( alias.clone(), full_name.clone() );
    }
  }

  // Aliases should map to the command
  assert!(
    alias_map.get( ".lcn" ) == Some( &".long.command.name".to_string() ),
    "Alias '.lcn' should resolve to '.long.command.name'"
  );

  assert!(
    alias_map.get( ".lc" ) == Some( &".long.command.name".to_string() ),
    "Alias '.lc' should resolve to '.long.command.name'"
  );
}

/// Converted registry should preserve all command metadata including aliases.
#[cfg(feature = "static_registry")]
#[test]
fn test_conversion_preserves_aliases()
{
  use unilang::registry::StaticCommandRegistry;

  let mut static_reg = StaticCommandRegistry::new();

  let cmd = CommandDefinition::former()
    .name( ".aliased.cmd" )
    .description( "Command with aliases" )
    .version( "1.0.0" )
    .aliases( vec![ ".ac".to_string() ] )
    .output_schema( Kind::String )
    .end();

  static_reg.register( cmd ).expect( "a valid command registers" );

  let command_reg = unilang::registry::CommandRegistry::try_from( static_reg ).expect( "every static command registers" );

  if let Some( converted_cmd ) = command_reg.command( ".aliased.cmd" )
  {
    assert!(
      converted_cmd.aliases().contains( &".ac".to_string() ),
      "Converted command should preserve aliases"
    );
  }
  else
  {
    panic!( "Command should exist after conversion" );
  }
}

// ============================================================================
// Duplicate detection parity
// ============================================================================

/// `StaticCommandRegistry` should detect duplicate registrations.
/// `CommandRegistry::register()` returns Err for duplicates.
#[cfg(feature = "static_registry")]
#[test]
fn test_static_register_detects_duplicates()
{
  use unilang::registry::StaticCommandRegistry;

  let mut static_reg = StaticCommandRegistry::new();

  let cmd1 = CommandDefinition::former()
    .name( ".duplicate" )
    .description( "First registration" )
    .version( "1.0.0" )
    .output_schema( Kind::String )
    .end();

  let cmd2 = CommandDefinition::former()
    .name( ".duplicate" )
    .description( "Second registration - should fail" )
    .version( "2.0.0" )
    .output_schema( Kind::String )
    .end();

  static_reg.register( cmd1.clone() ).expect( "the first registration succeeds" );
  let result = static_reg.register( cmd2.clone() );

  assert!( result.is_err(), "StaticCommandRegistry rejects a duplicate registration" );
  assert_eq!(
    static_reg.command( ".duplicate" ).map( | cmd | cmd.description().to_string() ),
    Some( "First registration".to_string() ),
    "the first registration survives the refused duplicate"
  );

  // CommandRegistry behaves the same way
  let mut dynamic_reg = unilang::registry::CommandRegistry::new();
  dynamic_reg.register( cmd1 ).expect( "the first registration succeeds" );
  let result = dynamic_reg.register( cmd2 );

  assert!(
    result.is_err(),
    "CommandRegistry correctly rejects duplicate registration"
  );
}

/// `StaticCommandRegistry`'s registration methods apply `CommandRegistry`'s rules: a duplicate
/// is refused and the first definition kept, a malformed command is refused, and so is a
/// definition under a static command's name, while a routine can still be bound to that
/// command, once.
///
/// ## Root Cause
///
/// `register()` inserted into the dynamic map unconditionally and returned `()`, and
/// `register_with_routine()` did the same before returning `Ok`, so neither could refuse a
/// command: a duplicate replaced the first definition and a malformed one was registered.
///
/// ## Why Not Caught
///
/// The parity tests rested on the builder validating every definition, which it doesn't (it
/// accepts an object output schema with no fields), and the duplicate test's assertion on the
/// static registry was commented out because `register()` had no error to return.
///
/// ## Fix Applied
///
/// Both methods call `validate_command_for_registration()` and refuse a name already
/// registered, and `register()` returns `Result`. `register_with_routine()` still binds a
/// routine to a static command, which is how a routine reaches a command from YAML.
///
/// ## Prevention
///
/// This test replays the report's reproduction against the static registry, then covers the
/// static-tier cases the dynamic registry has no counterpart for.
///
/// ## Pitfall
///
/// Registries that must agree drift when each inlines its own registration; both call
/// `command_validation`, and a method that can refuse a command returns `Result`.
// test_kind: bug_reproducer(BUG-128)
#[cfg(feature = "static_registry")]
#[test]
fn test_static_register_applies_command_registry_rules()
{
  use unilang::registry::{ CommandRoutine, RegistryMode, StaticCommandRegistry };
  use unilang::static_data::{ StaticCommandDefinition, StaticCommandMap, StaticKind, StaticOutputSchema };

  let deploy = | description : &str | CommandDefinition::former().name( ".deploy" ).description( description ).output_schema( Kind::String ).end();
  // A record output with no fields is malformed (FR-SCHEMA-5); the builder accepts it
  let malformed = CommandDefinition::former().name( ".report" ).description( "d" ).output_schema( Kind::Object ).end();

  let mut registry = StaticCommandRegistry::new();
  registry.register( deploy( "first" ) ).expect( "the first .deploy registers" );
  assert!( registry.register( deploy( "second" ) ).is_err(), "a second .deploy is refused" );
  assert!( registry.register( malformed ).is_err(), "a malformed .report is refused" );
  assert_eq!(
    registry.command( ".deploy" ).map( | command | command.description().to_string() ),
    Some( "first".to_string() ),
    ".deploy keeps its first definition"
  );
  assert!( !registry.contains( ".report" ), "the malformed .report isn't registered" );

  static STATUS : StaticCommandDefinition = StaticCommandDefinition
  {
    name : ".status",
    namespace : "",
    description : "Shows the status",
    hint : "",
    arguments : &[],
    routine_link : None,
    status : "stable",
    version : "1.0.0",
    tags : &[],
    aliases : &[],
    permissions : &[],
    idempotent : true,
    deprecation_message : "",
    http_method_hint : "",
    examples : &[],
    auto_help_enabled : true,
    category : "",
    show_version_in_help : true,
    short_desc : "",
    hidden_from_list : false,
    priority : 0,
    group : "",
    output_schema : StaticOutputSchema::new( StaticKind::String ),
    error_schema : &[],
    effect : None,
    surfaces : &[],
    annotations : &[],
  };
  static PHF_MAP : unilang::phf::Map< &'static str, &'static StaticCommandDefinition > = unilang::phf::phf_map!
  {
    ".status" => &STATUS,
  };
  static COMMANDS : StaticCommandMap = StaticCommandMap::from_phf_internal( &PHF_MAP );

  let mut registry = StaticCommandRegistry::from_commands( &COMMANDS );
  let status = registry.command( ".status" ).expect( "the static registry holds .status" );
  // Refused in every mode, since `set_mode()` can bring the static command back into view
  registry.set_mode( RegistryMode::DynamicOnly );
  assert!( registry.register( status.clone() ).is_err(), "a definition under a static command's name is refused" );
  registry.set_mode( RegistryMode::Hybrid );

  let routine = || -> CommandRoutine
  {
    Box::new( | _, _ | Ok( unilang::data::OutputData { content : "ok".to_string(), format : "text".to_string(), execution_time_ms : None } ) )
  };
  registry.register_with_routine( status.clone(), routine() ).expect( "a routine binds to a static command" );
  assert!( registry.register_with_routine( status, routine() ).is_err(), "a second routine for .status is refused" );
}

// ============================================================================
// Design documentation test
// ============================================================================

#[test]
fn test_feature_parity_design_note()
{
  // FR-REG-8 Feature Parity Requirements:
  //
  // StaticCommandRegistry MUST implement the same features as CommandRegistry:
  //
  // 1. VALIDATION
  //    - validate_command_name(): dot prefix check
  //    - validate_namespace(): dot prefix for non-empty
  //    - validate_parameter_storage_types(): multiple:true requires Kind::List
  //    - register() should return Result<(), Error>
  //
  // 2. AUTO-HELP GENERATION
  //    - Commands with auto_help=true get .command.help counterpart
  //    - Help commands don't get their own help (prevent recursion)
  //    - Help content includes description, arguments, examples
  //
  // 3. DUPLICATE DETECTION
  //    - Second registration of same command name should Err
  //    - Prevents silent overwrite bugs
  //
  // 4. ALIAS RESOLUTION
  //    - Aliases stored in command should be resolvable via alias map
  //    - Conversion should preserve aliases
  //
  // Implementation approach:
  // - StaticCommandRegistry::register() calls validate_command_for_registration()
  // - Returns Result<(), Error> instead of ()
  // - Help commands come from CommandRegistry when the registry is converted
  // - Checks for duplicates before insert
}
