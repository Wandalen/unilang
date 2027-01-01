//! Tests for the stdio transport: one message per line, calls running beside the reading,
//! cancellation, and finishing what's running once input ends.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Line: request, notification, blank, not JSON
//! - Call: quick, waiting on another message, cancelled, still running at end of input
//! - Request id: number, string with the same digits
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect           | Input                                         | Expected                                          |
//! |------|------------------|-----------------------------------------------|---------------------------------------------------|
//! | S1.1 | lines            | a session with blank and garbage lines        | one reply line per request, parse error for garbage |
//! | S1.2 | concurrency      | a call waiting until a later ping is answered | ping replied first, then the call                 |
//! | S1.3 | cancellation     | calls `7` and `"7"` running, `"7"` and an unknown id cancelled | only `"7"` cancelled, and unanswered; `7` replies after input ends |

#![ cfg( feature = "enabled" ) ]

mod inc;

use std::io::{ BufReader, Read, Write };
use std::sync::mpsc::Receiver;
use std::sync::{ Arc, Mutex };
use std::time::{ Duration, Instant };
use serde_json::{ json, Value };
use unilang::data::{ ArgumentDefinition, CommandDefinition, Kind };
use unilang::types::Value as Typed;
use unilang_mcp::McpServer;

/// Output the server writes and a routine can read meanwhile.
#[ derive( Clone, Default ) ]
struct SharedOutput( Arc< Mutex< Vec< u8 > > > );

impl SharedOutput
{
  fn replies( &self ) -> Vec< Value >
  {
    String::from_utf8( self.0.lock().unwrap().clone() ).unwrap().lines().map( | line | serde_json::from_str( line ).unwrap() ).collect()
  }
}

impl Write for SharedOutput
{
  fn write( &mut self, bytes : &[ u8 ] ) -> std::io::Result< usize >
  {
    self.0.lock().unwrap().extend_from_slice( bytes );
    Ok( bytes.len() )
  }

  fn flush( &mut self ) -> std::io::Result< () >
  {
    Ok( () )
  }
}

fn lines( messages : &[ Value ] ) -> String
{
  messages.iter().map( | message | format!( "{message}\n" ) ).collect()
}

// S1.1
#[ test ]
fn each_request_line_gets_a_reply_line()
{
  let input = format!
  (
    "{}\n\n{}\nnot json\n{}{}",
    inc::request( 1, "initialize", json!( { "protocolVersion" : "2025-06-18", "capabilities" : {}, "clientInfo" : { "name" : "t", "version" : "0" } } ) ),
    json!( { "jsonrpc" : "2.0", "method" : "notifications/initialized" } ),
    lines( &[ inc::request( 2, "tools/list", Value::Null ) ] ),
    lines( &[ inc::call( 3, "math.add", json!( { "a" : 1, "b" : 2 } ) ) ] ),
  );
  let mut output = Vec::new();

  McpServer::new( inc::registry() ).serve( input.as_bytes(), &mut output ).unwrap();

  let text = String::from_utf8( output ).unwrap();
  let replies : Vec< Value > = text.lines().map( | line | serde_json::from_str( line ).unwrap() ).collect();
  assert_eq!( replies.len(), 4, "{text}" );
  assert_eq!( replies[ 0 ][ "result" ][ "protocolVersion" ], "2025-06-18" );
  assert_eq!( ( &replies[ 1 ][ "id" ], &replies[ 1 ][ "error" ][ "code" ] ), ( &Value::Null, &json!( -32700 ) ) );
  assert_eq!( replies[ 2 ][ "result" ][ "tools" ].as_array().unwrap().len(), 5 );
  assert_eq!( replies[ 3 ][ "result" ][ "structuredContent" ], json!( { "result" : 3 } ) );
}

// S1.2
#[ test ]
fn messages_are_answered_while_a_call_runs()
{
  let output = SharedOutput::default();
  let watched = output.clone();
  let mut registry = inc::registry();
  let await_ping = CommandDefinition::former().name( ".await.ping" ).description( "Returns once ping 2 is answered" ).output_schema( Kind::String ).end();
  registry.register_typed( &await_ping, move | _, _ |
  {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs( 10 )
    {
      if watched.replies().iter().any( | reply | reply[ "id" ] == 2 )
      {
        return Ok( "saw the ping" );
      }
      std::thread::sleep( Duration::from_millis( 1 ) );
    }
    Ok( "never saw the ping" )
  }).unwrap();
  let input = lines( &[ inc::call( 1, "await.ping", json!( {} ) ), inc::request( 2, "ping", Value::Null ) ] );

  McpServer::new( registry ).serve( input.as_bytes(), output.clone() ).unwrap();

  let replies = output.replies();
  assert_eq!( replies.iter().map( | reply | reply[ "id" ].clone() ).collect::< Vec< _ > >(), [ 2, 1 ] );
  assert_eq!( replies[ 1 ][ "result" ][ "content" ][ 0 ][ "text" ], "saw the ping" );
}

