//!
//! Pipeline integration tests for the `#[command]` macro.
//!
//! Verifies that commands defined with `#[unilang_meta::command]` can be
//! registered into a `CommandRegistry` and executed end-to-end through
//! the `Pipeline`.
//!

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

// A custom wrapper type: implements `Into<String>` by hand (so the macro's generated
// wrapper, which needs `impl Into<String>` for `OutputData::new`, still compiles) but is
// not one of `type_to_kind_and_inner`'s recognized scalar type names — exercises the
// "anything else leaves output_schema unset" fallback path for return-type inference.
struct Wrapped( String );
impl From< Wrapped > for String
{
  fn from( w : Wrapped ) -> String { w.0 }
}

#[ unilang_meta::command( name = ".wrapped", description = "Returns a custom wrapper type" ) ]
fn wrapped() -> Wrapped
{
  Wrapped( "wrapped value".to_string() )
}

// --- Helpers ---

fn build_pipeline() -> Pipeline
{
  let mut registry = CommandRegistry::new();
  registry.register_with_routine( __unilang_register_greet(), Box::new( __unilang_wrapper_greet ) ).unwrap();
  registry.register_with_routine( __unilang_register_add(), Box::new( __unilang_wrapper_add ) ).unwrap();
  registry.register_with_routine( __unilang_register_wrapped(), Box::new( __unilang_wrapper_wrapped ) ).unwrap();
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

// --- output_schema inference tests ---

#[ test ]
fn macro_infers_output_schema_for_supported_scalar_return_type()
{
  use unilang::data::Kind;

  let schema = __unilang_register_greet().output_schema().expect( "String return type should infer an output_schema" );
  assert!( matches!( schema.kind, Kind::String ) );
}

#[ test ]
fn macro_leaves_output_schema_none_for_unrecognized_return_type()
{
  assert!(
    __unilang_register_wrapped().output_schema().is_none(),
    "a return type outside type_to_kind_and_inner's supported list should leave output_schema unset"
  );
}
