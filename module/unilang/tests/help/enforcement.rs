//!
//! Comprehensive tests for mandatory help enforcement system
//!
//! This test suite validates that the help system is now completely mandatory:
//! 1. Every command MUST have a .*.help counterpart automatically generated
//! 2. Global .help command MUST always be present
//! 3. No flexibility or opt-out mechanisms exist
//! 4. Help enforcement works for all registration methods
//!

use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, CommandName, Kind, OutputData };
use unilang::registry::CommandRegistry;
use unilang::interpreter::ExecutionContext;
use unilang::pipeline::Pipeline;

/// Test routine for mandatory help tests
#[allow(clippy::unnecessary_wraps)]
fn test_routine( _cmd : unilang::semantic::VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, unilang::data::ErrorData >
{
  Ok( OutputData
  {
    content : "Test command executed successfully".to_string(),
    format : "text".to_string(),
      execution_time_ms : None,
  })
}

/// FT-6: `.cmd.help` command is automatically available and returns help.
// test_kind: ft_spec(FT-6)  [feature/04_help_system]
#[ test ]
fn test_mandatory_help_counterpart_generation()
{
  let mut registry = CommandRegistry::new();

  // Create a simple test command
  let cmd = CommandDefinition::former()
    .name( ".test_mandatory" )
    .namespace( "" )
    .description( "Test command for mandatory help validation" )
    .hint( "Mandatory test" )
    .status( "stable" )
    .version( "1.0.0" )
    .output_schema( Kind::String )
    .end();

  // Register command using basic runtime registration
  let result = registry.register_with_routine( &cmd, Box::new( test_routine ) );
  assert!( result.is_ok(), "Command registration should succeed" );

  // MANDATORY: Both main command and help command MUST exist
  assert!( registry.command( ".test_mandatory" ).is_some(), "Main command must be registered" );
  assert!( registry.command( ".test_mandatory.help" ).is_some(), "Help command MUST be automatically generated" );

  // Verify help command properties
  let help_cmd = registry.command( ".test_mandatory.help" ).unwrap();
  assert_eq!( help_cmd.name().as_str(), ".test_mandatory.help" );
  assert!( help_cmd.description().contains( "help information" ) );
  assert!( help_cmd.tags().contains( &"help".to_string() ) );
  assert!( help_cmd.idempotent() );
  assert!( !help_cmd.auto_help_enabled() ); // Prevent recursive help

  println!( "✅ Mandatory help counterpart generation enforced" );
}

#[ test ]
fn test_mandatory_help_for_all_registration_methods()
{
  let mut registry = CommandRegistry::new();

  // Test 1: register_with_routine method
  let cmd1 = CommandDefinition::former()
    .name( ".test_runtime" )
    .description( "Runtime registration test" )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &cmd1, Box::new( test_routine ) ).unwrap();
  assert!( registry.command( ".test_runtime.help" ).is_some(), "Runtime registration MUST generate help" );

  // Test 2: register method (for CommandDefinition only)
  let cmd2 = CommandDefinition::former()
    .name( ".test_register" )
    .description( "Register method test" )
    .output_schema( Kind::String )
    .end();

  registry.register( cmd2 ).expect( "Registration should succeed" );
  // Note: register() only adds the command definition, not the routine
  // So we manually check that the command is there, but help generation
  // happens in register_with_routine which is the primary registration method

  // Test 3: register_with_auto_help (should behave identically to register_with_routine)
  let cmd3 = CommandDefinition::former()
    .name( ".test_auto_help" )
    .description( "Auto help registration test" )
    .output_schema( Kind::String )
    .end();

  registry.register_with_auto_help( cmd3, Box::new( test_routine ) ).unwrap();
  assert!( registry.command( ".test_auto_help.help" ).is_some(), "register_with_auto_help MUST generate help" );

  println!( "✅ All registration methods enforce mandatory help generation" );
}

