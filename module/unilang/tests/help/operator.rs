//! Tests for the `??` help token functionality
//!
//! This module tests that an unquoted positional `??` shows command help
//! instead of generating missing argument or validation errors.

/// FT-3 / FT-4: positional `??` produces help output, not errors.
// test_kind: ft_spec(FT-3, FT-4)  [feature/04_help_system]
#[test]
fn test_help_operator_shows_help_not_error()
{
  use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Kind };
  use unilang::registry::CommandRegistry;
  use unilang::semantic::SemanticAnalyzer;
  use unilang_parser::{ Parser, UnilangParserOptions };

  // Create a command with required arguments
  let mut registry = CommandRegistry::new();
  registry.register( CommandDefinition::former()
    .name( ".run_file" )
    .description( "Run prompts from a file" )
    .hint( "Load and execute prompts" )
    .arguments( vec![
      ArgumentDefinition
      {
        name : "file".to_string(),
        description : "Path to the file containing prompts".to_string(),
        kind : Kind::File,
        attributes : ArgumentAttributes
        {
          optional : false, // Required argument
          ..Default::default()
        },
        validation_rules : vec![],
        hint : "File path".to_string(),
        aliases : vec![],
        tags : vec![],
      }
    ])
    .output_schema( Kind::String )
    .end()
  ).expect( "Registration should succeed" );

  // Parse command with help token
  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".run_file ??" ).unwrap();

  // Verify the help token arrived as an unquoted positional argument
  assert!(
    instruction.positional_arguments.iter().any( | arg | arg.value == "??" && !arg.was_quoted ),
    "Help token should be an unquoted positional argument"
  );

  // Run semantic analysis
  let instructions = vec![instruction];
  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  // Should return a HELP_REQUESTED error, not MISSING_ARGUMENT
  assert!( result.is_err(), "Should return an error for help" );

  let error = result.unwrap_err();
  match error
  {
    unilang::error::Error::Execution( error_data ) =>
    {
      assert_eq!( error_data.code.as_str(), "HELP_REQUESTED", "Should return HELP_REQUESTED error code" );
      assert!( error_data.message.contains( "run_file" ), "Help should mention the command name" );
      assert!( error_data.message.contains( "file" ), "Help should mention the argument" );
      assert!( !error_data.message.contains( "missing" ), "Should not complain about missing arguments" );
    },
    _ => panic!( "Expected execution error with HELP_REQUESTED" ),
  }
}

#[test]
fn test_help_operator_with_multiple_required_args()
{
  use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Kind };
  use unilang::registry::CommandRegistry;
  use unilang::semantic::SemanticAnalyzer;
  use unilang_parser::{ Parser, UnilangParserOptions };

  // Create a command with multiple required arguments
  let mut registry = CommandRegistry::new();
  registry.register( CommandDefinition::former()
    .name( ".copy" )
    .namespace( ".files" )
    .description( "Copy a file" )
    .hint( "Copy files" )
    .arguments( vec![
      ArgumentDefinition
      {
        name : "source".to_string(),
        description : "Source file path".to_string(),
        kind : Kind::File,
        attributes : ArgumentAttributes
        {
          optional : false,
          ..Default::default()
        },
        validation_rules : vec![],
        hint : "Source".to_string(),
        aliases : vec![ "src".to_string() ],
        tags : vec![],
      },
      ArgumentDefinition
      {
        name : "destination".to_string(),
        description : "Destination file path".to_string(),
        kind : Kind::Path,
        attributes : ArgumentAttributes
        {
          optional : false,
          ..Default::default()
        },
        validation_rules : vec![],
        hint : "Destination".to_string(),
        aliases : vec![ "dst".to_string() ],
        tags : vec![],
      }
    ])
    .output_schema( Kind::String )
    .end()
  ).expect( "Registration should succeed" );

  // Parse command with help token
  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".files.copy ??" ).unwrap();

  // Run semantic analysis
  let instructions = vec![instruction];
  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  // Should return help, not complain about missing arguments
  assert!( result.is_err() );

  let error = result.unwrap_err();
  match error
  {
    unilang::error::Error::Execution( error_data ) =>
    {
      assert_eq!( error_data.code.as_str(), "HELP_REQUESTED" );
      assert!( error_data.message.contains( "source" ) );
      assert!( error_data.message.contains( "destination" ) );
    },
    _ => panic!( "Expected execution error with HELP_REQUESTED" ),
  }
}

#[test]
fn test_help_operator_takes_precedence_over_validation()
{
  use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Kind, ValidationRule };
  use unilang::registry::CommandRegistry;
  use unilang::semantic::SemanticAnalyzer;
  use unilang_parser::{ Parser, UnilangParserOptions };

  // Create a command with validation rules
  let mut registry = CommandRegistry::new();
  registry.register( CommandDefinition::former()
    .name( ".set_port" )
    .description( "Set server port" )
    .hint( "Configure port" )
    .arguments( vec![
      ArgumentDefinition
      {
        name : "port".to_string(),
        description : "Port number".to_string(),
        kind : Kind::Integer,
        attributes : ArgumentAttributes
        {
          optional : false,
          ..Default::default()
        },
        validation_rules : vec![
          ValidationRule::Min( 1.0 ),
          ValidationRule::Max( 65535.0 ),
        ],
        hint : "1-65535".to_string(),
        aliases : vec![],
        tags : vec![],
      }
    ])
    .output_schema( Kind::String )
    .end()
  ).expect( "Registration should succeed" );

  // Parse command with help - no arguments provided
  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".set_port ??" ).unwrap();

  let instructions = vec![instruction];
  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  // Should show help, not validation errors
  assert!( result.is_err() );

  let error = result.unwrap_err();
  match error
  {
    unilang::error::Error::Execution( error_data ) =>
    {
      assert_eq!( error_data.code.as_str(), "HELP_REQUESTED" );
      assert!( error_data.message.contains( "port" ), "Should mention the argument name in help" );
    },
    _ => panic!( "Expected HELP_REQUESTED error" ),
  }
}

#[test]
fn test_normal_command_without_help_operator_still_validates()
{
  use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Kind };
  use unilang::registry::CommandRegistry;
  use unilang::semantic::SemanticAnalyzer;
  use unilang_parser::{ Parser, UnilangParserOptions };

  // Same command as first test
  let mut registry = CommandRegistry::new();
  registry.register( CommandDefinition::former()
    .name( ".run_file" )
    .description( "Run prompts from a file" )
    .hint( "Load and execute prompts" )
    .arguments( vec![
      ArgumentDefinition
      {
        name : "file".to_string(),
        description : "Path to the file containing prompts".to_string(),
        kind : Kind::File,
        attributes : ArgumentAttributes
        {
          optional : false,
          ..Default::default()
        },
        validation_rules : vec![],
        hint : "File path".to_string(),
        aliases : vec![],
        tags : vec![],
      }
    ])
    .output_schema( Kind::String )
    .end()
  ).expect( "Registration should succeed" );

  // Parse command WITHOUT help token
  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".run_file" ).unwrap();

  assert!( instruction.positional_arguments.is_empty(), "No positional arguments expected" );

  // Run semantic analysis
  let instructions = vec![instruction];
  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  // Should fail with missing argument error
  assert!( result.is_err() );

  let error = result.unwrap_err();
  match error
  {
    unilang::error::Error::Execution( error_data ) =>
    {
      assert_eq!( error_data.code.as_str(), "UNILANG_ARGUMENT_MISSING", "Should return missing argument error" );
      assert!( error_data.message.contains( "file" ), "Should mention the missing argument" );
    },
    _ => panic!( "Expected missing argument error" ),
  }
}
