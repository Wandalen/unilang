//! Tests for `StaticCommandRegistry` to `CommandRegistry` conversion bridge.
//!
//! ## Test Matrix
//!
//! | Test | Input | Expected |
//! |------|-------|----------|
//! | `test_static_registry_converts_to_command_registry` | empty `StaticCommandRegistry` | `CommandRegistry::try_from` succeeds |
//! | `test_converted_registry_preserves_commands` | empty `StaticCommandRegistry` | conversion succeeds |
//! | `test_converted_registry_usable_with_pipeline` | converted registry | `Pipeline::new` accepts it |
//! | `test_pipeline_from_static_constructor` | empty `StaticCommandRegistry` | `Pipeline::from_static` processes `.` |
//! | `test_pipeline_from_static_preserves_functionality` | empty `StaticCommandRegistry` | pipeline processes commands |
//! | `test_conversion_handles_declared_help_commands` | declared `.help`, `.deploy.help`, `.audit.help` | the registry's own help wins without a routine; `.audit.help` kept; a routine on `.deploy.help` fails |
//! | `test_from_static_fails_on_a_command_the_dynamic_registry_refuses` | static command with a dotless namespace | `Pipeline::from_static` fails, naming it (BUG-136) |
//!
//! ## Design Rationale
//!
//! The conversion bridge enables users to:
//! 1. Define commands statically via YAML for compile-time validation
//! 2. Convert to `CommandRegistry` for runtime use with Pipeline
//! 3. Use pattern: `Pipeline::from_static( registry )?`
//!
//! This resolves the mismatch where Pipeline requires `CommandRegistry` but
//! static definitions produce `StaticCommandRegistry`. The conversion registers every
//! command again under `CommandRegistry`'s rules, so it is `TryFrom`: a static command those
//! rules refuse (one written as a struct literal, which nothing checked) fails it, named.
//!
//! ## Related Hypotheses
//!
//! - H15: No conversion from `StaticCommandRegistry` to `CommandRegistry` - Pipeline uses concrete type
//! - H16: `Pipeline::new` takes `CommandRegistry` (NOT trait)
//! - H31: From conversion uses `expect()` - RUNTIME PANIC on invalid names
//!
//! ## Root Cause
//!
//! `StaticCommandRegistry` was designed independently without conversion path.
//!
//! ## Why Not Caught
//!
//! Original design didn't anticipate needing to use static commands with Pipeline.
//!
//! ## Fix Applied
//!
//! Added the conversion, first as `From` and, since BUG-136, as `TryFrom`, so a command the
//! dynamic registry refuses is an error instead of a logged warning and a missing command.
//!
//! ## Prevention
//!
//! Registry types should have standard conversion traits when semantically equivalent.
//!
//! ## Pitfall
//!
//! Conversion can fail if static definitions weren't validated at build time.

#[cfg(feature = "static_registry")]
mod conversion_tests
{
  use unilang::registry::CommandRegistry;
  use unilang::registry::StaticCommandRegistry;

  /// Test that `StaticCommandRegistry` can be converted to `CommandRegistry`.
  /// This is the core test for H15 - enables Pattern: `CommandRegistry::try_from( static_registry )`
  #[test]
  fn test_static_registry_converts_to_command_registry()
  {
    // Create empty static registry for now
    let static_registry = StaticCommandRegistry::new();

    let converted = CommandRegistry::try_from( static_registry );

    assert!( converted.is_ok(), "an empty static registry converts: {:?}", converted.err() );
  }

  /// Test that all commands from static registry are present in converted registry.
  #[test]
  fn test_converted_registry_preserves_commands()
  {
    // Use the global STATIC_COMMANDS if available
    // For this test, we verify empty registry converts correctly
    let static_registry = StaticCommandRegistry::new();
    let command_registry = CommandRegistry::try_from( static_registry ).expect( "an empty static registry converts" );

    // Empty static registry converts to CommandRegistry
    // The conversion itself succeeding is the key test
    // The registry may have base commands (.help) auto-registered
    let _cmd_count = command_registry.commands().len();
    // Conversion succeeded if we reach this point
  }

  /// Test that converted registry works with Pipeline.
  /// This validates the usage pattern: `Pipeline::new( CommandRegistry::try_from( registry )? )`
  #[test]
  fn test_converted_registry_usable_with_pipeline()
  {
    use unilang::pipeline::Pipeline;

    let static_registry = StaticCommandRegistry::new();
    let command_registry = CommandRegistry::try_from( static_registry ).expect( "an empty static registry converts" );

    // This should work - Pipeline accepts CommandRegistry
    let _pipeline = Pipeline::new(command_registry);

    // If this compiles and runs, the pattern works
  }

  /// Test that `Pipeline::from_static()` constructor works correctly.
  ///
  /// This validates the direct conversion pattern without intermediate variable:
  /// `Pipeline::from_static( static_registry )` vs `Pipeline::new( CommandRegistry::try_from( static_registry )? )`
  #[test]
  fn test_pipeline_from_static_constructor()
  {
    use unilang::pipeline::Pipeline;

    let static_registry = StaticCommandRegistry::new();

    // Direct construction using from_static() method
    let pipeline = Pipeline::from_static( static_registry ).expect( "an empty static registry converts" );

    // Verify pipeline is usable
    let result = pipeline.process_command_simple(".");

    // Pipeline should work - either show help or empty command list
    // The key test is that from_static() compiles and creates a working pipeline
    assert!(result.success || result.is_help_response(), "Pipeline should be functional");
  }

