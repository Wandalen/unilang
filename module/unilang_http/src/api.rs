//! `HttpApi`: which commands are served where, and how a request becomes a call and its reply.

use std::collections::HashMap;
use std::sync::Arc;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{ header, HeaderMap, HeaderValue, Method, StatusCode, Uri };
use axum::response::{ IntoResponse, Response };
use axum::routing::any;
use axum::Router;
use serde_json::{ Map, Value };
use unilang::data::{ CommandDefinition, ErrorCode, ErrorData, OutputConformance, SURFACE_HTTP };
use unilang::interpreter::ExecutionContext;
use unilang::pipeline::{ CommandResult, Pipeline };
use unilang::registry::CommandRegistry;
use crate::origin::origin_allowed;
use crate::runtime::run_json_call;
use crate::{ arguments, route, status };

type ContextHook = dyn Fn( &CallInfo< '_ > ) -> ExecutionContext + Send + Sync;

/// What the context hook knows about a call when it builds the call's `ExecutionContext`.
#[ non_exhaustive ]
#[ derive( Debug ) ]
pub struct CallInfo< 'a >
{
  /// The command's full name: `.video.cut` for the path `/video/cut`.
  pub command : &'a str,
  /// The arguments, as read from the query string or the body.
  pub arguments : &'a Map< String, Value >,
  /// The request's method.
  pub method : &'a Method,
  /// The request's headers: credentials, a trace id.
  pub headers : &'a HeaderMap,
}

/// A REST API over a command registry.
///
/// Every command exposed on the `http` surface (`SURFACE_HTTP`) and not hidden from listings
/// is served at the path made of its name's parts — `/video/cut` for `.video.cut` — on one
/// method: GET for a command declared read-only, POST for any other, or what its
/// `http_method_hint` names (GET only ever for a read-only command). GET and DELETE take the
/// arguments from the query string, POST, PUT and PATCH from a JSON object body; either way the
/// command runs as a JSON call (`Pipeline::process_json_command`), in an `ExecutionContext`
/// built by the hook given to `with_context`, on the `http` surface.
///
/// A success is 200 with the output's JSON value (`OutputSchema::output_json`) as the body.
/// A failure is the error envelope `{ code, message, details }` (`ErrorData::to_json`) with
/// its code's status (`with_status`); a path naming no command served is 404 with the
/// `CommandNotFound` envelope, a method the command isn't served on 405 with `Allow`.
pub struct HttpApi
{
  pipeline : Arc< Pipeline >,
  hook : Box< ContextHook >,
  statuses : HashMap< ErrorCode, StatusCode >,
  origins : Vec< String >,
}

impl core::fmt::Debug for HttpApi
{
  fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
  {
    f.debug_struct( "HttpApi" )
      .field( "statuses", &self.statuses )
      .field( "origins", &self.origins )
      .finish_non_exhaustive()
  }
}

impl HttpApi
{
  /// An API serving `registry`'s commands, with default contexts and statuses.
  #[ must_use ]
  pub fn new( registry : impl Into< Arc< CommandRegistry > > ) -> Self
  {
    Self
    {
      pipeline : Arc::new( Pipeline::new( registry ) ),
      hook : Box::new( | _ | ExecutionContext::default() ),
      statuses : HashMap::new(),
      origins : Vec::new(),
    }
  }

  /// Builds each call's `ExecutionContext` with `hook`: the place to resolve the caller from
  /// the headers, set a deadline or a trace id, attach extensions. The API then puts the
  /// context on the `http` surface, so the commands served and the commands run always agree.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::interpreter::ExecutionContext;
  /// use unilang::registry::CommandRegistry;
  /// use unilang_http::HttpApi;
  ///
  /// let api = HttpApi::new( CommandRegistry::new() ).with_context( | call |
  /// {
  ///   let trace = call.headers.get( "x-trace-id" ).and_then( | value | value.to_str().ok() ).unwrap_or( "untraced" );
  ///   ExecutionContext::default().with_trace_id( trace )
  /// });
  /// ```
  #[ must_use ]
  pub fn with_context( mut self, hook : impl Fn( &CallInfo< '_ > ) -> ExecutionContext + Send + Sync + 'static ) -> Self
  {
    self.hook = Box::new( hook );
    self
  }

  /// Answers errors with `code` with `status` instead of its default — a command's own error
  /// code with the status that fits it, say. The defaults: 404 for `CommandNotFound`, 400 for
  /// `ParseError` (a body that isn't a JSON object), 422 for the argument codes and any custom
  /// code, 501 for `CommandNotImplemented`, 503 for `Cancelled`, 504 for
  /// `DeadlineExceeded`, 500 for any other.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use axum::http::StatusCode;
  /// use unilang::data::ErrorCode;
  /// use unilang::registry::CommandRegistry;
  /// use unilang_http::HttpApi;
  ///
  /// let api = HttpApi::new( CommandRegistry::new() )
  ///   .with_status( ErrorCode::custom( "note.CONFLICT" ).unwrap(), StatusCode::CONFLICT );
  /// ```
  #[ must_use ]
  pub fn with_status( mut self, code : ErrorCode, status : StatusCode ) -> Self
  {
    self.statuses.insert( code, status );
    self
  }

  /// Lets pages from `origins` (`https://app.example.com`) call the API. Pages on this machine
  /// and clients sending no `Origin` always may; any other origin gets 403 (`origin_allowed`),
  /// so a page from another site can't run commands through a visitor's browser.
  #[ must_use ]
  pub fn with_allowed_origins< I >( mut self, origins : I ) -> Self
  where
    I : IntoIterator,
    I::Item : Into< String >,
  {
    self.origins.extend( origins.into_iter().map( Into::into ) );
    self
  }

  /// An axum router serving the API from its root; `Router::nest` puts it under a prefix.
  ///
  /// A call runs on the runtime — an async routine as a task, a sync one on the blocking pool
  /// (`run_json_call`) — and finishes even if the client hangs up, so a half-done command
  /// isn't cut short; a deadline set by the hook bounds it instead.
  ///
  /// # Examples
  ///
  /// ```rust,no_run
  /// # async fn serve() -> std::io::Result< () > {
  /// use unilang::registry::CommandRegistry;
  /// use unilang_http::HttpApi;
  ///
  /// let app = axum::Router::new().nest( "/api", HttpApi::new( CommandRegistry::new() ).router() );
  /// let listener = tokio::net::TcpListener::bind( "127.0.0.1:3000" ).await?;
  /// axum::serve( listener, app ).await
  /// # }
  /// ```
  pub fn router( self ) -> Router
  {
    Router::new()
      .route( "/", any( receive ) )
      .route( "/{*command}", any( receive ) )
      .with_state( Arc::new( self ) )
  }

  /// The command served at `name`, if any.
  fn served( &self, name : &str ) -> Option< CommandDefinition >
  {
    self.pipeline.registry().command( name ).filter( | definition | definition.is_exposed_on( SURFACE_HTTP ) && !definition.hidden_from_list() )
  }

  /// A finished call's response.
  fn reply( &self, definition : &CommandDefinition, result : &CommandResult ) -> Response
  {
    if !result.success
    {
      return self.error_reply( &result.error_data.clone().unwrap_or_else( || ErrorData::new( ErrorCode::InternalError, result.error.clone().unwrap_or_default() ) ) );
    }
    let Some( output ) = result.outputs.last() else
    {
      return self.error_reply( &ErrorData::new( ErrorCode::InternalError, format!( "Internal Error: {} produced no output", definition.full_name() ) ) );
    };
    match definition.output_schema().output_json( output )
    {
      Ok( value ) => json_reply( StatusCode::OK, &value ),
      Err( mismatch ) => self.error_reply( &ErrorData::new(
        ErrorCode::InternalError,
        format!( "Internal Error: {}'s output doesn't match its output schema: {mismatch}", definition.full_name() ),
      )),
    }
  }

  /// An error's response: its envelope, with its code's status.
  fn error_reply( &self, error : &ErrorData ) -> Response
  {
    let status = self.statuses.get( &error.code ).copied().unwrap_or_else( || status::default_status( &error.code ) );
    json_reply( status, &error.to_json() )
  }
}

async fn receive( State( api ) : State< Arc< HttpApi > >, method : Method, uri : Uri, headers : HeaderMap, body : Bytes ) -> Response
{
  if !origin_allowed( &headers, &api.origins )
  {
    return ( StatusCode::FORBIDDEN, "Forbidden: origin not allowed" ).into_response();
  }
  let Some( definition ) = route::command_name( uri.path() ).and_then( | name | api.served( &name ) ) else
  {
    return api.error_reply( &ErrorData::new( ErrorCode::CommandNotFound, format!( "Command Error: no command is served at '{}'", uri.path() ) ) );
  };
  let served_on = route::method( &definition );
  if method != served_on
  {
    return ( StatusCode::METHOD_NOT_ALLOWED, [ ( header::ALLOW, served_on.to_string() ) ] ).into_response();
  }
  let arguments = if route::takes_query( &method )
  {
    arguments::from_query( uri.query().unwrap_or_default(), &definition )
  }
  else
  {
    match arguments::from_body( &body )
    {
      Ok( arguments ) => arguments,
      Err( error ) => return api.error_reply( &error ),
    }
  };
  let command = definition.full_name();
  let context = ( api.hook )( &CallInfo { command : &command, arguments : &arguments, method : &method, headers : &headers } ).with_surface( SURFACE_HTTP );
  let result = run_json_call( api.pipeline.clone(), command, arguments, context ).await;
  api.reply( &definition, &result )
}

fn json_reply( status : StatusCode, body : &Value ) -> Response
{
  ( status, [ ( header::CONTENT_TYPE, HeaderValue::from_static( "application/json" ) ) ], body.to_string() ).into_response()
}