// S1.3
#[ test ]
fn cancelling_stops_that_call_and_drops_its_reply()
{
  let ( started, outcomes ) = ( Arc::new( Mutex::new( Vec::new() ) ), Arc::new( Mutex::new( Vec::new() ) ) );
  let ( record_start, record_outcome ) = ( started.clone(), outcomes.clone() );
  let mut registry = inc::registry();
  let wait = CommandDefinition::former()
    .name( ".wait" )
    .description( "Waits until cancelled or the time is up" )
    .arguments( vec!
    [
      ArgumentDefinition::former().name( "tag" ).kind( Kind::String ).end(),
      ArgumentDefinition::former().name( "ms" ).kind( Kind::Integer ).end(),
    ])
    .output_schema( Kind::String )
    .end();
  registry.register_typed( &wait, move | command, context |
  {
    let ( Some( Typed::String( tag ) ), Some( Typed::Integer( ms ) ) ) = ( command.arguments.get( "tag" ), command.arguments.get( "ms" ) ) else
    {
      unreachable!( "arguments are verified" )
    };
    record_start.lock().unwrap().push( tag.clone() );
    let start = Instant::now();
    while !context.is_cancelled() && start.elapsed() < Duration::from_millis( ms.unsigned_abs() )
    {
      std::thread::sleep( Duration::from_millis( 1 ) );
    }
    let outcome = if context.is_cancelled() { "cancelled" } else { "finished" };
    record_outcome.lock().unwrap().push( format!( "{tag}: {outcome}" ) );
    Ok( outcome )
  }).unwrap();
  let server = McpServer::new( registry );
  let ( send, receive ) = std::sync::mpsc::channel();
  let mut output = Vec::new();

  std::thread::scope( | scope |
  {
    let serving = scope.spawn( || server.serve( BufReader::new( ChannelInput::new( receive ) ), &mut output ) );
    send.send( lines( &[ inc::call( 7, "wait", json!( { "tag" : "number", "ms" : 500 } ) ) ] ) ).unwrap();
    send.send( lines( &[ inc::call( "7", "wait", json!( { "tag" : "string", "ms" : 10_000 } ) ) ] ) ).unwrap();
    let start = Instant::now();
    while started.lock().unwrap().len() < 2 && start.elapsed() < Duration::from_secs( 10 )
    {
      std::thread::sleep( Duration::from_millis( 1 ) );
    }
    let cancel = | id : Value | json!( { "jsonrpc" : "2.0", "method" : "notifications/cancelled", "params" : { "requestId" : id, "reason" : "changed my mind" } } );
    send.send( lines( &[ cancel( json!( "7" ) ), cancel( json!( 99 ) ) ] ) ).unwrap();
    drop( send );
    serving.join().unwrap().unwrap();
  });

  let mut seen = outcomes.lock().unwrap().clone();
  seen.sort();
  assert_eq!( seen, [ "number: finished", "string: cancelled" ] );
  let text = String::from_utf8( output ).unwrap();
  let replies : Vec< Value > = text.lines().map( | line | serde_json::from_str( line ).unwrap() ).collect();
  assert_eq!( replies.len(), 1, "{text}" );
  assert_eq!( ( &replies[ 0 ][ "id" ], &replies[ 0 ][ "result" ][ "content" ][ 0 ][ "text" ] ), ( &json!( 7 ), &json!( "finished" ) ) );
}

/// Input arriving as the test sends it, ending once the sender is dropped.
struct ChannelInput
{
  chunks : Receiver< String >,
  pending : Vec< u8 >,
}

impl ChannelInput
{
  fn new( chunks : Receiver< String > ) -> Self
  {
    Self { chunks, pending : Vec::new() }
  }
}

impl Read for ChannelInput
{
  fn read( &mut self, buffer : &mut [ u8 ] ) -> std::io::Result< usize >
  {
    if self.pending.is_empty()
    {
      match self.chunks.recv()
      {
        Ok( chunk ) => self.pending = chunk.into_bytes(),
        Err( _ ) => return Ok( 0 ),
      }
    }
    let count = buffer.len().min( self.pending.len() );
    buffer[ ..count ].copy_from_slice( &self.pending[ ..count ] );
    self.pending.drain( ..count );
    Ok( count )
  }
}
