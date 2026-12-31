//!
//! Pipeline integration tests for the `#[command]` macro.
//!
//! Verifies that commands defined with `#[unilang_meta::command]` can be
//! registered into a `CommandRegistry` and executed end-to-end through
//! the `Pipeline`, and that each command's output schema is the one its
//! return type's `CommandOutput` impl declares (invariant 008 IN-3 in unilang).
//!

use unilang::data::{ CommandOutput, Kind };
use unilang::pipeline::Pipeline;
use unilang::registry::CommandRegistry;
use unilang::interpreter::ExecutionContext;

// --- Test commands ---

#[ unilang_meta::command( name = ".greet", description = "Greet the user" ) ]
fn greet( name : String ) -> String
{
  format!( "Hello, {}!", name )
}

#[ unilang_meta::command( name = ".add", description = "Add two integers" ) ]
fn add( a : i64, b : i64 ) -> String
{
  format!( "{}", a + b )
}

#[ unilang_meta::command( name = ".total", description = "Add two integers, returned as a number" ) ]
fn total( a : i64, b : i64 ) -> i64
{
  a + b
}

/// How many files one target has.
#[ derive( unilang_meta::CommandOutput ) ]
struct Report
{
  /// Target name.
  name : String,
  /// Number of files.
  count : i64,
}

#[ unilang_meta::command( name = ".report", description = "Report one target" ) ]
fn report( name : String ) -> Report
{
  Report { name, count : 3 }
}

// --- Helpers ---

fn build_pipeline() -> Pipeline
{
  let mut registry = CommandRegistry::new();
  registry.register_with_routine( __unilang_register_greet(), Box::new( __unilang_wrapper_greet ) ).unwrap();
  registry.register_with_routine( __unilang_register_add(), Box::new( __unilang_wrapper_add ) ).unwrap();
  registry.register_with_routine( __unilang_register_total(), Box::new( __unilang_wrapper_total ) ).unwrap();
  registry.register_with_routine( __unilang_register_report(), Box::new( __unilang_wrapper_report ) ).unwrap();
  Pipeline::new( registry )
}

// --- Tests ---

#[ test ]
fn macro_command_executes_through_pipeline()
{
  let pipeline = build_pipeline();
  let result = pipeline.process_command( ".greet name::World", ExecutionContext::default() );
  assert!( result.success, "pipeline should succeed; error: {:?}", result.error );
  assert_eq!( result.outputs[ 0 ].content, "Hello, World!" );
}

#[ test ]
fn macro_command_with_integer_params()
{
  let pipeline = build_pipeline();
  let result = pipeline.process_command( ".add a::3 b::7", ExecutionContext::default() );
  assert!( result.success, "pipeline should succeed; error: {:?}", result.error );
  assert_eq!( result.outputs[ 0 ].content, "10" );
}

#[ test ]
fn macro_command_missing_required_arg()
{
  let pipeline = build_pipeline();
  let result = pipeline.process_command( ".greet", ExecutionContext::default() );
  assert!( !result.success, "pipeline should fail when required arg is missing" );
}

// --- output schema tests ---

/// IN-3: each definition's schema is exactly what its return type's impl declares.
#[ test ]
fn macro_schema_comes_from_the_return_type()
{
  assert_eq!( __unilang_register_greet().output_schema(), &< String as CommandOutput >::output_schema() );
  assert_eq!( __unilang_register_total().output_schema(), &< i64 as CommandOutput >::output_schema() );
  assert_eq!( __unilang_register_report().output_schema(), &< Report as CommandOutput >::output_schema() );

  assert_eq!( __unilang_register_total().output_schema().kind, Kind::Integer );
  let report = __unilang_register_report().output_schema();
  assert_eq!( report.kind, Kind::Object );
  let fields : Vec< ( &str, &Kind ) > = report.fields.iter().map( | f | ( f.name.as_str(), &f.kind ) ).collect();
  assert_eq!( fields, vec![ ( "name", &Kind::String ), ( "count", &Kind::Integer ) ] );
}

/// IN-3: each wrapper's output passes `check_output()` against its own definition's schema,
/// and a record comes back as a JSON object.
#[ test ]
fn macro_outputs_conform_to_their_schema()
{
  let pipeline = build_pipeline();
  let cases =
  [
    ( ".greet name::World", __unilang_register_greet() ),
    ( ".total a::2 b::3", __unilang_register_total() ),
    ( ".report name::app", __unilang_register_report() ),
  ];
  for ( input, definition ) in cases
  {
    let result = pipeline.process_command( input, ExecutionContext::default() );
    assert!( result.success, "{input} should succeed; error: {:?}", result.error );
    let output = &result.outputs[ 0 ];
    assert_eq!( definition.output_schema().check_output( output ), Ok( () ), "{input} output must match its schema" );
  }

  let result = pipeline.process_command( ".total a::2 b::3", ExecutionContext::default() );
  assert_eq!( ( result.outputs[ 0 ].content.as_str(), result.outputs[ 0 ].format.as_str() ), ( "5", "text" ) );
  let result = pipeline.process_command( ".report name::app", ExecutionContext::default() );
  assert_eq!( ( result.outputs[ 0 ].content.as_str(), result.outputs[ 0 ].format.as_str() ), ( r#"{"name":"app","count":3}"#, "json" ) );
}
