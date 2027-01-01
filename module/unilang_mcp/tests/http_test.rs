//! Tests for the Streamable HTTP transport (feature `http`): statuses, the checks guarding
//! it, and calls through it.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Message: request, notification, not JSON, batch, unknown method
//! - `Origin`: none, this machine, allowed, foreign, look-alike, `null`
//! - `MCP-Protocol-Version`: none, spoken, unspoken
//! - Routine: sync, async; client staying or hanging up
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect            | Input                                         | Expected                                  |
//! |------|-------------------|-----------------------------------------------|-------------------------------------------|
//! | H1.1 | statuses          | request, notification, GET, DELETE            | 200 JSON, 202 empty, 405, 405             |
//! | H1.2 | refused bodies    | not JSON, batch; unknown method               | 400 with the JSON-RPC error; 200 with it  |
//! | H1.3 | origins           | each `Origin` case                            | this machine and allowed pass, others 403 |
//! | H1.4 | protocol version  | each header case                              | spoken or absent pass, unspoken 400       |
//! | H2.1 | calls             | sync and async routines, a header for the hook | results; the hook reads the header       |
//! | H2.2 | hang-up           | clients gone while sync and async calls run   | both finish, uncancelled                  |

#![ cfg( feature = "http" ) ]

mod inc;

use std::sync::atomic::{ AtomicBool, Ordering };
use std::sync::{ Arc, Mutex };
use std::time::Duration;
use axum::body::Body;
use axum::http::{ Request, StatusCode };
use axum::Router;
use serde_json::{ json, Value };
use tower::ServiceExt;
use unilang::data::{ CommandDefinition, Kind, OutputData };
use unilang::interpreter::ExecutionContext;
use unilang_mcp::McpServer;

struct Reply
{
  status : StatusCode,
  content_type : Option< String >,
  body : String,
}

impl Reply
{
  fn json( &self ) -> Value
  {
    assert_eq!( self.content_type.as_deref(), Some( "application/json" ), "{}", self.body );
    serde_json::from_str( &self.body ).unwrap()
  }
}

async fn send( router : &Router, method : &str, headers : &[ ( &str, &str ) ], body : &str ) -> Reply
{
  let mut request = Request::builder().method( method ).uri( "/mcp" )
    .header( "content-type", "application/json" )
    .header( "accept", "application/json, text/event-stream" );
  for ( name, value ) in headers
  {
    request = request.header( *name, *value );
  }
  let response = router.clone().oneshot( request.body( Body::from( body.to_string() ) ).unwrap() ).await.unwrap();
  let status = response.status();
  let content_type = response.headers().get( "content-type" ).map( | value | value.to_str().unwrap().to_string() );
  let bytes = axum::body::to_bytes( response.into_body(), usize::MAX ).await.unwrap();
  Reply { status, content_type, body : String::from_utf8( bytes.to_vec() ).unwrap() }
}

async fn post( router : &Router, message : &Value ) -> Reply
{
  send( router, "POST", &[], &message.to_string() ).await
}

// H1.1
#[ tokio::test ]
async fn requests_get_json_notifications_get_accepted()
{
  let router = McpServer::new( inc::registry() ).router( "/mcp" );

  let listed = post( &router, &inc::request( 1, "tools/list", Value::Null ) ).await;
  assert_eq!( listed.status, StatusCode::OK );
  assert_eq!( listed.json()[ "result" ][ "tools" ].as_array().unwrap().len(), 5 );

  let accepted = post( &router, &json!( { "jsonrpc" : "2.0", "method" : "notifications/initialized" } ) ).await;
  assert_eq!( ( accepted.status, accepted.body.as_str() ), ( StatusCode::ACCEPTED, "" ) );
  for method in [ "GET", "DELETE" ]
  {
    assert_eq!( send( &router, method, &[], "" ).await.status, StatusCode::METHOD_NOT_ALLOWED, "{method}" );
  }
}

