//! Tests for the JSON-RPC side of MCP: initialization, ping, and messages answered with an
//! error or not at all.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Message: request, notification, response, malformed
//! - Protocol version asked for: supported, unsupported, none
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect            | Input                                           | Expected                                     |
//! |------|-------------------|-------------------------------------------------|----------------------------------------------|
//! | P1.1 | initialize        | each version case; server info, instructions    | the version asked for if spoken, else latest |
//! | P1.2 | ping              | `ping`                                          | empty result                                 |
//! | P2.1 | no reply          | notifications, responses                        | nothing                                      |
//! | P2.2 | refused           | non-object, batch, bad version, no method, bad id | -32600, the id when usable                 |
//! | P2.3 | unknown, cursor   | unknown method; `tools/list` with a cursor      | -32601; -32602                               |

#![ cfg( feature = "enabled" ) ]

mod inc;

use serde_json::{ json, Value };
use unilang_mcp::{ McpServer, LATEST_PROTOCOL_VERSION };

fn initialize( server : &McpServer, version : Value ) -> Value
{
  let params = json!( { "protocolVersion" : version, "capabilities" : {}, "clientInfo" : { "name" : "test", "version" : "0" } } );
  server.handle( &inc::request( 1, "initialize", params ) ).unwrap()[ "result" ].clone()
}

// P1.1
#[ test ]
fn initialize_offers_a_spoken_version_and_introduces_the_server()
{
  let server = McpServer::new( inc::registry() ).with_server_info( "notes", "2.0.1" ).with_instructions( "Save before purging" );
  let cases =
  [
    ( json!( "2025-06-18" ), "2025-06-18" ),
    ( json!( "2024-11-05" ), "2024-11-05" ),
    ( json!( "1999-01-01" ), LATEST_PROTOCOL_VERSION ),
    ( Value::Null, LATEST_PROTOCOL_VERSION ),
  ];
  for ( asked, offered ) in cases
  {
    assert_eq!( initialize( &server, asked.clone() )[ "protocolVersion" ], offered, "{asked}" );
  }

  let result = initialize( &server, json!( LATEST_PROTOCOL_VERSION ) );
  assert_eq!( result[ "capabilities" ], json!( { "tools" : { "listChanged" : false } } ) );
  assert_eq!( result[ "serverInfo" ], json!( { "name" : "notes", "version" : "2.0.1" } ) );
  assert_eq!( result[ "instructions" ], "Save before purging" );
  let plain = initialize( &McpServer::new( inc::registry() ), json!( LATEST_PROTOCOL_VERSION ) );
  assert_eq!( plain[ "serverInfo" ][ "name" ], "unilang" );
  assert!( plain.get( "instructions" ).is_none() );
}

// P1.2
#[ test ]
fn ping_answers_empty()
{
  let reply = McpServer::new( inc::registry() ).handle( &inc::request( "p", "ping", Value::Null ) );

  assert_eq!( reply, Some( json!( { "jsonrpc" : "2.0", "id" : "p", "result" : {} } ) ) );
}

// P2.1
#[ test ]
fn notifications_and_responses_get_no_reply()
{
  let server = McpServer::new( inc::registry() );
  let silent =
  [
    json!( { "jsonrpc" : "2.0", "method" : "notifications/initialized" } ),
    json!( { "jsonrpc" : "2.0", "method" : "notifications/cancelled", "params" : { "requestId" : 4 } } ),
    json!( { "jsonrpc" : "2.0", "method" : "tools/call", "params" : { "name" : "tick" } } ),
    json!( { "jsonrpc" : "2.0", "id" : 3, "result" : {} } ),
    json!( { "jsonrpc" : "2.0", "id" : 3, "error" : { "code" : 1, "message" : "no" } } ),
  ];
  for message in silent
  {
    assert_eq!( server.handle( &message ), None, "{message}" );
  }
}

// P2.2, P2.3
#[ test ]
fn malformed_and_unknown_requests_get_errors()
{
  let server = McpServer::new( inc::registry() );
  let refused = | message : Value | -> ( Value, i64 )
  {
    let reply = server.handle( &message ).unwrap_or_else( || panic!( "no reply to {message}" ) );
    ( reply[ "id" ].clone(), reply[ "error" ][ "code" ].as_i64().unwrap() )
  };

  assert_eq!( refused( json!( "ping" ) ), ( Value::Null, -32600 ) );
  assert_eq!( refused( json!( [ inc::request( 1, "ping", Value::Null ) ] ) ), ( Value::Null, -32600 ) );
  assert_eq!( refused( json!( { "jsonrpc" : "1.0", "id" : 5, "method" : "ping" } ) ), ( json!( 5 ), -32600 ) );
  assert_eq!( refused( json!( { "jsonrpc" : "2.0", "id" : 5 } ) ), ( json!( 5 ), -32600 ) );
  assert_eq!( refused( json!( { "jsonrpc" : "2.0", "id" : null, "method" : "ping" } ) ), ( Value::Null, -32600 ) );
  assert_eq!( refused( json!( { "jsonrpc" : "2.0", "id" : 1.5, "method" : "ping" } ) ), ( Value::Null, -32600 ) );
  assert_eq!( refused( inc::request( "a", "resources/list", Value::Null ) ), ( json!( "a" ), -32601 ) );
  assert_eq!( refused( inc::request( 6, "tools/list", json!( { "cursor" : "next" } ) ) ), ( json!( 6 ), -32602 ) );
}
