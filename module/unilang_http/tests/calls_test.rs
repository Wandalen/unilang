//! Tests for calls: their response bodies and statuses, the context they run in, and the
//! checks guarding them.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Outcome: output of each shape, output contradicting its schema, each error code
//! - Statuses: default, overridden for a built-in and a custom code
//! - Routine: sync, async; client staying or hanging up
//! - `Origin`: none, this machine, allowed, foreign, look-alike, `null`
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect          | Input                                         | Expected                                          |
//! |------|-----------------|-----------------------------------------------|---------------------------------------------------|
//! | C1.1 | success bodies  | an output of each shape                       | 200, its JSON value as `application/json`, a record unwrapped |
//! | C1.2 | bad output      | contradicting its schema; the same, sensitive | 500 `InternalError`; the sensitive content withheld |
//! | C2.1 | error statuses  | each built-in code, a custom one              | its default status, its envelope as the body      |
//! | C2.2 | overrides       | `with_status` for a custom and a built-in code | the statuses given                               |
//! | C2.3 | declared errors | `note.save` refusing                          | envelope with code, message, details              |
//! | C3.1 | context         | a hook reading the call and a header          | the routine sees the caller, on the `http` surface |
//! | C3.2 | async           | an async routine                              | its result                                        |
//! | C3.3 | hang-up         | clients gone while sync and async calls run   | both finish, uncancelled                          |
//! | C4.1 | origins         | each `Origin` case                            | this machine and allowed pass, others 403         |

#![ cfg( feature = "enabled" ) ]

mod inc;

use std::sync::atomic::{ AtomicBool, Ordering };
use std::sync::{ Arc, Mutex };
use std::time::Duration;
use axum::http::StatusCode;
use serde_json::{ json, Value };
use unilang::data::{ CommandDefinition, ErrorCode, Kind, OutputData };
use unilang::interpreter::ExecutionContext;
use unilang_http::HttpApi;