  /// Test that `Pipeline::from_static()` preserves command functionality.
  ///
  /// Verifies that commands registered in the static registry remain
  /// accessible through the pipeline after conversion.
  #[test]
  fn test_pipeline_from_static_preserves_functionality()
  {
    use unilang::pipeline::Pipeline;

    let static_registry = StaticCommandRegistry::new();
    let pipeline = Pipeline::from_static( static_registry ).expect( "an empty static registry converts" );

    // Process a simple command to verify pipeline functionality
    let result = pipeline.process_command_simple(".");

    // Either help response or successful execution - both valid
    assert!(
      result.success || result.is_help_response(),
      "Pipeline from static registry should process commands"
    );
  }

  /// Help commands declared in a static registry: one the converted registry already has (the
  /// global `.help`, a generated `.x.help` companion) gives way to it, one it lacks is carried
  /// over, and one with a routine bound fails the conversion rather than lose the routine.
  #[test]
  fn test_conversion_handles_declared_help_commands()
  {
    use unilang::data::{ CommandDefinition, Kind, OutputData };
    use unilang::registry::CommandRoutine;

    let command = | name : &str, auto_help : bool | CommandDefinition::former().name( name ).description( "Declared" ).auto_help_enabled( auto_help ).output_schema( Kind::String ).end();
    let routine = || -> CommandRoutine
    {
      Box::new( | _, _ | Ok( OutputData { content : "custom".to_string(), format : "text".to_string(), execution_time_ms : None } ) )
    };

    let mut registry = StaticCommandRegistry::new();
    // `.help` as unilang.commands.yaml declares it, and `.deploy.help` where `.deploy` gets a companion
    registry.register( command( ".help", true ) ).expect( ".help registers in the static registry" );
    registry.register( command( ".deploy", true ) ).expect( ".deploy registers" );
    registry.register( command( ".deploy.help", true ) ).expect( ".deploy.help registers in the static registry" );
    // `.audit` gets no companion, so its declared help command and routine are the only ones
    registry.register( command( ".audit", false ) ).expect( ".audit registers" );
    registry.register_with_routine( command( ".audit.help", true ), routine() ).expect( ".audit.help registers" );

    let converted = CommandRegistry::try_from( registry ).expect( "declared help commands the registry has give way to its own" );
    assert!( converted.command( ".help" ).is_some(), "the global .help is there" );
    assert!( converted.command( ".deploy.help" ).is_some(), ".deploy has its companion" );
    assert!( converted.command( ".audit.help" ).is_some() && converted.routine( ".audit.help" ).is_some(), "the declared .audit.help and its routine are carried over" );

    let mut registry = StaticCommandRegistry::new();
    registry.register( command( ".deploy", true ) ).expect( ".deploy registers" );
    registry.register_with_routine( command( ".deploy.help", true ), routine() ).expect( ".deploy.help registers in the static registry" );
    let error = CommandRegistry::try_from( registry ).expect_err( "a routine on a help command the registry has fails the conversion" ).to_string();
    assert!( error.contains( "static command '.deploy.help'" ), "the error names the command: {error}" );
  }

  /// A static command the dynamic registry refuses fails `Pipeline::from_static`, named,
  /// instead of going missing from the pipeline.
  ///
  /// ## Root Cause
  ///
  /// The conversion was a `From` impl, which can't return the errors its per-command
  /// registrations produce: each refused command was logged at warn level and dropped, with
  /// its routine, and `Pipeline::from_static` served a registry without it, so invoking the
  /// command said it doesn't exist.
  ///
  /// ## Why Not Caught
  ///
  /// Every conversion test started from an empty static registry or from commands that
  /// registered cleanly; none held a definition `CommandRegistry::register()` refuses.
  ///
  /// ## Fix Applied
  ///
  /// `CommandRegistry` implements `TryFrom< StaticCommandRegistry >`, returning an
  /// `Error::Registration` naming the first refused command, and `Pipeline::from_static()`
  /// returns its `Result`.
  ///
  /// ## Prevention
  ///
  /// This test converts a static command written as a struct literal with a namespace lacking
  /// its leading dot, which nothing checked until the conversion, and requires the error to
  /// name the command.
  ///
  /// ## Pitfall
  ///
  /// `From` is a promise that conversion can't fail; a conversion made of fallible steps that
  /// implements it can only hide their failures.
  // test_kind: bug_reproducer(BUG-136)
  #[test]
  fn test_from_static_fails_on_a_command_the_dynamic_registry_refuses()
  {
    use unilang::pipeline::Pipeline;
    use unilang::static_data::{ StaticCommandDefinition, StaticCommandMap, StaticKind, StaticOutputSchema };

    // A struct literal isn't checked where it's written; `CommandRegistry` refuses a
    // non-empty namespace without its leading dot
    static STATUS : StaticCommandDefinition = StaticCommandDefinition
    {
      name : ".status",
      namespace : "session",
      description : "Shows the session status",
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
      ".session.status" => &STATUS,
    };
    static COMMANDS : StaticCommandMap = StaticCommandMap::from_phf_internal( &PHF_MAP );

    let registry = StaticCommandRegistry::from_commands( &COMMANDS );
    assert!( registry.command( ".session.status" ).is_some(), "the static registry holds the command" );

    let error = Pipeline::from_static( registry ).err().expect( "a command CommandRegistry refuses fails the conversion" ).to_string();

    assert!( error.contains( "static command '.session.status'" ), "the error names the command: {error}" );
    assert!( error.contains( "'session'" ), "the error says what's wrong with it: {error}" );
  }
}
