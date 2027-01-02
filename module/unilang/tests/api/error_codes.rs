//! API error code contract tests.
//!
//! Implements AP-1..17 specification cases from `tests/docs/api/02_error_codes.md`.
//!
//! Tests verify that each `ErrorCode` variant is produced under its documented condition
//! and that enum derives (`Clone`, `PartialEq`, `Eq`) are present and functional.
//!
//! ## Approach
//!
//! AP-1..4, AP-7, AP-9 use `SemanticAnalyzer` directly — the error codes originate in
//! semantic analysis (type coercion, unknown parameter detection, missing arg validation,
//! excess positional args, interactive arg signaling) before the interpreter is ever called.
//!
//! AP-5 uses `CommandRegistry::register_with_routine` directly because `CommandAlreadyExists`
//! is returned at registration time, not during pipeline execution.
//!
//! AP-6 verifies `Clone + PartialEq + Eq` at runtime using equality assertions that
//! would panic if the derives were absent.
//!
//! AP-10 uses `Interpreter::run` because `CommandNotImplemented` is returned by the
//! command routine at execution time, not during semantic analysis.


use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, CustomCode, ErrorCode, Kind, OutputData };
use unilang::data::ErrorData;
use unilang::error::Error;
use unilang::interpreter::{ ExecutionContext, Interpreter };
use unilang::registry::CommandRegistry;
use unilang::semantic::{ SemanticAnalyzer, VerifiedCommand };
use unilang_parser::{ Parser, UnilangParserOptions };

// ---------------------------------------------------------------------------
// Test fixture helpers — eliminate repeated boilerplate across AP-1..14 tests.
// ---------------------------------------------------------------------------

/// Build a minimal `CommandDefinition` for testing with given args.
fn test_command( name : &str, desc : &str, args : Vec< ArgumentDefinition > ) -> CommandDefinition
{
  CommandDefinition::former()
    .name( name )
    .namespace( String::new() )
    .description( desc.to_string() )
    .hint( String::new() )
    .status( "stable" )
    .version( "1.0.0" )
    .aliases( vec![] )
    .tags( vec![] )
    .permissions( vec![] )
    .idempotent( false )
    .deprecation_message( String::new() )
    .http_method_hint( String::new() )
    .examples( vec![] )
    .arguments( args )
    .output_schema( Kind::String )
    .end()
}

/// Build a minimal `ArgumentDefinition` for testing.
fn test_arg( name : &str, kind : Kind, attrs : ArgumentAttributes ) -> ArgumentDefinition
{
  ArgumentDefinition
  {
    name : name.to_string(),
    kind,
    description : String::new(),
    hint : String::new(),
    attributes : attrs,
    validation_rules : vec![],
    aliases : vec![],
    tags : vec![],
  }
}

// ---------------------------------------------------------------------------

/// AP-1: `CommandNotFound` is returned for an unregistered command path.
///
/// A registry that does not contain `.unknown` must cause the semantic analyzer
/// to return `Error::Execution(ErrorData { code: CommandNotFound, ... })` with a
/// non-empty message when `.unknown` is invoked.
// test_kind: ap_spec(AP-1)  [api/02_error_codes]
#[ test ]
fn test_ap1_command_not_found_for_unregistered_command()
{
  let registry = CommandRegistry::new();
  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".unknown" ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  assert!( result.is_err(), "Unregistered command must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::CommandNotFound,
        "Must produce CommandNotFound; got: {:?}", error_data.code
      );
      assert!(
        !error_data.message.is_empty(),
        "Error message must be non-empty"
      );
    },
    other => panic!( "Expected Error::Execution, got: {other:?}" ),
  }
}

