//!
//! Tests for async routines (feature `async`).
//!
//! An async routine registered once runs from `process_command_async` on any executor — here
//! a hand-rolled one, since unilang depends on none — and from the sync entry points, which
//! block on it. Covers: cancellation dropping a waiting routine's future, the deadline on
//! both paths, panics, streaming and extensions, the future being `Send`, and registration.
//!
//! All tests use real implementations without mocking.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{ AtomicBool, Ordering };
use std::sync::{ mpsc, Arc, Mutex };
use std::task::{ Context, Poll, Wake, Waker };
use std::thread;
use std::time::{ Duration, Instant };
use unilang::data::{ CommandDefinition, ErrorCode, ErrorData, Kind, OutputData };
use unilang::interpreter::{ CancellationToken, ExecutionContext };
use unilang::pipeline::{ CommandResult, Pipeline };
use unilang::registry::{ AsyncCommandRoutine, CommandRegistry };

/// The test's own executor: polls on this thread, parking while the future waits.
fn block_on< F : Future >( future : F ) -> F::Output
{
  struct Unpark( thread::Thread );
  impl Wake for Unpark
  {
    fn wake( self : Arc< Self > )
    {
      self.0.unpark();
    }
  }
  let waker = Waker::from( Arc::new( Unpark( thread::current() ) ) );
  let mut future = std::pin::pin!( future );
  loop
  {
    match future.as_mut().poll( &mut Context::from_waker( &waker ) )
    {
      Poll::Ready( output ) => return output,
      Poll::Pending => thread::park(),
    }
  }
}

/// A future that is pending until `open()` is called from anywhere.
#[ derive( Clone, Default ) ]
struct Gate
{
  state : Arc< ( AtomicBool, Mutex< Option< Waker > > ) >,
}

impl Gate
{
  fn open( &self )
  {
    self.state.0.store( true, Ordering::Release );
    if let Some( waker ) = self.state.1.lock().unwrap().take()
    {
      waker.wake();
    }
  }
}

impl Future for Gate
{
  type Output = ();