#[ test ]
fn test_mandatory_global_help_command()
{
  // Create a fresh registry
  let registry = CommandRegistry::new();

  // Global .help command MUST always be present
  assert!( registry.command( ".help" ).is_some(), "Global .help command MUST always exist" );
  assert!( registry.routine( ".help" ).is_some(), "Global .help routine MUST be available" );

  // Verify global help command properties
  let global_help = registry.command( ".help" ).unwrap();
  assert_eq!( global_help.name().as_str(), ".help" );
  assert!( global_help.description().contains( "help information" ) );
  assert!( global_help.tags().contains( &"help".to_string() ) );
  assert!( global_help.tags().contains( &"system".to_string() ) );
  assert!( global_help.tags().contains( &"global".to_string() ) );
  assert!( global_help.idempotent() );
  assert!( !global_help.auto_help_enabled() ); // Prevent recursive help

  println!( "✅ Mandatory global .help command always present" );
}

#[ test ]
fn test_help_generated_by_default()
{
  let mut registry = CommandRegistry::new();

  // Create command and register it using defaults (auto_help_enabled defaults to true)
  let cmd = CommandDefinition::former()
    .name( ".test_no_flexibility" )
    .description( "Test that help is generated by default" )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &cmd, Box::new( test_routine ) ).unwrap();

  // Help MUST be generated by default
  assert!( registry.command( ".test_no_flexibility.help" ).is_some(),
           "Help MUST be generated by default (auto_help_enabled defaults to true)" );

  println!( "✅ Help is generated by default" );
}

#[ test ]
fn test_help_not_generated_for_help_commands()
{
  let mut registry = CommandRegistry::new();

  let cmd = CommandDefinition::former()
    .name( ".test_help_recursion" )
    .description( "Test help recursion prevention" )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &cmd, Box::new( test_routine ) ).unwrap();

  // Primary command should have help
  assert!( registry.command( ".test_help_recursion.help" ).is_some(), "Primary command should have help" );

  // Help command should NOT have its own help command (prevent infinite recursion)
  assert!( registry.command( ".test_help_recursion.help.help" ).is_none(),
           "Help commands should not generate recursive help" );

  println!( "✅ Help recursion properly prevented" );
}

#[ test ]
fn test_mandatory_help_with_complex_commands()
{
  let mut registry = CommandRegistry::new();

  // Create a complex command with namespace, arguments, examples, etc.
  let complex_cmd = CommandDefinition::former()
    .name( ".complex_test" )
    .namespace( ".testing" )
    .description( "Complex command for comprehensive help testing" )
    .hint( "Complex test command" )
    .status( "stable" )
    .version( "2.0.0" )
    .arguments( vec![
      ArgumentDefinition {
        name : "input".to_string(),
        description : "Input parameter".to_string(),
        kind : Kind::String,
        hint : "String input".to_string(),
        attributes : ArgumentAttributes {
          optional : false,
          ..Default::default()
        },
        validation_rules : vec![],
        aliases : vec![ "i".to_string() ],
        tags : vec![],
      },
      ArgumentDefinition {
        name : "count".to_string(),
        description : "Number of iterations".to_string(),
        kind : Kind::Integer,
        hint : "Iteration count".to_string(),
        attributes : ArgumentAttributes {
          optional : true,
          default : Some( "1".to_string() ),
          ..Default::default()
        },
        validation_rules : vec![],
        aliases : vec![ "c".to_string() ],
        tags : vec![],
      }
    ])
    .examples( vec![
      ".testing.complex_test input::value".to_string(),
      ".testing.complex_test value 5".to_string()
    ])
    .aliases( vec![ ".ct".to_string() ] )
    .tags( vec![ "complex".to_string(), "testing".to_string() ] )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &complex_cmd, Box::new( test_routine ) ).unwrap();

  // Verify both primary and help commands exist
  assert!( registry.command( ".testing.complex_test" ).is_some(), "Complex command should be registered" );
  assert!( registry.command( ".testing.complex_test.help" ).is_some(), "Complex command MUST have help" );

  // Verify help command contains comprehensive information
  let help_text = registry.help_for_command( ".testing.complex_test" ).unwrap();
  assert!( help_text.contains( "Complex command for comprehensive help testing" ) );
  assert!( help_text.contains( "input" ) ); // Should mention arguments
  assert!( help_text.contains( "count" ) );
  assert!( help_text.contains( "Examples:" ) ); // Should include examples
  assert!( help_text.contains( "Aliases:" ) ); // Should include aliases

  println!( "✅ Mandatory help works correctly with complex commands" );
}