// H1.2
#[ tokio::test ]
async fn bodies_that_arent_one_message_are_bad_requests()
{
  let router = McpServer::new( inc::registry() ).router( "/mcp" );

  let garbage = send( &router, "POST", &[], "{ not json" ).await;
  assert_eq!( garbage.status, StatusCode::BAD_REQUEST );
  assert_eq!( garbage.json()[ "error" ][ "code" ], -32700 );
  let batch = post( &router, &json!( [ inc::request( 1, "ping", Value::Null ) ] ) ).await;
  assert_eq!( ( batch.status, batch.json()[ "error" ][ "code" ].clone() ), ( StatusCode::BAD_REQUEST, json!( -32600 ) ) );
  let unknown = post( &router, &inc::request( 2, "resources/list", Value::Null ) ).await;
  assert_eq!( ( unknown.status, unknown.json()[ "error" ][ "code" ].clone() ), ( StatusCode::OK, json!( -32601 ) ) );
}

// H1.3
#[ tokio::test ]
async fn only_this_machine_and_allowed_origins_get_through()
{
  let router = McpServer::new( inc::registry() ).with_allowed_origins( [ "https://app.example.com" ] ).router( "/mcp" );
  let ping = inc::request( 1, "ping", Value::Null ).to_string();
  let cases =
  [
    ( "http://localhost:5173", StatusCode::OK ),
    ( "http://127.0.0.1", StatusCode::OK ),
    ( "https://[::1]:8443", StatusCode::OK ),
    ( "https://app.example.com", StatusCode::OK ),
    ( "https://evil.example.com", StatusCode::FORBIDDEN ),
    ( "http://localhost.evil.example.com", StatusCode::FORBIDDEN ),
    ( "http://localhost:80abc", StatusCode::FORBIDDEN ),
    ( "null", StatusCode::FORBIDDEN ),
  ];
  for ( origin, status ) in cases
  {
    assert_eq!( send( &router, "POST", &[ ( "origin", origin ) ], &ping ).await.status, status, "{origin}" );
  }
  assert_eq!( send( &router, "POST", &[], &ping ).await.status, StatusCode::OK, "no Origin: not a browser" );
}

// H1.4
#[ tokio::test ]
async fn unspoken_protocol_versions_are_refused()
{
  let router = McpServer::new( inc::registry() ).router( "/mcp" );
  let ping = inc::request( 1, "ping", Value::Null ).to_string();

  for ( version, status ) in [ ( "2025-11-25", StatusCode::OK ), ( "2025-03-26", StatusCode::OK ), ( "1999-01-01", StatusCode::BAD_REQUEST ) ]
  {
    assert_eq!( send( &router, "POST", &[ ( "mcp-protocol-version", version ) ], &ping ).await.status, status, "{version}" );
  }
}

// H2.1
#[ tokio::test ]
async fn calls_run_sync_and_async_routines_with_the_hooks_context()
{
  let mut registry = inc::registry();
  let later = CommandDefinition::former().name( ".later" ).description( "Answers after a moment" ).output_schema( Kind::String ).end();
  registry.register_async( &later, Box::new( | _, _ | Box::pin( async
  {
    tokio::time::sleep( Duration::from_millis( 5 ) ).await;
    Ok( OutputData::new( "later", "text" ) )
  }))).unwrap();
  let router = McpServer::new( registry )
    .with_context( | call |
    {
      match call.headers.and_then( | headers | headers.get( "x-caller" ) ).and_then( | caller | caller.to_str().ok() )
      {
        Some( caller ) => ExecutionContext::default().with_extension( inc::Caller( caller.to_string() ) ),
        None => ExecutionContext::default(),
      }
    })
    .router( "/mcp" );

  let sync = post( &router, &inc::call( 1, "math.add", json!( { "a" : 40, "b" : 2 } ) ) ).await.json();
  assert_eq!( sync[ "result" ][ "structuredContent" ], json!( { "result" : 42 } ) );
  let async_call = post( &router, &inc::call( 2, "later", json!( {} ) ) ).await.json();
  assert_eq!( async_call[ "result" ][ "structuredContent" ], json!( { "result" : "later" } ) );
  let whoami = send( &router, "POST", &[ ( "x-caller", "bob" ) ], &inc::call( 3, "whoami", json!( {} ) ).to_string() ).await.json();
  assert_eq!( whoami[ "result" ][ "structuredContent" ], json!( { "result" : "bob via mcp" } ) );
}

