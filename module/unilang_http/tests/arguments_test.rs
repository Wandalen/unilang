//! Tests for arguments: read from the query string by kind, or from a JSON body, and the
//! ones a call refuses.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Source: query string, body
//! - Value: JSON of the kind, text, a JSON-quoted text, `null`, form-encoded characters
//! - Repetition: once, a list's items, a `multiple` argument's values, a scalar twice
//! - Body: empty, whitespace, an object, an array, `null`, a string, not JSON
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect          | Input                                           | Expected                                        |
//! |------|-----------------|-------------------------------------------------|-------------------------------------------------|
//! | A1.1 | query by kind   | a value of each kind, given once                | JSON of the kind where it is, else text         |
//! | A1.2 | query repeats   | list items, `multiple` values, a scalar twice   | arrays as a JSON call takes them; the scalar 422 |
//! | A1.3 | query refusals  | not JSON of a non-text kind, an alias, missing, rule broken | 422 with the unilang code           |
//! | A2.1 | bodies          | each body form                                  | object or nothing bound; any other 400 `ParseError` |
//! | A2.2 | body refusals   | rule broken, undeclared name, interactive argument missing | 422 with the unilang code            |

#![ cfg( feature = "enabled" ) ]

mod inc;

use axum::http::StatusCode;
use axum::Router;
use serde_json::{ json, Value };
use unilang_http::HttpApi;

/// What `.echo` bound from `query`.
async fn echo( router : &Router, query : &str ) -> Value
{
  let reply = inc::get( router, &format!( "/echo?{query}" ) ).await;
  assert_eq!( reply.status, StatusCode::OK, "{query}: {}", reply.body );
  reply.json()
}

// A1.1
#[ tokio::test ]
async fn query_values_are_json_of_their_kind_or_text()
{
  let router = HttpApi::new( inc::registry() ).router();
  let cases =
  [
    ( "count=3&name=Ann&flag=true", json!( { "count" : 3, "name" : "Ann", "flag" : true } ) ),
    ( "count=5.0", json!( { "count" : 5 } ) ),
    ( "name=5", json!( { "name" : "5" } ) ),
    ( "name=null", json!( { "name" : "null" } ) ),
    ( "name=a+b%26c", json!( { "name" : "a b&c" } ) ),
    ( "name=%22quoted%22", json!( { "name" : "quoted" } ) ),
    ( "note=null", json!( { "note" : null } ) ),
    ( "note=text", json!( { "note" : "text" } ) ),
    ( "tags=a", json!( { "tags" : [ "a" ] } ) ),
    ( "tags=%5B%22a%22%2C%22b%22%5D", json!( { "tags" : [ "a", "b" ] } ) ),
    ( "ids=1", json!( { "ids" : [ 1 ] } ) ),
    ( "ids=%5B1%2C2%5D", json!( { "ids" : [ 1, 2 ] } ) ),
  ];
  for ( query, bound ) in cases
  {
    assert_eq!( echo( &router, query ).await, bound, "{query}" );
  }
}

// A1.2
#[ tokio::test ]
async fn repeated_names_gather_into_arrays()
{
  let router = HttpApi::new( inc::registry() ).router();
  let cases =
  [
    ( "tags=a&tags=b", json!( { "tags" : [ "a", "b" ] } ) ),
    ( "ids=1&ids=2", json!( { "ids" : [ 1, 2 ] } ) ),
    ( "files=a.txt&files=c.txt", json!( { "files" : [ [ "a.txt" ], [ "c.txt" ] ] } ) ),
    ( "files=%5B%22a.txt%22%2C%22b.txt%22%5D&files=c.txt", json!( { "files" : [ [ "a.txt", "b.txt" ], [ "c.txt" ] ] } ) ),
  ];
  for ( query, bound ) in cases
  {
    assert_eq!( echo( &router, query ).await, bound, "{query}" );
  }

  let twice = inc::get( &router, "/echo?count=1&count=2" ).await;
  assert_eq!( ( twice.status, twice.code() ), ( StatusCode::UNPROCESSABLE_ENTITY, json!( "UNILANG_ARGUMENT_TYPE_MISMATCH" ) ) );
}

// A1.3
#[ tokio::test ]
async fn query_arguments_a_call_refuses_are_unprocessable()
{
  let router = HttpApi::new( inc::registry() ).router();
  let cases =
  [
    ( "/echo?count=abc", "UNILANG_ARGUMENT_TYPE_MISMATCH" ),
    ( "/echo?n=3", "UNILANG_UNKNOWN_PARAMETER" ),
    ( "/math/add", "UNILANG_ARGUMENT_MISSING" ),
    ( "/math/add?a=1&b=-1", "UNILANG_VALIDATION_RULE_FAILED" ),
  ];
  for ( uri, code ) in cases
  {
    let reply = inc::get( &router, uri ).await;

    assert_eq!( ( reply.status, reply.code() ), ( StatusCode::UNPROCESSABLE_ENTITY, json!( code ) ), "{uri}: {}", reply.body );
  }
}

// A2.1
#[ tokio::test ]
async fn a_body_is_an_object_of_arguments_or_nothing()
{
  let router = HttpApi::new( inc::registry() ).router();

  assert_eq!( inc::post( &router, "/note/save", r#"{"text":"hi"}"# ).await.json(), json!( { "id" : 1, "saved" : true } ) );
  for nothing in [ "", " \n" ]
  {
    assert_eq!( inc::post( &router, "/note/save", nothing ).await.code(), json!( "UNILANG_ARGUMENT_MISSING" ), "{nothing:?}: no arguments" );
  }
  for body in [ "[1]", "null", r#""text""#, "{ nope" ]
  {
    let reply = inc::post( &router, "/note/save", body ).await;

    assert_eq!( ( reply.status, reply.code() ), ( StatusCode::BAD_REQUEST, json!( "UNILANG_PARSE_ERROR" ) ), "{body}" );
  }
}

// A2.2
#[ tokio::test ]
async fn body_arguments_a_call_refuses_are_unprocessable()
{
  let router = HttpApi::new( inc::registry() ).router();
  let cases =
  [
    ( "/note/save", r#"{"text":""}"#, "UNILANG_VALIDATION_RULE_FAILED" ),
    ( "/note/save", r#"{"text":"hi","pinned":true}"#, "UNILANG_UNKNOWN_PARAMETER" ),
    ( "/login", "", "UNILANG_ARGUMENT_MISSING" ),
  ];
  for ( path, body, code ) in cases
  {
    let reply = inc::post( &router, path, body ).await;

    assert_eq!( ( reply.status, reply.code() ), ( StatusCode::UNPROCESSABLE_ENTITY, json!( code ) ), "{path} {body}: {}", reply.body );
  }
  let edited = inc::send( &router, "PUT", "/note/edit", &[], r#"{"text":"hi"}"# ).await;
  assert_eq!( edited.json(), json!( "edited: hi" ) );
}
