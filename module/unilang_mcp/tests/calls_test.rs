//! Tests for `tools/call`: results, errors, what isn't a tool, and the context a call runs in.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Outcome: output, bad arguments, declared error, output contradicting its schema
//! - Name: a tool, unknown, CLI only, hidden, the command's dotted name
//! - Context: default, built by a hook
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect               | Input                                    | Expected                                            |
//! |------|----------------------|------------------------------------------|-----------------------------------------------------|
//! | C1.1 | results              | a call per output kind                   | text content plus `structuredContent` its schema accepts |
//! | C1.2 | bad output           | integer schema, text output              | tool error `UNILANG_INTERNAL_ERROR`                 |
//! | C2.1 | bad arguments        | missing, interactive missing, mistyped, rule broken, alias | tool error naming the unilang code |
//! | C2.2 | declared error       | `note.save` refusing                     | tool error envelope with code, message, details     |
//! | C3.1 | not a tool           | unknown, hidden, CLI only, dotted, bad params | JSON-RPC error -32602                          |
//! | C4.1 | context              | hook resolving a caller, setting a surface | routine sees the caller on the `mcp` surface      |

#![ cfg( feature = "enabled" ) ]

mod inc;

use std::sync::{ Arc, Mutex };
use serde_json::{ json, Value };
use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, Kind, OutputData };
use unilang::interpreter::ExecutionContext;
use unilang_mcp::McpServer;

fn call_result( server : &McpServer, tool : &str, arguments : Value ) -> Value
{
  let reply = server.handle( &inc::call( 1, tool, arguments ) ).unwrap();
  assert_eq!( reply[ "id" ], 1, "{reply}" );
  reply[ "result" ].clone()
}

/// A tool error's envelope, read back from its text.
fn envelope( result : &Value ) -> Value
{
  assert_eq!( result[ "isError" ], true, "{result}" );
  assert!( result.get( "structuredContent" ).is_none(), "{result}" );
  serde_json::from_str( result[ "content" ][ 0 ][ "text" ].as_str().unwrap() ).unwrap()
}

