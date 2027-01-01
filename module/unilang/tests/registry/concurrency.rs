//!
//! Tests for the registry concurrency contract (FR-REG-13).
//!
//! Registries and `Pipeline` hold no interior mutability: lookups and execution take
//! `&self`, registration and removal take `&mut self`, and every type is `Send + Sync`.
//! Adding or removing commands while other threads execute goes through synchronization
//! the host chooses — `SharedCommandRegistry`'s snapshots (`shared_registry.rs`), or the
//! plain `Arc<RwLock<Pipeline>>` tested here — so the single-threaded CLI path pays no
//! locking cost. These tests pin the auto-trait guarantee (an `Rc`/`RefCell` cache added
//! later would break plugin hosts at compile time here, not in production) and the
//! lock-based pattern holding up under real threads.
//!
//! All tests use real implementations without mocking.

use std::sync::{ Arc, RwLock };
use std::thread;
use unilang::data::{ CommandDefinition, OutputData, Kind };
use unilang::interpreter::ExecutionContext;
use unilang::pipeline::Pipeline;
use unilang::registry::{ CommandRegistry, SharedCommandRegistry, StaticCommandRegistry };

fn assert_send_sync< T : Send + Sync >() {}

fn register_echo( registry : &mut CommandRegistry, name : &str )
{
  let reply = name.to_string();
  registry
  .register_with_routine
  (
    &CommandDefinition::former()
      .name( name )
      .description( "concurrency fixture" )
      .output_schema( Kind::String )
      .end(),
    Box::new( move | _cmd, _ctx | Ok( OutputData::new( reply.clone(), "text" ) ) ),
  )
  .unwrap();
}

/// Every type a multi-threaded host shares must be `Send + Sync`.
// test_kind: ft_spec(FT-29)  [feature/01_command_registry]
#[ test ]
fn test_registries_and_pipeline_are_send_and_sync()
{
  assert_send_sync::< CommandRegistry >();
  assert_send_sync::< StaticCommandRegistry >();
  assert_send_sync::< Pipeline >();
  assert_send_sync::< ExecutionContext >();
  assert_send_sync::< SharedCommandRegistry >();
  assert_send_sync::< unilang::interpreter::CancellationToken >();
}

/// Reader threads execute through a shared `Arc<RwLock<Pipeline>>` while a writer thread
/// repeatedly registers and unregisters a command. Every execution must observe one of the
/// two legal states — command present (runs) or absent (not-found error) — and a command
/// nobody touches must keep working throughout.
// test_kind: ft_spec(FT-29)  [feature/01_command_registry]
#[ test ]
fn test_runtime_add_remove_while_executing_through_shared_pipeline()
{
  const READERS : usize = 4;
  const ROUNDS : usize = 200;

  let mut registry = CommandRegistry::new();
  register_echo( &mut registry, ".stable" );
  let pipeline = Arc::new( RwLock::new( Pipeline::new( registry ) ) );

  let readers : Vec< _ > = ( 0..READERS ).map( | _ |
  {
    let pipeline = Arc::clone( &pipeline );
    thread::spawn( move ||
    {
      for _ in 0..ROUNDS
      {
        let guard = pipeline.read().unwrap();

        let stable = guard.process_command( ".stable", ExecutionContext::default() );
        assert!( stable.success, "a command nobody touches must always execute: {:?}", stable.error );

        let flaky = guard.process_command( ".flaky", ExecutionContext::default() );
        if flaky.success
        {
          assert_eq!( flaky.outputs[ 0 ].content, ".flaky" );
        }
        else
        {
          let error = flaky.error.unwrap_or_default();
          assert!( error.contains( "was not found" ), "a removed command must fail as not-found, got: {error}" );
        }
      }
    })
  }).collect();

  let writer =
  {
    let pipeline = Arc::clone( &pipeline );
    thread::spawn( move ||
    {
      for round in 0..ROUNDS
      {
        let mut guard = pipeline.write().unwrap();
        let registry = guard.registry_mut();
        if round % 2 == 0
        {
          register_echo( registry, ".flaky" );
        }
        else
        {
          assert!( registry.unregister( ".flaky" ).is_some() );
        }
      }
    })
  };

  writer.join().expect( "writer thread must not panic" );
  for reader in readers
  {
    reader.join().expect( "reader thread must not panic" );
  }

  let guard = pipeline.read().unwrap();
  assert!( guard.registry().command( ".stable" ).is_some() );
  assert!( guard.registry().command( ".flaky" ).is_none(), "an even number of add/remove rounds must end removed" );
}