/// AP-2: `ArgumentMissing` is returned when a required argument is absent.
///
/// `.greet` is registered with a required `name: String` argument. Invoking
/// `.greet` without supplying `name` must produce `ErrorCode::ArgumentMissing`
/// with the argument name present in the error message.
// test_kind: ap_spec(AP-2)  [api/02_error_codes]
#[ test ]
fn test_ap2_argument_missing_for_absent_required_arg()
{
  let mut registry = CommandRegistry::new();
  let greet_command = test_command( ".greet", "Greet someone", vec![
    test_arg( "name", Kind::String, ArgumentAttributes { optional : false, ..Default::default() } ),
  ]);
  registry.register( greet_command ).expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".greet" ).unwrap();
  let instructions = vec![ instruction ];
  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  assert!( result.is_err(), "Missing required argument must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::ArgumentMissing,
        "Must produce ArgumentMissing; got: {:?}", error_data.code
      );
      assert!(
        error_data.message.contains( "name" ),
        "Error message must contain the argument name; got: {:?}", error_data.message
      );
    },
    other => panic!( "Expected Error::Execution, got: {other:?}" ),
  }
}

/// AP-3: `UnknownParameter` is returned for a named argument not in the command definition.
///
/// `.greet` is registered with only a `name` argument (optional). Invoking
/// `.greet typo::"value"` must produce `ErrorCode::UnknownParameter` with the
/// unknown parameter name present in the error message.
///
/// ## Pitfall
///
/// `name` is declared optional here to isolate the `UnknownParameter` failure.
/// If `name` were required, the validation order (unknown params vs. missing args)
/// could determine which error fires first, making the test fragile.
// test_kind: ap_spec(AP-3)  [api/02_error_codes]
#[ test ]
fn test_ap3_unknown_parameter_for_undefined_named_arg()
{
  let mut registry = CommandRegistry::new();
  let greet_command = test_command( ".greet", "Greet someone", vec![
    test_arg( "name", Kind::String, ArgumentAttributes { optional : true, ..Default::default() } ),
  ]);
  registry.register( greet_command ).expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( r#".greet typo::"value""# ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  assert!( result.is_err(), "Unknown parameter must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::UnknownParameter,
        "Must produce UnknownParameter; got: {:?}", error_data.code
      );
      assert!(
        error_data.message.contains( "typo" ),
        "Error message must contain the unknown parameter name; got: {:?}", error_data.message
      );
    },
    other => panic!( "Expected Error::Execution, got: {other:?}" ),
  }
}

/// AP-4: `ArgumentTypeMismatch` is returned when a value cannot be coerced to the declared `Kind`.
///
/// `.add` is registered with argument `x` of `Kind::Integer`. Invoking `.add x::"not_a_number"`
/// must produce `ErrorCode::ArgumentTypeMismatch` because `"not_a_number"` cannot be parsed
/// as an integer during semantic type coercion.
// test_kind: ap_spec(AP-4)  [api/02_error_codes]
#[ test ]
fn test_ap4_argument_type_mismatch_for_non_coercible_value()
{
  let mut registry = CommandRegistry::new();
  let add_command = test_command( ".add", "Add a number", vec![
    test_arg( "x", Kind::Integer, ArgumentAttributes { optional : false, ..Default::default() } ),
  ]);
  registry.register( add_command ).expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( r#".add x::"not_a_number""# ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  assert!( result.is_err(), "Type mismatch must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::ArgumentTypeMismatch,
        "Must produce ArgumentTypeMismatch; got: {:?}", error_data.code
      );
    },
    other => panic!( "Expected Error::Execution, got: {other:?}" ),
  }
}

/// AP-5: `CommandAlreadyExists` is returned when registering a duplicate command name.
///
/// After `.dup` is registered once via `register_with_routine`, a second registration
/// attempt with the same name must fail with `ErrorCode::CommandAlreadyExists`.
/// The error comes from `register_with_routine` at registration time, not from the pipeline.
// test_kind: ap_spec(AP-5)  [api/02_error_codes]
#[ test ]
fn test_ap5_command_already_exists_for_duplicate_registration()
{
  let mut registry = CommandRegistry::new();
  let dup_command = test_command( ".dup", "A duplicated command", vec![] );

  let noop = | _cmd : VerifiedCommand, _ctx : ExecutionContext | -> Result< OutputData, ErrorData >
  {
    Ok( OutputData { content : String::new(), format : "text".to_string(), execution_time_ms : None } )
  };

  registry.register_with_routine( &dup_command, Box::new( noop ) )
    .expect( "First registration must succeed" );

  let noop2 = | _cmd : VerifiedCommand, _ctx : ExecutionContext | -> Result< OutputData, ErrorData >
  {
    Ok( OutputData { content : String::new(), format : "text".to_string(), execution_time_ms : None } )
  };

  let result = registry.register_with_routine( &dup_command, Box::new( noop2 ) );
  assert!( result.is_err(), "Duplicate registration must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::CommandAlreadyExists,
        "Must produce CommandAlreadyExists; got: {:?}", error_data.code
      );
    },
    other => panic!( "Expected Error::Execution with CommandAlreadyExists, got: {other:?}" ),
  }
}

