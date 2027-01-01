//! Tests for where commands are served: their paths, their methods, and which are served.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Path: a name's parts, percent-encoded, with an encoded `/` or `.`, an empty part, a
//!   trailing `/`, the root, under a prefix
//! - Command: read-only, mutating, destructive, no effect; hinted DELETE, `put`, GET; CLI
//!   only, hidden, unknown
//! - Method: the one served, any other, HEAD
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect     | Input                                        | Expected                                               |
//! |------|------------|----------------------------------------------|--------------------------------------------------------|
//! | R1.1 | paths      | each path form                               | a name's parts reach it; any other form 404 `CommandNotFound` |
//! | R1.2 | methods    | each command on every method                 | its one method serves; any other 405 with `Allow`      |
//! | R1.3 | not served | CLI only, hidden, unknown                    | 404 `CommandNotFound`                                  |
//! | R1.4 | nesting    | the router under `/api`                      | commands under the prefix, nothing outside it          |

#![ cfg( feature = "enabled" ) ]

mod inc;

use axum::http::StatusCode;
use axum::Router;
use serde_json::json;
use unilang_http::HttpApi;

// R1.1
#[ tokio::test ]
async fn a_path_is_a_names_parts_and_nothing_else()
{
  let router = HttpApi::new( inc::registry() ).router();

  assert_eq!( inc::get( &router, "/math/add?a=1" ).await.json(), json!( 2 ) );
  assert_eq!( inc::get( &router, "/caf%C3%A9/menu" ).await.json(), json!( "soup" ) );
  for path in [ "/", "/math%2Fadd?a=1", "/math.add?a=1", "/%2Emath/add?a=1", "/math/add/?a=1", "/math//add?a=1", "/caf%FF/menu" ]
  {
    let reply = inc::get( &router, path ).await;

    assert_eq!( ( reply.status, reply.code() ), ( StatusCode::NOT_FOUND, json!( "UNILANG_COMMAND_NOT_FOUND" ) ), "{path}" );
  }
}

// R1.2
#[ tokio::test ]
async fn each_command_is_served_on_one_method()
{
  let router = HttpApi::new( inc::registry() ).router();
  let cases =
  [
    ( "/math/add?a=1", "GET", "" ),
    ( "/note/save", "POST", r#"{"text":"hi"}"# ),
    ( "/note/purge", "DELETE", "" ),
    ( "/note/edit", "PUT", r#"{"text":"hi"}"# ),
    ( "/note/touch", "POST", "" ),
    ( "/whoami", "POST", "" ),
  ];
  for ( path, served_on, body ) in cases
  {
    for method in [ "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD" ]
    {
      let reply = inc::send( &router, method, path, &[], body ).await;

      if method == served_on
      {
        assert_eq!( reply.status, StatusCode::OK, "{method} {path}: {}", reply.body );
      }
      else
      {
        assert_eq!( ( reply.status, reply.allow.as_deref() ), ( StatusCode::METHOD_NOT_ALLOWED, Some( served_on ) ), "{method} {path}" );
      }
    }
  }
}

// R1.3
#[ tokio::test ]
async fn commands_not_on_the_http_surface_or_hidden_arent_served()
{
  let router = HttpApi::new( inc::registry() ).router();

  for path in [ "/cli/only", "/internal", "/nope" ]
  {
    let reply = inc::get( &router, path ).await;

    assert_eq!( ( reply.status, reply.code() ), ( StatusCode::NOT_FOUND, json!( "UNILANG_COMMAND_NOT_FOUND" ) ), "{path}" );
  }
}

// R1.4
#[ tokio::test ]
async fn nested_under_a_prefix_paths_start_after_it()
{
  let app = Router::new().nest( "/api", HttpApi::new( inc::registry() ).router() );

  assert_eq!( inc::get( &app, "/api/math/add?a=1" ).await.json(), json!( 2 ) );
  assert_eq!( inc::get( &app, "/math/add?a=1" ).await.status, StatusCode::NOT_FOUND );
}
