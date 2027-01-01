//!
//! Tests for `SharedCommandRegistry`: copy-on-write runtime registration.
//!
//! Readers run commands from snapshots (`load()`), writers publish changed copies
//! (`update()`). Covers: a snapshot never changes; an update is published whole or not at
//! all, including when the change panics; an update never waits for a command that is
//! running; and readers and a writer racing on real threads.
//!
//! All tests use real implementations without mocking.

use std::sync::{ mpsc, Arc };
use std::thread;
use std::time::Duration;
use unilang::data::{ CommandDefinition, Kind, OutputData };
use unilang::error::Error;
use unilang::pipeline::Pipeline;
use unilang::registry::{ CommandRegistry, SharedCommandRegistry };

fn echo( name : &str ) -> ( CommandDefinition, unilang::registry::CommandRoutine )
{
  let reply = name.to_string();
  (
    CommandDefinition::former().name( name ).description( "shared registry fixture" ).output_schema( Kind::String ).end(),
    Box::new( move | _, _ | Ok( OutputData::new( reply.clone(), "text" ) ) ),
  )
}

fn register_echo( registry : &mut CommandRegistry, name : &str ) -> Result< (), Error >
{
  let ( definition, routine ) = echo( name );
  registry.register_with_routine( &definition, routine )
}

/// A snapshot taken before an update keeps the registry as it was; a new snapshot sees the
/// update, routine included.
#[ test ]
fn snapshot_never_changes()
{
  let shared = SharedCommandRegistry::default();
  let before = shared.load();

  shared.update( | registry | register_echo( registry, ".added" ) ).unwrap();

  assert!( before.command( ".added" ).is_none() );
  let result = Pipeline::new( shared.load() ).process_command_simple( ".added" );
  assert!( result.success, "{:?}", result.error );
  assert_eq!( result.outputs[ 0 ].content, ".added" );
}

/// When a change fails partway, nothing it did is published.
#[ test ]
fn failed_update_publishes_nothing()
{
  let shared = SharedCommandRegistry::default();
  shared.update( | registry | register_echo( registry, ".taken" ) ).unwrap();

  let outcome = shared.update( | registry |
  {
    register_echo( registry, ".first" )?;
    register_echo( registry, ".taken" )
  });

  assert!( outcome.is_err(), "registering a taken name must fail" );
  assert!( shared.load().command( ".first" ).is_none(), "the batch's first registration must not be published" );
}

/// A change that panics publishes nothing, and the registry stays usable.
#[ test ]
fn panicking_update_publishes_nothing()
{
  let shared = Arc::new( SharedCommandRegistry::default() );
  let writer = Arc::clone( &shared );
  let panicked = thread::spawn( move ||
  {
    let _ = writer.update( | registry | -> Result< (), Error >
    {
      register_echo( registry, ".half" ).unwrap();
      panic!( "change fails after a registration" );
    });
  }).join();
  assert!( panicked.is_err() );

  assert!( shared.load().command( ".half" ).is_none() );
  shared.update( | registry | register_echo( registry, ".after" ) ).unwrap();
  assert!( shared.load().command( ".after" ).is_some() );
}

/// An update completes while a command started earlier is still running, and the running
/// command finishes against the registry it started with.
#[ test ]
fn update_does_not_wait_for_running_commands()
{
  let shared = Arc::new( SharedCommandRegistry::default() );
  let ( started_sender, started ) = mpsc::channel::< () >();
  let ( release, released ) = mpsc::channel::< () >();
  let released = std::sync::Mutex::new( released );
  let slow = CommandDefinition::former().name( ".slow" ).description( "Waits to be released" ).output_schema( Kind::String ).end();
  shared.update( | registry | registry.register_with_routine( &slow, Box::new( move | _, _ |
  {
    started_sender.send( () ).unwrap();
    released.lock().unwrap().recv_timeout( Duration::from_secs( 30 ) ).expect( "the test releases the command" );
    Ok( OutputData::new( "slow done", "text" ) )
  }))).unwrap();

  let runner =
  {
    let pipeline = Pipeline::new( shared.load() );
    thread::spawn( move || pipeline.process_command_simple( ".slow" ) )
  };
  started.recv_timeout( Duration::from_secs( 30 ) ).expect( "the command starts" );

  shared.update( | registry | register_echo( registry, ".added" ) ).unwrap();
  assert!( shared.load().command( ".added" ).is_some(), "the update is published while .slow still runs" );

  release.send( () ).unwrap();
  let result = runner.join().unwrap();
  assert!( result.success, "{:?}", result.error );
  assert_eq!( result.outputs[ 0 ].content, "slow done" );
}

/// Reader threads run commands from fresh snapshots while a writer adds and removes one.
/// Every run sees one of the two legal states, and an untouched command always runs.
#[ test ]
fn readers_and_writer_race_safely()
{
  const READERS : usize = 4;
  const ROUNDS : usize = 200;

  let shared = Arc::new( SharedCommandRegistry::default() );
  shared.update( | registry | register_echo( registry, ".stable" ) ).unwrap();

  let readers : Vec< _ > = ( 0..READERS ).map( | _ |
  {
    let shared = Arc::clone( &shared );
    thread::spawn( move ||
    {
      for _ in 0..ROUNDS
      {
        let pipeline = Pipeline::new( shared.load() );
        assert!( pipeline.process_command_simple( ".stable" ).success );
        let flaky = pipeline.process_command_simple( ".flaky" );
        assert!( flaky.success || flaky.error.unwrap_or_default().contains( "was not found" ) );
      }
    })
  }).collect();

  for round in 0..ROUNDS
  {
    shared.update( | registry |
    {
      if round % 2 == 0
      {
        register_echo( registry, ".flaky" )
      }
      else
      {
        registry.unregister( ".flaky" ).map( drop ).ok_or_else( || Error::Registration( "missing .flaky".into() ) )
      }
    }).unwrap();
  }
  for reader in readers
  {
    reader.join().expect( "reader threads must not panic" );
  }

  assert!( shared.load().command( ".flaky" ).is_none(), "an even number of rounds ends removed" );
}

/// A pipeline's own `registry_mut()` copy never reaches the shared registry.
#[ test ]
fn pipeline_changes_stay_local()
{
  let shared = SharedCommandRegistry::default();
  let mut pipeline = Pipeline::new( shared.load() );

  register_echo( pipeline.registry_mut(), ".local" ).unwrap();

  assert!( pipeline.registry().command( ".local" ).is_some() );
  assert!( shared.load().command( ".local" ).is_none() );
}