// H2.2
#[ tokio::test ]
async fn calls_finish_uncancelled_after_their_client_hangs_up()
{
  let ( release, started, outcomes ) = ( Arc::new( AtomicBool::new( false ) ), Arc::new( Mutex::new( 0 ) ), Arc::new( Mutex::new( Vec::new() ) ) );
  let mut registry = inc::registry();
  let ( sync_release, sync_started, sync_outcomes ) = ( release.clone(), started.clone(), outcomes.clone() );
  let slow = CommandDefinition::former().name( ".slow" ).description( "Waits to be released" ).output_schema( Kind::String ).end();
  registry.register_typed( &slow, move | _, context |
  {
    *sync_started.lock().unwrap() += 1;
    let start = std::time::Instant::now();
    while !sync_release.load( Ordering::SeqCst ) && start.elapsed() < Duration::from_secs( 10 )
    {
      std::thread::sleep( Duration::from_millis( 1 ) );
    }
    sync_outcomes.lock().unwrap().push( outcome( "sync", sync_release.load( Ordering::SeqCst ), &context ) );
    Ok( "done" )
  }).unwrap();
  let slow_async = CommandDefinition::former().name( ".slow.async" ).description( "Waits to be released" ).output_schema( Kind::String ).end();
  let ( async_release, async_started, async_outcomes ) = ( release.clone(), started.clone(), outcomes.clone() );
  registry.register_async( &slow_async, Box::new( move | _, context |
  {
    let ( release, started, outcomes ) = ( async_release.clone(), async_started.clone(), async_outcomes.clone() );
    Box::pin( async move
    {
      *started.lock().unwrap() += 1;
      let start = std::time::Instant::now();
      while !release.load( Ordering::SeqCst ) && start.elapsed() < Duration::from_secs( 10 )
      {
        tokio::time::sleep( Duration::from_millis( 1 ) ).await;
      }
      outcomes.lock().unwrap().push( outcome( "async", release.load( Ordering::SeqCst ), &context ) );
      Ok( OutputData::new( "done", "text" ) )
    })
  })).unwrap();
  let router = McpServer::new( registry ).router( "/mcp" );

  let clients : Vec< _ > = [ "slow", "slow.async" ].into_iter().map( | tool |
  {
    let router = router.clone();
    tokio::spawn( async move { post( &router, &inc::call( 1, tool, json!( {} ) ) ).await.status } )
  }).collect();
  assert!( eventually( || *started.lock().unwrap() == 2 ).await, "the calls never started" );
  for client in clients
  {
    client.abort();
    assert!( client.await.unwrap_err().is_cancelled() );
  }
  release.store( true, Ordering::SeqCst );

  assert!( eventually( || outcomes.lock().unwrap().len() == 2 ).await, "a call never finished: {:?}", outcomes.lock().unwrap() );
  let mut seen = outcomes.lock().unwrap().clone();
  seen.sort();
  assert_eq!( seen, [ "async: released", "sync: released" ] );
}

/// How a waiting routine ended: released as the test intended, cancelled, or timed out.
fn outcome( routine : &str, released : bool, context : &ExecutionContext ) -> String
{
  let ending = match ( released, context.is_cancelled() )
  {
    ( _, true ) => "cancelled",
    ( true, false ) => "released",
    ( false, false ) => "timed out",
  };
  format!( "{routine}: {ending}" )
}

async fn eventually( condition : impl Fn() -> bool ) -> bool
{
  for _ in 0..10_000
  {
    if condition()
    {
      return true;
    }
    tokio::time::sleep( Duration::from_millis( 1 ) ).await;
  }
  false
}