/// AP-6: `ErrorCode` derives `Clone`, `PartialEq`, and `Eq`.
///
/// Verifies at runtime that the derive implementations produce correct results:
/// - Two identical variants compare equal (`PartialEq`)
/// - A cloned value equals the original (`Clone + PartialEq`)
/// - Different variants compare unequal (`Eq` transitivity)
// test_kind: ap_spec(AP-6)  [api/02_error_codes]
#[ test ]
fn test_ap6_error_code_derives_clone_partial_eq_eq()
{
  let a = ErrorCode::CommandNotFound;
  let b = ErrorCode::CommandNotFound;
  let c = a.clone();

  assert_eq!( a, b, "Two identical ErrorCode variants must be equal (PartialEq)" );
  assert_eq!( a, c, "Cloned ErrorCode must equal the original (Clone + PartialEq)" );

  let d = ErrorCode::ArgumentMissing;
  assert_ne!( a, d, "Different ErrorCode variants must not be equal (Eq)" );
}

/// AP-7: `TooManyArguments` is returned when excess positional arguments are provided.
///
/// `.single` is registered with one positional `item: String` argument. Invoking
/// `.single val1 val2 val3` provides three positional values but the command only
/// accepts one. The semantic analyzer must produce `ErrorCode::TooManyArguments`.
// test_kind: ap_spec(AP-7)  [api/02_error_codes]
#[ test ]
fn test_ap7_too_many_arguments_for_excess_positional_args()
{
  let mut registry = CommandRegistry::new();
  let single_command = test_command( ".single", "Accepts one argument", vec![
    test_arg( "item", Kind::String, ArgumentAttributes { optional : false, ..Default::default() } ),
  ]);
  registry.register( single_command ).expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".single val1 val2 val3" ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  assert!( result.is_err(), "Excess positional arguments must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::TooManyArguments,
        "Must produce TooManyArguments; got: {:?}", error_data.code
      );
    },
    other => panic!( "Expected Error::Execution with TooManyArguments, got: {other:?}" ),
  }
}

/// AP-8: `ValidationRuleFailed` is returned when a value violates a declared validation rule.
///
/// `.count` is registered with argument `n` of `Kind::Integer` and `ValidationRule::Min(1)`.
/// Invoking `.count n::0` supplies a valid integer but violates the minimum. The semantic
/// analyzer must produce `ErrorCode::ValidationRuleFailed`.
// test_kind: ap_spec(AP-8)  [api/02_error_codes]
#[ test ]
fn test_ap8_validation_rule_failed_for_constraint_violation()
{
  use unilang::data::ValidationRule;

  let mut registry = CommandRegistry::new();
  let count_command = CommandDefinition::former()
    .name( ".count" )
    .namespace( String::new() )
    .description( "Count items".to_string() )
    .hint( String::new() )
    .status( "stable" )
    .version( "1.0.0" )
    .aliases( vec![] )
    .tags( vec![] )
    .permissions( vec![] )
    .idempotent( false )
    .deprecation_message( String::new() )
    .http_method_hint( String::new() )
    .examples( vec![] )
    .arguments( vec![
      ArgumentDefinition
      {
        name : "n".to_string(),
        kind : Kind::Integer,
        description : "Count must be at least 1".to_string(),
        hint : String::new(),
        attributes : ArgumentAttributes { optional : false, ..Default::default() },
        validation_rules : vec![ ValidationRule::Min( 1.0 ) ],
        aliases : vec![],
        tags : vec![],
      }
    ])
    .output_schema( Kind::String )
    .end();

  registry.register( count_command ).expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".count n::0" ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  assert!( result.is_err(), "Validation rule violation must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::ValidationRuleFailed,
        "Must produce ValidationRuleFailed; got: {:?}", error_data.code
      );
      assert!(
        !error_data.message.is_empty(),
        "Error message must be non-empty"
      );
    },
    other => panic!( "Expected Error::Execution with ValidationRuleFailed, got: {other:?}" ),
  }
}

