//! Running a JSON call from async code on tokio: for this crate, and any HTTP adapter.

use std::sync::Arc;
use serde_json::{ Map, Value };
use unilang::data::{ ErrorCode, ErrorData };
use unilang::interpreter::ExecutionContext;
use unilang::pipeline::{ CommandResult, Pipeline };

/// Runs a JSON call (`Pipeline::process_json_command`) on the current tokio runtime without
/// stalling it: a command with an async routine runs as a task, any other on the blocking
/// pool. The call is spawned rather than run in place, so it finishes even if the returned
/// future is dropped — a client hanging up doesn't cut a half-done command short. A call that
/// doesn't finish, because the runtime is shutting down, is an `InternalError` result.
///
/// # Panics
///
/// Outside a tokio runtime.
///
/// # Examples
///
/// ```rust
/// use std::sync::Arc;
/// use unilang::data::{ CommandDefinition, Kind };
/// use unilang::interpreter::ExecutionContext;
/// use unilang::pipeline::Pipeline;
/// use unilang::registry::CommandRegistry;
///
/// let mut registry = CommandRegistry::new();
/// let tick = CommandDefinition::former().name( ".tick" ).description( "Ticks" ).output_schema( Kind::String ).end();
/// registry.register_typed( &tick, | _, _ | Ok( "tock" ) ).unwrap();
/// let pipeline = Arc::new( Pipeline::new( registry ) );
///
/// let result = tokio::runtime::Runtime::new().unwrap().block_on(
///   unilang_http::run_json_call( pipeline, ".tick".to_string(), serde_json::Map::new(), ExecutionContext::default() ) );
/// assert_eq!( result.outputs[ 0 ].content, "tock" );
/// ```
pub async fn run_json_call( pipeline : Arc< Pipeline >, command : String, arguments : Map< String, Value >, context : ExecutionContext ) -> CommandResult
{
  let name = command.clone();
  let task = if pipeline.registry().async_routine( &command ).is_some()
  {
    tokio::spawn( async move { pipeline.process_json_command_async( &command, &arguments, context ).await } )
  }
  else
  {
    tokio::task::spawn_blocking( move || pipeline.process_json_command( &command, &arguments, context ) )
  };
  task.await.unwrap_or_else( | failure |
  {
    let message = format!( "Internal Error: the call didn't finish: {failure}" );
    CommandResult::failed( name, message.clone(), ErrorData::new( ErrorCode::InternalError, message ) )
  })
}