// C1.1
#[ test ]
fn results_carry_text_and_structured_content_their_schema_accepts()
{
  let server = McpServer::new( inc::registry() );
  let cases =
  [
    ( "math.add", json!( { "a" : 2 } ), "3", json!( { "result" : 3 } ) ),
    ( "math.add", json!( { "a" : 2, "b" : 5.0 } ), "7", json!( { "result" : 7 } ) ),
    ( "note.save", json!( { "text" : "hi" } ), r#"{"id":1,"saved":true}"#, json!( { "id" : 1, "saved" : true } ) ),
    ( "note.purge", Value::Null, "3", json!( { "result" : 3 } ) ),
    ( "tick", json!( {} ), "tock", json!( { "result" : "tock" } ) ),
  ];
  for ( tool, arguments, text, structured ) in cases
  {
    let result = call_result( &server, tool, arguments );

    assert_eq!( result[ "content" ], json!( [ { "type" : "text", "text" : text } ] ), "{tool}" );
    assert_eq!( result[ "structuredContent" ], structured, "{tool}" );
    assert!( result.get( "isError" ).is_none(), "{tool}" );
    let listed = server.tools().into_iter().find( | listed | listed[ "name" ] == tool ).unwrap();
    assert!( jsonschema::draft202012::new( &listed[ "outputSchema" ] ).unwrap().is_valid( &structured ), "{tool}" );
  }
}

// C1.2
#[ test ]
fn output_contradicting_its_schema_is_an_internal_error()
{
  let mut registry = inc::registry();
  let broken = CommandDefinition::former().name( ".broken" ).description( "Says it counts" ).output_schema( Kind::Integer ).end();
  registry.register_with_routine( &broken, Box::new( | _, _ | Ok( OutputData::new( "many", "text" ) ) ) ).unwrap();

  let envelope = envelope( &call_result( &McpServer::new( registry ), "broken", json!( {} ) ) );

  assert_eq!( envelope[ "code" ], "UNILANG_INTERNAL_ERROR", "{envelope}" );
}

// C2.1
#[ test ]
fn bad_arguments_are_tool_errors_a_model_can_correct()
{
  let mut registry = inc::registry();
  let token = ArgumentDefinition::former().name( "token" ).kind( Kind::String ).attributes( ArgumentAttributes { interactive : true, sensitive : true, ..Default::default() } ).end();
  let login = CommandDefinition::former().name( ".login" ).description( "Logs in" ).arguments( vec![ token ] ).output_schema( Kind::String ).end();
  registry.register_typed( &login, | _, _ | Ok( "welcome" ) ).unwrap();
  let server = McpServer::new( registry );
  let login = envelope( &call_result( &server, "login", json!( {} ) ) );
  assert_eq!( login[ "code" ], "UNILANG_ARGUMENT_MISSING", "no one to prompt for an interactive argument (FR-MCP-4): {login}" );
  let cases =
  [
    ( json!( {} ), "UNILANG_ARGUMENT_MISSING" ),
    ( json!( { "a" : "two" } ), "UNILANG_ARGUMENT_TYPE_MISMATCH" ),
    ( json!( { "a" : 2.5 } ), "UNILANG_ARGUMENT_TYPE_MISMATCH" ),
    ( json!( { "a" : 2, "b" : -1 } ), "UNILANG_VALIDATION_RULE_FAILED" ),
    ( json!( { "first" : 2 } ), "UNILANG_UNKNOWN_PARAMETER" ),
  ];
  for ( arguments, code ) in cases
  {
    let envelope = envelope( &call_result( &server, "math.add", arguments.clone() ) );

    assert_eq!( envelope[ "code" ], code, "{arguments}: {envelope}" );
    assert!( envelope[ "message" ].as_str().is_some_and( | message | !message.is_empty() ), "{envelope}" );
  }
}

// C2.2
#[ test ]
fn declared_errors_arrive_whole()
{
  let envelope = envelope( &call_result( &McpServer::new( inc::registry() ), "note.save", json!( { "text" : "taken" } ) ) );

  assert_eq!( envelope, json!( { "code" : "note.CONFLICT", "message" : "A note with this text exists", "details" : 7 } ) );
}

// C3.1
#[ test ]
fn names_that_arent_tools_are_protocol_errors()
{
  let server = McpServer::new( inc::registry() );
  let refusals =
  [
    inc::call( 1, "nope", json!( {} ) ),
    inc::call( 1, "internal", json!( {} ) ),
    inc::call( 1, "cli.only", json!( {} ) ),
    inc::call( 1, ".tick", json!( {} ) ),
    inc::request( 1, "tools/call", json!( { "arguments" : {} } ) ),
    inc::request( 1, "tools/call", json!( { "name" : "tick", "arguments" : [ 1 ] } ) ),
  ];
  for request in refusals
  {
    let reply = server.handle( &request ).unwrap();

    assert_eq!( reply[ "error" ][ "code" ], -32602, "{request}: {reply}" );
    assert_eq!( reply[ "id" ], 1 );
  }
}

// C4.1
#[ test ]
fn the_context_hook_sees_the_call_and_reaches_the_routine()
{
  let seen = Arc::new( Mutex::new( Vec::new() ) );
  let record = seen.clone();
  let server = McpServer::new( inc::registry() ).with_context( move | call |
  {
    record.lock().unwrap().push( ( call.command.to_string(), Value::Object( call.arguments.clone() ) ) );
    ExecutionContext::default().with_extension( inc::Caller( "alice".into() ) ).with_surface( "cli" )
  });

  let result = call_result( &server, "whoami", json!( {} ) );

  assert_eq!( result[ "structuredContent" ], json!( { "result" : "alice via mcp" } ) );
  assert_eq!( *seen.lock().unwrap(), [ ( ".whoami".to_string(), json!( {} ) ) ] );
  assert_eq!( call_result( &McpServer::new( inc::registry() ), "whoami", json!( {} ) )[ "content" ][ 0 ][ "text" ], "nobody via mcp" );
}