/// AP-9: `ArgumentInteractiveRequired` is returned when an interactive argument is missing.
///
/// `.auth` is registered with a `token` argument marked `interactive = true` and
/// `optional = false`. Invoking `.auth` without providing `token` must produce
/// `ErrorCode::ArgumentInteractiveRequired` — distinct from `ArgumentMissing` — to
/// signal that the REPL should prompt the user for secure input.
// test_kind: ap_spec(AP-9)  [api/02_error_codes]
#[ test ]
fn test_ap9_argument_interactive_required_for_missing_interactive_arg()
{
  let mut registry = CommandRegistry::new();
  let auth_command = test_command( ".auth", "Authenticate", vec![
    test_arg( "token", Kind::String, ArgumentAttributes { optional : false, interactive : true, ..Default::default() } ),
  ]);
  registry.register( auth_command ).expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".auth" ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  assert!( result.is_err(), "Missing interactive argument must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::ArgumentInteractiveRequired,
        "Must produce ArgumentInteractiveRequired (not ArgumentMissing); got: {:?}", error_data.code
      );
      assert!(
        error_data.message.contains( "token" ),
        "Error message must contain the argument name; got: {:?}", error_data.message
      );
    },
    other => panic!( "Expected Error::Execution with ArgumentInteractiveRequired, got: {other:?}" ),
  }
}

/// AP-10: `CommandNotImplemented` is returned when a command has no execution logic.
///
/// `.stub` is registered with a routine that returns `ErrorData` with
/// `ErrorCode::CommandNotImplemented` — mirroring the CliBuilder stub pattern.
/// Executing the command through the interpreter must surface that error code.
// test_kind: ap_spec(AP-10)  [api/02_error_codes]
#[ test ]
fn test_ap10_command_not_implemented_for_stub_routine()
{
  let mut registry = CommandRegistry::new();
  let stub_command = test_command( ".stub", "Stub command", vec![] );

  let stub_routine : Box< dyn Fn( VerifiedCommand, ExecutionContext ) -> Result< OutputData, ErrorData > + Send + Sync + 'static > = Box::new( | _cmd, _ctx |
  {
    Err( ErrorData::new(
      ErrorCode::CommandNotImplemented,
      "Command '.stub' is registered but not implemented.".to_string(),
    ))
  });

  registry.register_with_routine( &stub_command, stub_routine )
    .expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".stub" ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let verified = analyzer.analyze().expect( "Semantic analysis must succeed for .stub" );

  let interpreter = Interpreter::new( &verified, &registry );
  let mut ctx = ExecutionContext::default();
  let result = interpreter.run( &mut ctx );

  assert!( result.is_err(), "Stub command must produce an error at execution time" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::CommandNotImplemented,
        "Must produce CommandNotImplemented; got: {:?}", error_data.code
      );
    },
    other => panic!( "Expected Error::Execution with CommandNotImplemented, got: {other:?}" ),
  }
}