// C1.1
#[ tokio::test ]
async fn success_is_the_outputs_json_value()
{
  let router = HttpApi::new( inc::registry() ).router();
  let cases =
  [
    ( "GET", "/math/add?a=2", "", json!( 3 ) ),
    ( "POST", "/note/save", r#"{"text":"hi"}"#, json!( { "id" : 1, "saved" : true } ) ),
    ( "DELETE", "/note/purge", "", json!( 3 ) ),
    ( "POST", "/whoami", "", json!( "nobody via http" ) ),
  ];
  for ( method, uri, body, value ) in cases
  {
    let reply = inc::send( &router, method, uri, &[], body ).await;

    assert_eq!( ( reply.status, reply.json() ), ( StatusCode::OK, value ), "{method} {uri}" );
  }
}

// C1.2
#[ tokio::test ]
async fn output_contradicting_its_schema_is_an_internal_error()
{
  let router = HttpApi::new( inc::registry() ).router();

  let broken = inc::get( &router, "/broken" ).await;
  let secret = inc::get( &router, "/secret" ).await;

  assert_eq!( ( broken.status, broken.code() ), ( StatusCode::INTERNAL_SERVER_ERROR, json!( "UNILANG_INTERNAL_ERROR" ) ) );
  assert_eq!( ( secret.status, secret.code() ), ( StatusCode::INTERNAL_SERVER_ERROR, json!( "UNILANG_INTERNAL_ERROR" ) ) );
  assert!( !secret.body.contains( "sk-live-123" ), "{}", secret.body );
}

// C2.1
#[ tokio::test ]
async fn each_error_code_has_a_status()
{
  let router = HttpApi::new( inc::registry() ).router();
  let statuses =
  [
    ( ErrorCode::CommandNotFound, 404 ),
    ( ErrorCode::ParseError, 400 ),
    ( ErrorCode::ArgumentMissing, 422 ),
    ( ErrorCode::ArgumentTypeMismatch, 422 ),
    ( ErrorCode::ArgumentInteractiveRequired, 422 ),
    ( ErrorCode::ValidationRuleFailed, 422 ),
    ( ErrorCode::TooManyArguments, 422 ),
    ( ErrorCode::UnknownParameter, 422 ),
    ( ErrorCode::CommandNotImplemented, 501 ),
    ( ErrorCode::Cancelled, 503 ),
    ( ErrorCode::DeadlineExceeded, 504 ),
    ( ErrorCode::CommandAlreadyExists, 500 ),
    ( ErrorCode::TypeMismatch, 500 ),
    ( ErrorCode::InternalError, 500 ),
    ( ErrorCode::HelpRequested, 500 ),
    ( inc::conflict(), 422 ),
  ];
  assert_eq!( statuses.len(), ErrorCode::BUILTIN.len() + 1, "every built-in code is listed" );
  for ( code, status ) in statuses
  {
    let reply = inc::get( &router, &format!( "/fail?code={}", code.as_str() ) ).await;

    assert_eq!( ( reply.status.as_u16(), reply.json() ), ( status, json!( { "code" : code.as_str(), "message" : "Failed as asked" } ) ), "{code:?}" );
  }
}

// C2.2
#[ tokio::test ]
async fn statuses_can_be_overridden_per_code()
{
  let router = HttpApi::new( inc::registry() )
    .with_status( inc::conflict(), StatusCode::CONFLICT )
    .with_status( ErrorCode::ArgumentMissing, StatusCode::BAD_REQUEST )
    .router();

  assert_eq!( inc::post( &router, "/note/save", r#"{"text":"taken"}"# ).await.status, StatusCode::CONFLICT );
  assert_eq!( inc::post( &router, "/note/save", "" ).await.status, StatusCode::BAD_REQUEST );
  assert_eq!( inc::get( &router, "/math/add?a=1&b=-1" ).await.status, StatusCode::UNPROCESSABLE_ENTITY, "other codes keep theirs" );
}

// C2.3
#[ tokio::test ]
async fn declared_errors_arrive_whole()
{
  let router = HttpApi::new( inc::registry() ).router();

  let reply = inc::post( &router, "/note/save", r#"{"text":"taken"}"# ).await;

  assert_eq!( reply.status, StatusCode::UNPROCESSABLE_ENTITY );
  assert_eq!( reply.json(), json!( { "code" : "note.CONFLICT", "message" : "A note with this text exists", "details" : 7 } ) );
}

// C3.1
#[ tokio::test ]
async fn the_context_hook_sees_the_call_and_reaches_the_routine()
{
  let seen = Arc::new( Mutex::new( Vec::new() ) );
  let record = seen.clone();
  let router = HttpApi::new( inc::registry() )
    .with_context( move | call |
    {
      record.lock().unwrap().push( ( call.command.to_string(), Value::Object( call.arguments.clone() ), call.method.to_string() ) );
      let caller = call.headers.get( "x-caller" ).and_then( | caller | caller.to_str().ok() ).unwrap_or( "anonymous" );
      ExecutionContext::default().with_extension( inc::Caller( caller.to_string() ) ).with_surface( "cli" )
    })
    .router();

  let whoami = inc::send( &router, "POST", "/whoami", &[ ( "x-caller", "bob" ) ], "" ).await;
  let add = inc::get( &router, "/math/add?a=1&b=2" ).await;

  assert_eq!( whoami.json(), json!( "bob via http" ) );
  assert_eq!( add.json(), json!( 3 ) );
  assert_eq!( *seen.lock().unwrap(),
  [
    ( ".whoami".to_string(), json!( {} ), "POST".to_string() ),
    ( ".math.add".to_string(), json!( { "a" : 1, "b" : 2 } ), "GET".to_string() ),
  ]);
}

// C3.2
#[ tokio::test ]
async fn async_routines_run_as_tasks()
{
  let mut registry = inc::registry();
  let later = CommandDefinition::former().name( ".later" ).description( "Answers after a moment" ).output_schema( Kind::String ).end();
  registry.register_async( &later, Box::new( | _, _ | Box::pin( async
  {
    tokio::time::sleep( Duration::from_millis( 5 ) ).await;
    Ok( OutputData::new( "later", "text" ) )
  }))).unwrap();
  let router = HttpApi::new( registry ).router();

  assert_eq!( inc::post( &router, "/later", "" ).await.json(), json!( "later" ) );
}

// C3.3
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
  let router = HttpApi::new( registry ).router();

  let clients : Vec< _ > = [ "/slow", "/slow/async" ].into_iter().map( | path |
  {
    let router = router.clone();
    tokio::spawn( async move { inc::post( &router, path, "" ).await.status } )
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

// C4.1
#[ tokio::test ]
async fn only_this_machine_and_allowed_origins_get_through()
{
  let router = HttpApi::new( inc::registry() ).with_allowed_origins( [ "https://app.example.com" ] ).router();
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
    assert_eq!( inc::send( &router, "GET", "/math/add?a=1", &[ ( "origin", origin ) ], "" ).await.status, status, "{origin}" );
  }
  assert_eq!( inc::get( &router, "/math/add?a=1" ).await.status, StatusCode::OK, "no Origin: not a browser" );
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
