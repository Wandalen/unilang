//!
//! Tests for `ExecutionContext` and `CancellationToken`.
//!
//! Covers: `Default` produces an inert context; the deadline on both sides; cancellation
//! shared across clones (the sharing `Interpreter::run`'s per-command clone depends on) and
//! awaited through `cancelled()`; the interpreter refusing to start a command once cancelled
//! or past the deadline; surface exposure in resolution and in `.help`; typed extensions;
//! and output streamed through the sink.
//!
//! All tests use real implementations without mocking.

use std::future::Future;
use std::pin::pin;
use std::sync::{ Arc, Mutex };
use std::sync::atomic::{ AtomicUsize, Ordering };
use std::task::{ Context, Poll, Wake, Waker };
use std::time::{ Duration, Instant };
use unilang::data::{ CommandDefinition, ErrorCode, Kind, OutputData, SURFACE_CLI, SURFACE_MCP };
use unilang::interpreter::{ CancellationToken, ExecutionContext };
use unilang::pipeline::Pipeline;
use unilang::registry::CommandRegistry;

/// A default-constructed context has no trace id, deadline, token, surface or sink, and
/// reports neither exceeded nor cancelled.
#[ test ]
fn test_default_context_is_fully_inert()
{
  let context = ExecutionContext::default();

  assert_eq!( context.trace_id(), None );
  assert_eq!( context.deadline(), None );
  assert!( context.cancellation().is_none() );
  assert_eq!( context.surface(), None );
  assert!( !context.is_deadline_exceeded(), "No deadline set must never report exceeded" );
  assert!( !context.is_cancelled(), "No cancellation token set must never report cancelled" );
  assert!( context.check_interrupted().is_ok() );
  assert!( !context.emit( OutputData::new( "lost", "text" ) ), "without a sink, emit reports nobody received the chunk" );
}

/// `is_deadline_exceeded()` is false before the deadline and true after it.
#[ test ]
fn test_is_deadline_exceeded_reflects_actual_time()
{
  let context = ExecutionContext::new().with_deadline( Instant::now() + Duration::from_secs( 60 ) );
  assert!( !context.is_deadline_exceeded(), "A deadline 60s in the future must not be exceeded yet" );

  let context = context.with_deadline( Instant::now() - Duration::from_secs( 1 ) );
  assert!( context.is_deadline_exceeded(), "A deadline 1s in the past must be exceeded" );
  assert_eq!( context.check_interrupted().unwrap_err().code, ErrorCode::DeadlineExceeded );
}

/// A clone of the context shares the token: cancelling through the caller's handle after the
/// clone was taken is observed by the clone.
#[ test ]
fn test_cloned_context_observes_cancellation_after_clone()
{
  let token = CancellationToken::new();
  let original = ExecutionContext::new().with_cancellation( token.clone() );

  let cloned = original.clone();
  assert!( !cloned.is_cancelled(), "Must not be cancelled before cancel()" );

  token.cancel();

  assert!( cloned.is_cancelled(), "Clone must observe cancellation made through the caller's handle" );
  assert_eq!( cloned.check_interrupted().unwrap_err().code, ErrorCode::Cancelled );
}

/// `trace_id` is plain data that survives a clone unchanged.
#[ test ]
fn test_trace_id_survives_clone()
{
  let context = ExecutionContext::new().with_trace_id( "trace-abc123" );

  let cloned = context.clone();
  assert_eq!( cloned.trace_id(), Some( "trace-abc123" ) );
}

/// Counts wake-ups, so a test can see `cancel()` wake a pending `cancelled()` future.
struct CountingWaker( AtomicUsize );

impl Wake for CountingWaker
{
  fn wake( self : Arc< Self > )
  {
    self.0.fetch_add( 1, Ordering::SeqCst );
  }
}

/// `cancelled()` stays pending until `cancel()`, which wakes it; a future made after
/// cancellation is ready at once.
#[ test ]
fn test_cancelled_future_wakes_on_cancel()
{
  let token = CancellationToken::new();
  let counter = Arc::new( CountingWaker( AtomicUsize::new( 0 ) ) );
  let waker = Waker::from( counter.clone() );
  let mut poll_context = Context::from_waker( &waker );

  let mut cancelled = pin!( token.cancelled() );
  assert_eq!( cancelled.as_mut().poll( &mut poll_context ), Poll::Pending );
  assert_eq!( counter.0.load( Ordering::SeqCst ), 0 );

  token.clone().cancel();

  assert_eq!( counter.0.load( Ordering::SeqCst ), 1, "cancel() must wake the pending future" );
  assert_eq!( cancelled.as_mut().poll( &mut poll_context ), Poll::Ready( () ) );
  assert_eq!( pin!( token.cancelled() ).poll( &mut poll_context ), Poll::Ready( () ) );
}

/// A pending `cancelled()` future that is dropped takes its waker with it, so it isn't woken
/// by a later cancellation.
#[ test ]
fn test_dropped_cancelled_future_is_not_woken()
{
  let token = CancellationToken::new();
  let counter = Arc::new( CountingWaker( AtomicUsize::new( 0 ) ) );
  let waker = Waker::from( counter.clone() );
  {
    let mut cancelled = pin!( token.cancelled() );
    assert_eq!( cancelled.as_mut().poll( &mut Context::from_waker( &waker ) ), Poll::Pending );
  }

  token.cancel();

  assert_eq!( counter.0.load( Ordering::SeqCst ), 0 );
}