#[ test ]
fn test_help_command_execution_mandatory()
{
  let mut registry = CommandRegistry::new();

  let cmd = CommandDefinition::former()
    .name( ".test_execution" )
    .description( "Test help command execution" )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &cmd, Box::new( test_routine ) ).unwrap();

  // Get the help routine
  let help_routine = registry.routine( ".test_execution.help" ).unwrap();

  // Execute the help routine
  let context = ExecutionContext::default();
  let mock_cmd_def = CommandDefinition::former()
    .name( ".mock" )
    .description( "Mock command for testing" )
    .output_schema( Kind::String )
    .end();
  let verified_cmd = unilang::semantic::VerifiedCommand {
    definition: mock_cmd_def,
    arguments: std::collections::HashMap::new(),
  };
  let result = help_routine( verified_cmd, context );

  assert!( result.is_ok(), "Help routine execution should succeed" );
  let output = result.unwrap();
  assert!( output.content.contains( ".test_execution" ), "Help output should mention command name" );
  assert_eq!( output.format, "text", "Help output should be text format" );

  println!( "✅ Mandatory help commands execute successfully" );
}

#[ test ]
fn test_global_help_execution()
{
  let registry = CommandRegistry::new();

  // Get the global help routine
  let global_help_routine = registry.routine( ".help" ).unwrap();

  // Execute the global help routine
  let context = ExecutionContext::default();
  let mock_cmd_def = CommandDefinition::former()
    .name( ".mock_global" )
    .description( "Mock command for global testing" )
    .output_schema( Kind::String )
    .end();
  let verified_cmd = unilang::semantic::VerifiedCommand {
    definition: mock_cmd_def,
    arguments: std::collections::HashMap::new(),
  };
  let result = global_help_routine( verified_cmd, context );

  assert!( result.is_ok(), "Global help routine execution should succeed" );
  let output = result.unwrap();
  assert!( output.content.contains( "Available Commands" ), "Global help should list available commands" );
  assert!( output.content.contains( ".help" ), "Global help should mention itself" );
  assert_eq!( output.format, "text", "Global help output should be text format" );

  println!( "✅ Global help command executes successfully" );
}

#[ test ]
fn test_help_enforcement_edge_cases()
{
  let mut registry = CommandRegistry::new();

  // Test 1: Empty name is rejected at the type level
  // The builder panics at .end() for invalid names, so we test CommandName directly
  assert!( CommandName::new( "" ).is_err(), "Empty name should be rejected by CommandName" );

  // Test 2: Name without dot prefix is rejected at the type level
  assert!( CommandName::new( "no_dot" ).is_err(), "Name without dot prefix should be rejected by CommandName" );

  // Test 3: Registering same command twice should fail
  let duplicate_cmd = CommandDefinition::former()
    .name( ".duplicate" )
    .description( "Duplicate test" )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &duplicate_cmd, Box::new( test_routine ) ).unwrap();
  let result = registry.register_with_routine( &duplicate_cmd, Box::new( test_routine ) );
  assert!( result.is_err(), "Duplicate command registration should fail" );

  // But the first registration should have generated help
  assert!( registry.command( ".duplicate.help" ).is_some(), "First registration should have generated help" );

  println!( "✅ Help enforcement handles edge cases correctly" );
}