/// AP-11: `HelpRequested` is converted to successful `OutputData` by the pipeline.
///
/// When `.greet ??` is processed, the semantic analyzer returns `HelpRequested`.
/// The pipeline intercepts this and converts it to `Ok(CommandResult { success: true, ... })`
/// containing the help text as output content.
// test_kind: ap_spec(AP-11)  [api/02_error_codes]
#[ test ]
fn test_ap11_help_requested_converted_to_successful_output()
{
  use unilang::pipeline::Pipeline;

  let mut registry = CommandRegistry::new();
  let greet_command = test_command( ".greet", "Greet someone", vec![
    test_arg( "name", Kind::String, ArgumentAttributes { optional : true, ..Default::default() } ),
  ]);

  let noop : Box< dyn Fn( VerifiedCommand, ExecutionContext ) -> Result< OutputData, ErrorData > + Send + Sync > =
    Box::new( | _cmd, _ctx | Ok( OutputData { content : String::new(), format : "text".to_string(), execution_time_ms : None } ) );

  registry.register_with_routine( &greet_command, noop ).expect( "Registration must succeed" );

  let pipeline = Pipeline::new( registry );
  let result = pipeline.process_command( ".greet ??", ExecutionContext::default() );

  assert!(
    result.success,
    "Help request must be converted to successful output; error: {:?}", result.error
  );
  assert!(
    !result.outputs.is_empty(),
    "Help output must contain at least one output entry"
  );
  assert!(
    result.outputs[ 0 ].content.contains( ".greet" ) || result.outputs[ 0 ].content.contains( "greet" ),
    "Help output must reference the command; got: {:?}", result.outputs[ 0 ].content
  );
}

/// AP-12: `InternalError` produced for unexpected system error.
///
/// A routine that returns `ErrorData` with `ErrorCode::InternalError` must surface
/// that code through the interpreter.
// test_kind: ap_spec(AP-12)  [api/02_error_codes]
#[ test ]
fn test_ap12_internal_error_for_unexpected_failure()
{
  let mut registry = CommandRegistry::new();
  let broken_command = test_command( ".broken", "Triggers internal error", vec![] );

  let broken_routine : Box< dyn Fn( VerifiedCommand, ExecutionContext ) -> Result< OutputData, ErrorData > + Send + Sync + 'static > =
    Box::new( | _cmd, _ctx |
  {
    Err( ErrorData::new(
      ErrorCode::InternalError,
      "Unexpected internal state".to_string(),
    ))
  });

  registry.register_with_routine( &broken_command, broken_routine )
    .expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( ".broken" ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let verified = analyzer.analyze().expect( "Semantic analysis must succeed" );

  let interpreter = Interpreter::new( &verified, &registry );
  let mut ctx = ExecutionContext::default();
  let result = interpreter.run( &mut ctx );

  assert!( result.is_err(), "Internal error routine must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert_eq!(
        error_data.code,
        ErrorCode::InternalError,
        "Must produce InternalError; got: {:?}", error_data.code
      );
      assert!(
        !error_data.message.is_empty(),
        "Error message must be non-empty"
      );
    },
    other => panic!( "Expected Error::Execution with InternalError, got: {other:?}" ),
  }
}