  fn poll( self : Pin< &mut Self >, cx : &mut Context< '_ > ) -> Poll< () >
  {
    let mut waker = self.state.1.lock().unwrap();
    if self.state.0.load( Ordering::Acquire )
    {
      return Poll::Ready( () );
    }
    *waker = Some( cx.waker().clone() );
    Poll::Pending
  }
}

/// Sets its flag when dropped: shows a routine's future was dropped, not left running.
struct DropFlag( Arc< AtomicBool > );

impl Drop for DropFlag
{
  fn drop( &mut self )
  {
    self.0.store( true, Ordering::Release );
  }
}

fn definition( name : &str ) -> CommandDefinition
{
  CommandDefinition::former().name( name ).description( "async routine fixture" ).output_schema( Kind::String ).end()
}

fn pipeline_with( name : &str, routine : AsyncCommandRoutine ) -> Pipeline
{
  let mut registry = CommandRegistry::new();
  registry.register_async( &definition( name ), routine ).unwrap();
  Pipeline::new( registry )
}

fn assert_failed_with( result : &CommandResult, code : &ErrorCode )
{
  assert!( !result.success, "expected {code}, got success: {:?}", result.outputs );
  assert_eq!( &result.error_data.as_ref().expect( "a failure carries ErrorData" ).code, code, "{:?}", result.error );
}

/// One registration serves both entry points, and the routine may wait on another thread.
#[ test ]
fn async_routine_runs_on_any_executor_and_from_sync_calls()
{
  let pipeline = pipeline_with( ".fetch", Box::new( | _, _ | Box::pin( async
  {
    let gate = Gate::default();
    let opener = gate.clone();
    thread::spawn( move ||
    {
      thread::sleep( Duration::from_millis( 10 ) );
      opener.open();
    });
    gate.await;
    Ok( OutputData::new( "fetched", "text" ) )
  })));

  for result in [ block_on( pipeline.process_command_async( ".fetch", ExecutionContext::default() ) ), pipeline.process_command_simple( ".fetch" ) ]
  {
    assert!( result.success, "{:?}", result.error );
    assert_eq!( result.outputs[ 0 ].content, "fetched" );
    assert!( result.outputs[ 0 ].execution_time_ms.is_some() );
  }
}

/// Cancelling stops a routine that is waiting: its future is dropped and the command fails
/// with `Cancelled`, on both paths.
#[ test ]
fn cancelling_interrupts_a_waiting_async_routine()
{
  for use_async_path in [ true, false ]
  {
    let ( started_sender, started ) = mpsc::channel::< () >();
    let started_sender = Mutex::new( started_sender );
    let dropped = Arc::new( AtomicBool::new( false ) );
    let flag = Arc::clone( &dropped );
    let pipeline = pipeline_with( ".wait", Box::new( move | _, _ |
    {
      let flag = DropFlag( Arc::clone( &flag ) );
      let started_sender = started_sender.lock().unwrap().clone();
      Box::pin( async move
      {
        let _flag = flag;
        started_sender.send( () ).unwrap();
        Gate::default().await;
        Ok( OutputData::new( "never", "text" ) )
      })
    }));

    let token = CancellationToken::new();
    let canceller =
    {
      let token = token.clone();
      thread::spawn( move ||
      {
        started.recv_timeout( Duration::from_secs( 30 ) ).expect( "the routine starts" );
        token.cancel();
      })
    };
    let context = ExecutionContext::default().with_cancellation( token );
    let result = if use_async_path
    {
      block_on( pipeline.process_command_async( ".wait", context ) )
    }
    else
    {
      pipeline.process_command( ".wait", context )
    };
    canceller.join().unwrap();

    assert_failed_with( &result, &ErrorCode::Cancelled );
    assert!( dropped.load( Ordering::Acquire ), "the routine's future must be dropped (async path: {use_async_path})" );
  }
}

/// A sync call notices a passed deadline while the routine waits, without any timer.
#[ test ]
fn deadline_interrupts_a_waiting_routine_on_sync_calls()
{
  let pipeline = pipeline_with( ".wait", Box::new( | _, _ | Box::pin( async
  {
    Gate::default().await;
    Ok( OutputData::new( "never", "text" ) )
  })));
  let start = Instant::now();

  let result = pipeline.process_command( ".wait", ExecutionContext::default().with_deadline( start + Duration::from_millis( 50 ) ) );

  assert_failed_with( &result, &ErrorCode::DeadlineExceeded );
  assert!( start.elapsed() < Duration::from_secs( 10 ), "the call must not hang past the deadline" );
}

/// The async path checks the deadline each time the routine's future is polled.
#[ test ]
fn async_path_checks_the_deadline_when_polled()
{
  let pipeline = pipeline_with( ".tick", Box::new( | _, _ | Box::pin( async
  {
    loop
    {
      let gate = Gate::default();
      let opener = gate.clone();
      thread::spawn( move ||
      {
        thread::sleep( Duration::from_millis( 20 ) );
        opener.open();
      });
      gate.await;
    }
  })));

  let context = ExecutionContext::default().with_deadline( Instant::now() + Duration::from_millis( 10 ) );
  let result = block_on( pipeline.process_command_async( ".tick", context ) );

  assert_failed_with( &result, &ErrorCode::DeadlineExceeded );
}

/// A panic while polling the routine's future, or in the call that creates it, becomes an
/// internal error on both paths instead of unwinding into the caller.
#[ test ]
fn panics_in_async_routines_become_internal_errors()
{
  let mut registry = CommandRegistry::new();
  registry.register_async( &definition( ".poll_panics" ), Box::new( | _, _ | Box::pin( async { panic!( "inside the future" ) } ) ) ).unwrap();
  registry.register_async( &definition( ".call_panics" ), Box::new( | _, _ | panic!( "before any future exists" ) ) ).unwrap();
  let pipeline = Pipeline::new( registry );

  for name in [ ".poll_panics", ".call_panics" ]
  {
    for result in [ block_on( pipeline.process_command_async( name, ExecutionContext::default() ) ), pipeline.process_command_simple( name ) ]
    {
      assert_failed_with( &result, &ErrorCode::InternalError );
      assert!( result.error.as_deref().unwrap_or_default().contains( "panicked" ), "{name}: {:?}", result.error );
    }
  }
}

#[ derive( Debug, PartialEq ) ]
struct TenantId( &'static str );

/// An async routine streams chunks through the context's sink and reads its extensions.
#[ test ]
fn async_routines_stream_output_and_read_extensions()
{
  let pipeline = pipeline_with( ".report", Box::new( | _, context | Box::pin( async move
  {
    let tenant = context.extension::< TenantId >().map_or( "none", | tenant | tenant.0 );
    context.emit( OutputData::new( format!( "first part for {tenant}" ), "text" ) );
    context.emit( OutputData::new( "second part", "text" ) );
    Ok( OutputData::new( "done", "text" ) )
  })));
  let chunks = Arc::new( Mutex::new( Vec::new() ) );
  let sink = Arc::clone( &chunks );
  let context = ExecutionContext::default()
    .with_extension( TenantId( "acme" ) )
    .with_output_sink( move | chunk : OutputData | sink.lock().unwrap().push( chunk.content ) );

  let result = block_on( pipeline.process_command_async( ".report", context ) );

  assert!( result.success, "{:?}", result.error );
  assert_eq!( *chunks.lock().unwrap(), [ "first part for acme", "second part" ] );
}

/// Errors from async routines go through the same checks as sync ones; a built-in code passes.
#[ test ]
fn errors_from_async_routines_reach_the_caller()
{
  let pipeline = pipeline_with( ".busy", Box::new( | _, _ | Box::pin( async
  {
    Err( ErrorData::new( ErrorCode::CommandNotImplemented, "Not yet.".to_string() ) )
  })));

  assert_failed_with( &block_on( pipeline.process_command_async( ".busy", ExecutionContext::default() ) ), &ErrorCode::CommandNotImplemented );
}

/// Hosts spawn the call on multi-threaded executors, which need a `Send` future; sync
/// routines and the `.help` listing work through it too.
#[ test ]
fn async_entry_point_is_send_and_runs_everything()
{
  fn assert_send< T : Send >( _ : &T ) {}

  let mut registry = CommandRegistry::new();
  registry.register_with_routine( &definition( ".sync" ), Box::new( | _, _ | Ok( OutputData::new( "from sync", "text" ) ) ) ).unwrap();
  let pipeline = Pipeline::new( registry );

  let future = pipeline.process_command_async( ".sync", ExecutionContext::default() );
  assert_send( &future );
  assert_eq!( block_on( future ).outputs[ 0 ].content, "from sync" );
  assert!( block_on( pipeline.process_command_async( ".help", ExecutionContext::default() ) ).outputs[ 0 ].content.contains( ".sync" ) );
}

/// A JSON call awaits an async routine like command text does.
#[ cfg( feature = "json_parser" ) ]
#[ test ]
fn json_calls_await_async_routines()
{
  let pipeline = pipeline_with( ".fetch", Box::new( | _, _ | Box::pin( async { Ok( OutputData::new( "fetched", "text" ) ) } ) ) );

  let result = block_on( pipeline.process_json_command_async( ".fetch", &serde_json::Map::new(), ExecutionContext::default() ) );

  assert!( result.success, "{:?}", result.error );
  assert_eq!( result.outputs[ 0 ].content, "fetched" );
}

/// Registration validates like `register()`; unregistering drops the async routine too.
#[ test ]
fn register_async_validates_and_unregister_removes_the_routine()
{
  fn idle() -> AsyncCommandRoutine
  {
    Box::new( | _, _ | Box::pin( async { Ok( OutputData::new( "", "text" ) ) } ) )
  }
  let mut registry = CommandRegistry::new();

  let bad_surface = CommandDefinition::former()
    .name( ".bad" )
    .description( "Declares an invalid surface" )
    .output_schema( Kind::String )
    .surfaces( vec![ "Not A Surface".into() ] )
    .end();
  assert!( registry.register_async( &bad_surface, idle() ).is_err() );
  assert!( registry.command( ".bad" ).is_none(), "a rejected command isn't registered" );
  registry.register_async( &definition( ".fetch" ), idle() ).unwrap();
  assert!( registry.register_async( &definition( ".fetch" ), idle() ).is_err(), "duplicates are rejected" );
  assert!( registry.command( ".fetch.help" ).is_some(), "the help companion is generated" );
  assert!( registry.routine( ".fetch" ).is_none() && registry.async_routine( ".fetch" ).is_some() );

  registry.unregister( ".fetch" );

  assert!( registry.async_routine( ".fetch" ).is_none() && registry.command( ".fetch" ).is_none() );
}