#[ test ]
fn test_mandatory_help_always_enforced()
{
  let mut registry = CommandRegistry::new();

  // Help generation is now mandatory with no opt-out mechanism
  let cmd = CommandDefinition::former()
    .name( ".test_mandatory_enforcement" )
    .description( "Test that help is always mandatory" )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &cmd, Box::new( test_routine ) ).unwrap();
  assert!( registry.command( ".test_mandatory_enforcement.help" ).is_some(),
           "Help MUST always be generated - no exceptions" );

  println!( "✅ Mandatory help always enforced with no opt-out mechanism" );
}

#[ test ]
fn test_help_content_comprehensive()
{
  let mut registry = CommandRegistry::new();

  let comprehensive_cmd = CommandDefinition::former()
    .name( ".comprehensive" )
    .namespace( ".test" )
    .description( "Comprehensive command for testing help content completeness" )
    .hint( "Complete test" )
    .status( "stable" )
    .version( "3.0.0" )
    .arguments( vec![
      ArgumentDefinition {
        name : "required_param".to_string(),
        description : "A required parameter for testing".to_string(),
        kind : Kind::String,
        hint : "Required string parameter".to_string(),
        attributes : ArgumentAttributes {
          optional : false,
          ..Default::default()
        },
        validation_rules : vec![],
        aliases : vec![ "req".to_string() ],
        tags : vec![ "required".to_string() ],
      }
    ])
    .examples( vec![ ".test.comprehensive required_param::value".to_string() ] )
    .aliases( vec![ ".comp".to_string() ] )
    .tags( vec![ "comprehensive".to_string() ] )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &comprehensive_cmd, Box::new( test_routine ) ).unwrap();

  // Get comprehensive help text
  let help_text = registry.help_for_command( ".test.comprehensive" ).unwrap();

  // Verify all mandatory sections are present (Standard verbosity)
  assert!( help_text.contains( "Usage: .test.comprehensive" ), "Help must include usage line with full name" );
  assert!( help_text.contains( "(v3.0.0)" ), "Help must include version" );
  assert!( help_text.contains( "Comprehensive command for testing help content completeness" ), "Help must include description" );
  assert!( help_text.contains( "Status: active" ), "Help must include status" );
  assert!( help_text.contains( "Arguments:" ), "Help must include arguments section" );
  assert!( help_text.contains( "required_param (Type: string)" ), "Help must describe the argument" );
  assert!( help_text.contains( "Examples:" ), "Help must include examples section" );
  assert!( help_text.contains( "Aliases: .comp" ), "Help must include aliases section" );

  // The direct `.help` counterpart exists and renders the same page
  assert!( registry.command( ".test.comprehensive.help" ).is_some(), "Direct help command must exist" );

  println!( "✅ Help content is comprehensive and includes all mandatory sections" );
}