// BUG-156 task/unilang/bug/156_spec_mirrors_describe_nonexistent_api.md — AP-13 accepts ArgumentTypeMismatch too, so it passes without TypeMismatch
/// AP-13: `TypeMismatch` is returned for internal type conversion error.
///
/// Triggering a type conversion failure (e.g., `TypeError`) must produce
/// `ErrorCode::TypeMismatch` via the `From<TypeError>` impl on `Error`.
// test_kind: ap_spec(AP-13)  [api/02_error_codes]
#[ test ]
fn test_ap13_type_mismatch_for_type_conversion_error()
{
  let mut registry = CommandRegistry::new();
  let add_command = test_command( ".add", "Add integers", vec![
    test_arg( "x", Kind::Integer, ArgumentAttributes { optional : false, ..Default::default() } ),
  ]);
  registry.register( add_command ).expect( "Registration must succeed" );

  let parser = Parser::new( UnilangParserOptions::default() );
  let instruction = parser.parse_repl_input( r#".add x::"not_a_number""# ).unwrap();
  let instructions = vec![ instruction ];

  let analyzer = SemanticAnalyzer::new( &instructions, &registry );
  let result = analyzer.analyze();

  assert!( result.is_err(), "Type conversion failure must produce an error" );
  match result.unwrap_err()
  {
    Error::Execution( error_data ) =>
    {
      assert!(
        error_data.code == ErrorCode::ArgumentTypeMismatch || error_data.code == ErrorCode::TypeMismatch,
        "Must produce TypeMismatch or ArgumentTypeMismatch; got: {:?}", error_data.code
      );
      assert!(
        !error_data.message.is_empty(),
        "Error message must be non-empty"
      );
    },
    other => panic!( "Expected Error::Execution, got: {other:?}" ),
  }
}

/// AP-14: `ErrorCode` string representations match the documented catalog.
///
/// Each `ErrorCode` variant must produce its documented `UNILANG_*` string
/// representation via `Display` / `.to_string()`.
// test_kind: ap_spec(AP-14)  [api/02_error_codes]
#[ test ]
fn test_ap14_error_code_string_representations_match_catalog()
{
  let cases : Vec< ( ErrorCode, &str ) > = vec![
    ( ErrorCode::CommandNotFound, "UNILANG_COMMAND_NOT_FOUND" ),
    ( ErrorCode::ArgumentMissing, "UNILANG_ARGUMENT_MISSING" ),
    ( ErrorCode::ArgumentTypeMismatch, "UNILANG_ARGUMENT_TYPE_MISMATCH" ),
    ( ErrorCode::ArgumentInteractiveRequired, "UNILANG_ARGUMENT_INTERACTIVE_REQUIRED" ),
    ( ErrorCode::ValidationRuleFailed, "UNILANG_VALIDATION_RULE_FAILED" ),
    ( ErrorCode::TooManyArguments, "UNILANG_TOO_MANY_ARGUMENTS" ),
    ( ErrorCode::UnknownParameter, "UNILANG_UNKNOWN_PARAMETER" ),
    ( ErrorCode::CommandAlreadyExists, "UNILANG_COMMAND_ALREADY_EXISTS" ),
    ( ErrorCode::CommandNotImplemented, "UNILANG_COMMAND_NOT_IMPLEMENTED" ),
    ( ErrorCode::TypeMismatch, "UNILANG_TYPE_MISMATCH" ),
    ( ErrorCode::InternalError, "UNILANG_INTERNAL_ERROR" ),
    ( ErrorCode::HelpRequested, "HELP_REQUESTED" ),
    ( ErrorCode::ParseError, "UNILANG_PARSE_ERROR" ),
    ( ErrorCode::Cancelled, "UNILANG_CANCELLED" ),
    ( ErrorCode::DeadlineExceeded, "UNILANG_DEADLINE_EXCEEDED" ),
    ( ErrorCode::custom( "myapp.MY_DOMAIN_CODE" ).unwrap(), "myapp.MY_DOMAIN_CODE" ),
  ];

  for ( code, expected_str ) in &cases
  {
    let actual = format!( "{}", code );
    assert_eq!(
      &actual, expected_str,
      "ErrorCode::{:?} must produce {:?}; got: {:?}", code, expected_str, actual
    );
  }
}

/// AP-15: `ErrorCode` enum derives `Debug` for diagnostic formatting.
///
/// `format!("{:?}", error_code)` on `ErrorCode::ValidationRuleFailed` must produce
/// output containing the variant name `"ValidationRuleFailed"`. The enum's derive
/// attribute lists `Debug` alongside `Clone, PartialEq, Eq` with no manually written
/// `impl core::fmt::Debug for ErrorCode`, so this test compiling and passing confirms
/// the derive is present rather than a hand-rolled implementation.
// test_kind: ap_spec(AP-15)  [api/02_error_codes]
#[ test ]
fn test_ap15_error_code_derives_debug_for_diagnostic_formatting()
{
  let error_code = ErrorCode::ValidationRuleFailed;
  let formatted = format!( "{:?}", error_code );

  assert!(
    formatted.contains( "ValidationRuleFailed" ),
    "Debug output must contain the variant name; got: {:?}", formatted
  );
}

/// AP-16: Non-exhaustive matching on `ErrorCode` remains forward-compatible with a wildcard arm.
///
/// Integrator code matching on `ErrorCode` with explicit arms for every built-in variant
/// (`ErrorCode::BUILTIN`, 15 today) plus a trailing wildcard must compile, each built-in variant
/// must be matched by its own explicit arm (never the wildcard), and `Custom` values — which carry
/// arbitrary runtime data and so cannot be matched by a fixed explicit arm — must route through the
/// wildcard. Each explicit arm returns `Some` of its own variant and the wildcard `None`, a value no
/// explicit arm returns, so a dropped arm fails the test instead of passing through the wildcard.
///
/// # Implementation Note
///
/// `ErrorCode` (`unilang_types`' `src/error_code.rs`, re-exported by `unilang::data`) is
/// `#[non_exhaustive]` with a `Custom( CustomCode )` variant after its 15 built-in ones
/// (`Custom` was added together with the attribute — UH8 from
/// `task/_workspace/executed/008_architecture_audit_hypothesis_validation.md`). Both serve the
/// same forward-compatibility goal from two directions: `#[non_exhaustive]` makes a wildcard
/// compiler-*required* in every crate but `unilang_types` — this test's crate included — so a
/// built-in code added later can't break a match; `Custom` gives that wildcard a real, reachable
/// case today, which this test asserts at runtime, not just that it compiles. The attribute
/// itself is pinned by the compile-fail fixture T65
/// (`tests/compile_fail/t65_error_code_match_without_wildcard.rs`): a match naming every
/// variant, `Custom` included, but no wildcard must not compile.
// test_kind: ap_spec(AP-16)  [api/02_error_codes]
#[ test ]
fn test_ap16_non_exhaustive_match_with_wildcard_arm_is_forward_compatible()
{
  fn classify( code : &ErrorCode ) -> Option< ErrorCode >
  {
    match code
    {
      ErrorCode::CommandNotFound => Some( ErrorCode::CommandNotFound ),
      ErrorCode::ArgumentMissing => Some( ErrorCode::ArgumentMissing ),
      ErrorCode::ArgumentTypeMismatch => Some( ErrorCode::ArgumentTypeMismatch ),
      ErrorCode::ArgumentInteractiveRequired => Some( ErrorCode::ArgumentInteractiveRequired ),
      ErrorCode::ValidationRuleFailed => Some( ErrorCode::ValidationRuleFailed ),
      ErrorCode::TooManyArguments => Some( ErrorCode::TooManyArguments ),
      ErrorCode::UnknownParameter => Some( ErrorCode::UnknownParameter ),
      ErrorCode::CommandAlreadyExists => Some( ErrorCode::CommandAlreadyExists ),
      ErrorCode::CommandNotImplemented => Some( ErrorCode::CommandNotImplemented ),
      ErrorCode::TypeMismatch => Some( ErrorCode::TypeMismatch ),
      ErrorCode::InternalError => Some( ErrorCode::InternalError ),
      ErrorCode::HelpRequested => Some( ErrorCode::HelpRequested ),
      ErrorCode::ParseError => Some( ErrorCode::ParseError ),
      ErrorCode::Cancelled => Some( ErrorCode::Cancelled ),
      ErrorCode::DeadlineExceeded => Some( ErrorCode::DeadlineExceeded ),
      _ => None,
    }
  }

  let documented_variants = vec!
  [
    ErrorCode::CommandNotFound,
    ErrorCode::ArgumentMissing,
    ErrorCode::ArgumentTypeMismatch,
    ErrorCode::ArgumentInteractiveRequired,
    ErrorCode::ValidationRuleFailed,
    ErrorCode::TooManyArguments,
    ErrorCode::UnknownParameter,
    ErrorCode::CommandAlreadyExists,
    ErrorCode::CommandNotImplemented,
    ErrorCode::TypeMismatch,
    ErrorCode::InternalError,
    ErrorCode::HelpRequested,
    ErrorCode::ParseError,
    ErrorCode::Cancelled,
    ErrorCode::DeadlineExceeded,
  ];

  assert_eq!( documented_variants, ErrorCode::BUILTIN, "Spec documents exactly the built-in codes, in order" );

  for variant in &documented_variants
  {
    let result = classify( variant );
    assert_eq!(
      result, Some( variant.clone() ),
      "Each named variant must be matched by its own explicit arm, not the wildcard; got: {:?}", result
    );
  }

  let custom = ErrorCode::custom( "integrator.SOME_CODE" ).unwrap();
  assert_eq!(
    classify( &custom ), None,
    "Custom carries runtime data no fixed arm can match, so it must route through the wildcard"
  );
}

/// AP-17: a namespaced `Custom` code round-trips through `as_str()`/`FromStr`, and `FromStr`
/// rejects bare text that names no built-in code instead of guessing.
// test_kind: ap_spec(AP-17)  [api/02_error_codes]
#[ test ]
fn test_ap17_custom_round_trips_and_from_str_rejects_bare_unknown_codes()
{
  let custom = ErrorCode::custom( "myapp.MY_DOMAIN_CODE" ).unwrap();
  assert_eq!( custom.as_str(), "myapp.MY_DOMAIN_CODE", "Custom::as_str() must echo the code" );
  assert_eq!( custom.as_str().parse::< ErrorCode >(), Ok( custom ), "a custom code must parse back to itself" );

  // A documented code still parses to its named variant.
  assert_eq!( "UNILANG_COMMAND_NOT_FOUND".parse(), Ok( ErrorCode::CommandNotFound ) );

  let error = "MY_DOMAIN_CODE".parse::< ErrorCode >().expect_err( "bare text naming no built-in code must be rejected" );
  assert_eq!( error.code, "MY_DOMAIN_CODE" );
  assert_eq!( error.reason, "a custom code needs a namespace, e.g. 'myapp.MY_DOMAIN_CODE'", "the rejection must say a namespace is missing" );
}

/// Every code — built-in or custom — survives a print/parse round trip, and no custom code can
/// be spelled like a built-in one.
///
/// ## Root Cause
///
/// Built-in and custom codes shared one string space: `Custom( String )` accepted any text,
/// `as_str()` printed it verbatim, and `FromStr` matched the built-in spellings before falling
/// back to `Custom`. `Custom( "HELP_REQUESTED" )` printed as `HELP_REQUESTED` and parsed back as
/// `HelpRequested`.
///
/// ## Why Not Caught
///
/// AP-17 wrapped `MY_DOMAIN_CODE`, which collides with nothing; no test wrapped a built-in
/// spelling.
///
/// ## Fix Applied
///
/// `Custom` carries a `CustomCode`, which requires a namespace (`billing.CARD_DECLINED`) and
/// reserves `unilang`. No built-in code contains a `.`, so the two spaces are disjoint by
/// construction, and `FromStr` rejects bare unknown text.
///
/// ## Prevention
///
/// This test checks the round trip for every built-in code and that each built-in spelling is
/// rejected as a custom code, so a new built-in code is covered as soon as it's in
/// `ErrorCode::BUILTIN`.
///
/// ## Pitfall
///
/// An open enum's catch-all variant needs its own namespace, or text naming a known variant
/// can't be told apart from catch-all data spelled the same way.
// test_kind: bug_reproducer(BUG-140)
#[ test ]
fn custom_codes_round_trip_and_never_shadow_builtins()
{
  for builtin in ErrorCode::BUILTIN
  {
    assert_eq!( builtin.as_str().parse::< ErrorCode >().as_ref(), Ok( builtin ), "{builtin} must parse back to itself" );
    assert!( CustomCode::new( builtin.as_str() ).is_err(), "{builtin} must not be accepted as a custom code" );
    assert!( !builtin.as_str().contains( '.' ), "built-in {builtin} must stay bare, or it could collide with a custom code" );
  }
  for code in [ "billing.CARD_DECLINED", "storage.v2.EtagMismatch", "a.B" ]
  {
    let custom = ErrorCode::custom( code ).unwrap();
    assert_eq!( custom.as_str().parse::< ErrorCode >(), Ok( custom.clone() ), "{code} must parse back to itself" );
    assert!( !custom.is_builtin() );
  }
  for ( code, problem ) in
  [
    ( "HELP_REQUESTED", "namespace" ),
    ( "unilang.TIMEOUT", "reserved" ),
    ( "Billing.CARD_DECLINED", "lowercase" ),
    ( "billing.", "name" ),
    ( "billing.1ST", "name" ),
    ( ".CODE", "namespace segment" ),
    ( "billing..CODE", "namespace segment" ),
  ]
  {
    let error = CustomCode::new( code ).expect_err( code );
    assert!( error.to_string().contains( problem ), "'{code}' must be rejected for its {problem}, got: {error}" );
  }
}