/// A registry with `.count` (exposed everywhere, counting its runs) and `.mcp_only`.
fn registry_with_counter( runs : Arc< AtomicUsize > ) -> CommandRegistry
{
  let count = CommandDefinition::former().name( ".count" ).description( "Counts runs" ).output_schema( Kind::String ).end();
  let mcp_only = CommandDefinition::former()
    .name( ".mcp_only" )
    .description( "Only for agents" )
    .output_schema( Kind::String )
    .surfaces( vec![ SURFACE_MCP.into() ] )
    .end();
  let mut registry = CommandRegistry::new();
  registry.register_with_routine( &count, Box::new( move | _, _ |
  {
    runs.fetch_add( 1, Ordering::SeqCst );
    Ok( OutputData::new( "counted", "text" ) )
  })).unwrap();
  registry.register_with_routine( &mcp_only, Box::new( | _, _ | Ok( OutputData::new( "agent work", "text" ) ) ) ).unwrap();
  registry
}

/// The interpreter refuses to start a command once the token is cancelled or the deadline has
/// passed, and the routine never runs.
#[ test ]
fn test_interpreter_does_not_start_interrupted_commands()
{
  let runs = Arc::new( AtomicUsize::new( 0 ) );
  let pipeline = Pipeline::new( registry_with_counter( runs.clone() ) );

  let token = CancellationToken::new();
  token.cancel();
  let cancelled = pipeline.process_command( ".count", ExecutionContext::new().with_cancellation( token ) );
  assert_eq!( cancelled.error_data.unwrap().code, ErrorCode::Cancelled );

  let late = ExecutionContext::new().with_deadline( Instant::now() - Duration::from_millis( 1 ) );
  assert_eq!( pipeline.process_command( ".count", late ).error_data.unwrap().code, ErrorCode::DeadlineExceeded );

  assert_eq!( runs.load( Ordering::SeqCst ), 0, "an interrupted command's routine must not run" );
  assert!( pipeline.process_command( ".count", ExecutionContext::new() ).success );
  assert_eq!( runs.load( Ordering::SeqCst ), 1 );
}

/// With a surface set, a command not exposed on it isn't found — before its arguments or help
/// are looked at — and `.help` doesn't list it; without a surface, every command is reachable.
#[ test ]
fn test_surface_limits_resolution_and_listing()
{
  let pipeline = Pipeline::new( registry_with_counter( Arc::new( AtomicUsize::new( 0 ) ) ) );
  let cli = || ExecutionContext::new().with_surface( SURFACE_CLI );

  assert_eq!( pipeline.process_command( ".mcp_only", cli() ).error_data.unwrap().code, ErrorCode::CommandNotFound );
  assert_eq!( pipeline.process_command( ".mcp_only ?", cli() ).error_data.unwrap().code, ErrorCode::CommandNotFound );
  assert_eq!( pipeline.process_command( ".mcp_only bogus::1", cli() ).error_data.unwrap().code, ErrorCode::CommandNotFound );
  assert!( pipeline.process_command( ".mcp_only", ExecutionContext::new().with_surface( SURFACE_MCP ) ).success );
  assert!( pipeline.process_command( ".mcp_only", ExecutionContext::new() ).success );

  let listing = pipeline.process_command( ".", cli() ).outputs[ 0 ].content.clone();
  assert!( listing.contains( ".count" ) && !listing.contains( ".mcp_only" ), "CLI listing: {listing}" );
  let help = pipeline.process_command( ".help", cli() ).outputs[ 0 ].content.clone();
  assert!( help.contains( ".count" ) && !help.contains( ".mcp_only" ), "CLI .help: {help}" );
  let full = pipeline.process_command( ".", ExecutionContext::new() ).outputs[ 0 ].content.clone();
  assert!( full.contains( ".mcp_only" ), "without a surface, every command is listed: {full}" );
}

/// A routine reads a typed extension and streams chunks through the sink before returning.
#[ test ]
fn test_routine_reads_extensions_and_streams_output()
{
  struct Greeting( &'static str );

  let stream = CommandDefinition::former().name( ".stream" ).description( "Streams" ).output_schema( Kind::String ).end();
  let mut registry = CommandRegistry::new();
  registry.register_with_routine( &stream, Box::new( | _, context |
  {
    let greeting = context.extension::< Greeting >().map_or( "none", | greeting | greeting.0 );
    for step in 1..=2
    {
      context.emit( OutputData::new( format!( "{greeting} {step}" ), "text" ) );
    }
    Ok( OutputData::new( "done", "text" ) )
  })).unwrap();
  let received = Arc::new( Mutex::new( Vec::new() ) );
  let sink = received.clone();
  let context = ExecutionContext::new()
    .with_extension( Greeting( "hello" ) )
    .with_output_sink( move | chunk : OutputData | sink.lock().unwrap().push( chunk.content ) );

  let result = Pipeline::new( registry ).process_command( ".stream", context );

  assert!( result.success );
  assert_eq!( result.outputs[ 0 ].content, "done" );
  assert_eq!( *received.lock().unwrap(), vec![ "hello 1".to_string(), "hello 2".to_string() ] );
}

/// A later extension of the same type replaces the earlier one; other types are unaffected.
#[ test ]
fn test_extensions_are_keyed_by_type()
{
  let context = ExecutionContext::new().with_extension( 1_u32 ).with_extension( "text" ).with_extension( 2_u32 );

  assert_eq!( context.extension::< u32 >(), Some( &2 ) );
  assert_eq!( context.extension::< &str >(), Some( &"text" ) );
  assert_eq!( context.extension::< u64 >(), None );
}