/// Bug reproducer for BUG-102: `.help` visible in its own help listing.
///
/// Unit-level regression guard: calls `HelpGenerator::list_commands_filtered` directly
/// rather than through `Pipeline`, per this bug's own governing task (103) Test Matrix T02.
/// The FT-8 spec case itself (Pipeline-level dispatch) is owned by
/// `test_ft8_help_not_self_referential_via_pipeline` below.
///
/// ## Root Cause
///
/// `register_mandatory_global_help_command()` in `src/registry/help.rs:213` set
/// `.with_hidden_from_list( false )` on the `.help` command definition. The interpreter
/// special-cases `.help` and calls `HelpGenerator::list_commands_filtered(None)`,
/// which filters by `!cmd.hidden_from_list()`. With the flag false, `.help` passed the
/// filter and appeared in its own listing — self-referential noise.
///
/// ## Why Not Caught
///
/// No test in unilang's suite asserted `.help` is absent from `list_commands_filtered`
/// output. The dream crate's smoke test caught the count mismatch (33 vs 32) but runs
/// in a separate crate, invisible during unilang-only development.
///
/// ## Fix Applied
///
/// `help.rs:241`: `.with_hidden_from_list( false )` → `.with_hidden_from_list( true )`.
/// Single-line change at the mandatory registration site — the ONLY effective place,
/// because `register_with_routine(.help)` always returns `CommandAlreadyExists`.
///
/// ## Prevention
///
/// All meta-commands whose purpose is to enumerate other commands must be hidden from
/// their own listings. Default `hidden_from_list` for such commands should be `true`.
/// This test catches regressions if the registration flag is accidentally reset.
///
/// ## Pitfall
///
/// A boolean flag defaulting to the wrong value is invisible at the registration site —
/// only observable in rendered output. The only effective fix point is the mandatory
/// registration in `register_mandatory_global_help_command()`; `register_with_routine`
/// for `.help` always fails silently (suppressed at `lib.rs:150`).
///
// test_kind: bug_reproducer(BUG-102)
#[ test ]
fn test_help_not_self_referential_bug_102()
{
  let registry = CommandRegistry::new();
  let help_gen = unilang::help::HelpGenerator::new( &registry );

  let listing = help_gen.list_commands_filtered( None );

  // The listing must NOT contain ".help" as a listed command entry.
  // .help is a meta-command that lists other commands — it must not list itself.
  // If this assertion fails, the hidden_from_list flag regressed to false.
  let self_referential_lines : Vec< &str > = listing
    .lines()
    .filter( |line| line.trim_start().starts_with( ".help" ) )
    .collect();

  assert!(
    self_referential_lines.is_empty(),
    "BUG-102 regression: .help appears in its own listing.\n\
     Self-referential lines:\n{}\n\
     Fix: set .with_hidden_from_list( true ) in src/registry/help.rs:241",
    self_referential_lines.join( "\n" )
  );

  // .help must still be registered (the fix hides it from listings, not removes it)
  assert!(
    registry.command( ".help" ).is_some(),
    "Over-fix: .help must remain registered even when hidden from listing"
  );

  println!( "✅ BUG-102: .help is not self-referential in its own listing" );
}

/// FT-8: `.help` command does not appear in its own listing (Pipeline-level).
///
/// Drives `.help` through the real `Pipeline::process_command` dispatch — parsing,
/// semantic analysis, and the `Interpreter`'s `.help` special case at `src/interpreter.rs:84-87`
/// — instead of calling `HelpGenerator::list_commands_filtered` directly. This exercises the
/// exact user-facing path FT-8 specifies and would catch a regression in the special-case
/// dispatch itself, not only in the `hidden_from_list` flag that `test_help_not_self_referential_bug_102`
/// above already guards at the unit level.
// test_kind: ft_spec(FT-8)  [feature/04_help_system]
#[ test ]
fn test_ft8_help_not_self_referential_via_pipeline()
{
  let mut registry = CommandRegistry::new();

  let greet_command = CommandDefinition::former()
    .name( ".greet" )
    .description( "Greet someone" )
    .output_schema( Kind::String )
    .end();

  registry.register_with_routine( &greet_command, Box::new( test_routine ) )
    .expect( "Registration must succeed" );

  let pipeline = Pipeline::new( registry );
  let result = pipeline.process_command( ".help", ExecutionContext::default() );

  assert!( result.success, "pipeline.process_command(\".help\") must succeed; error: {:?}", result.error );
  let content = &result.outputs[ 0 ].content;

  let self_referential_lines : Vec< &str > = content
    .lines()
    .filter( |line| line.trim_start().starts_with( ".help" ) )
    .collect();

  assert!(
    self_referential_lines.is_empty(),
    "FT-8 regression: .help appears in its own Pipeline-driven listing.\nSelf-referential lines:\n{}",
    self_referential_lines.join( "\n" )
  );

  assert!(
    content.contains( ".greet" ),
    "FT-8: other registered commands must remain visible in the listing; got: {content:?}"
  );

  println!( "✅ FT-8: .help is not self-referential when invoked through Pipeline" );
}