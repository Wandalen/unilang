//! The Streamable HTTP transport (feature `http`): an axum router answering MCP on one path.

use std::sync::Arc;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{ header, HeaderMap, HeaderValue, StatusCode };
use axum::response::{ IntoResponse, Response };
use axum::routing::post;
use axum::Router;
use serde_json::Value;
use unilang_http::{ origin_allowed, run_json_call };
use crate::jsonrpc::{ parse_error, INVALID_REQUEST, PARSE_ERROR };
use crate::server::{ Call, CallInfo, McpServer, Step, SUPPORTED_PROTOCOL_VERSIONS };

impl McpServer
{
  /// Lets pages from `origins` (`https://app.example.com`) call the HTTP transport. Pages on
  /// this machine (`localhost`, `127.0.0.1`, `[::1]`) and clients sending no `Origin` always
  /// may; any other origin gets 403 (`unilang_http::origin_allowed`), so a page from another
  /// site — or one reaching a local server through DNS rebinding — can't call tools.
  #[ must_use ]
  pub fn with_allowed_origins< I >( mut self, origins : I ) -> Self
  where
    I : IntoIterator,
    I::Item : Into< String >,
  {
    self.origins.extend( origins.into_iter().map( Into::into ) );
    self
  }

  /// An axum router serving MCP's Streamable HTTP transport at `path`, statelessly: each POST
  /// carries one JSON-RPC message and gets its reply as `application/json`, or 202 when there
  /// is none. GET and DELETE get 405: there are no sessions and no server-sent stream.
  ///
  /// The context hook sees the request's headers (`CallInfo::headers`). A call runs on the
  /// runtime — an async routine as a task, a sync one on the blocking pool
  /// (`unilang_http::run_json_call`) — and finishes even if the client hangs up, since MCP
  /// says disconnecting isn't cancelling. A stateless server
  /// can't tell whose request a `notifications/cancelled` names, so it's accepted and ignored;
  /// a deadline set by the hook bounds a call instead.
  ///
  /// Refused with 403: an `Origin` not allowed (`with_allowed_origins`). With 400: an
  /// `MCP-Protocol-Version` this server doesn't speak, or a body that isn't one JSON-RPC
  /// message (with the JSON-RPC error as the body).
  ///
  /// # Examples
  ///
  /// ```rust,no_run
  /// # async fn serve() -> std::io::Result< () > {
  /// use unilang::registry::CommandRegistry;
  /// use unilang_mcp::McpServer;
  ///
  /// let router = McpServer::new( CommandRegistry::new() ).router( "/mcp" );
  /// let listener = tokio::net::TcpListener::bind( "127.0.0.1:3000" ).await?;
  /// axum::serve( listener, router ).await
  /// # }
  /// ```
  pub fn router( self, path : &str ) -> Router
  {
    Router::new().route( path, post( receive ) ).with_state( Arc::new( self ) )
  }
}

async fn receive( State( server ) : State< Arc< McpServer > >, headers : HeaderMap, body : Bytes ) -> Response
{
  if !origin_allowed( &headers, &server.origins )
  {
    return ( StatusCode::FORBIDDEN, "Forbidden: origin not allowed" ).into_response();
  }
  if let Some( version ) = headers.get( "mcp-protocol-version" )
  {
    if !version.to_str().is_ok_and( | version | SUPPORTED_PROTOCOL_VERSIONS.contains( &version ) )
    {
      return ( StatusCode::BAD_REQUEST, "Bad Request: unsupported MCP-Protocol-Version" ).into_response();
    }
  }
  let message : Value = match serde_json::from_slice( &body )
  {
    Ok( message ) => message,
    Err( error ) => return json_reply( StatusCode::BAD_REQUEST, &parse_error( &error ) ),
  };
  match server.step( &message )
  {
    Step::Reply( None ) | Step::Cancel( _ ) => StatusCode::ACCEPTED.into_response(),
    Step::Reply( Some( reply ) ) =>
    {
      // A message the server can't accept is an HTTP error too; a reply to one it did, an
      // error reply included, is 200.
      let refused = matches!( reply.pointer( "/error/code" ).and_then( Value::as_i64 ), Some( PARSE_ERROR | INVALID_REQUEST ) );
      json_reply( if refused { StatusCode::BAD_REQUEST } else { StatusCode::OK }, &reply )
    },
    Step::Call( call ) => json_reply( StatusCode::OK, &run_call( server, call, &headers ).await ),
  }
}

/// Runs a call on the runtime and builds its reply; the call finishes even when the client
/// hangs up and this handler is dropped.
async fn run_call( server : Arc< McpServer >, call : Call, headers : &HeaderMap ) -> Value
{
  let context = server.context( &CallInfo { command : &call.command, arguments : &call.arguments, headers : Some( headers ) } );
  let result = run_json_call( server.pipeline(), call.command.clone(), call.arguments.clone(), context ).await;
  server.call_reply( &call, &result )
}

fn json_reply( status : StatusCode, message : &Value ) -> Response
{
  ( status, [ ( header::CONTENT_TYPE, HeaderValue::from_static( "application/json" ) ) ], message.to_string() ).into_response()
}
