//! The MCP server: initialization, tool listing and tool calls, whatever the transport.

use std::sync::Arc;
use serde_json::{ json, Map, Value };
use unilang::data::{ CommandDefinition, ErrorCode, ErrorData, OutputConformance, SURFACE_MCP };
use unilang::interpreter::ExecutionContext;
use unilang::pipeline::{ CommandResult, Pipeline };
use unilang::registry::CommandRegistry;
use crate::jsonrpc::{ failure, success, INVALID_PARAMS, INVALID_REQUEST, METHOD_NOT_FOUND };
use crate::tool;

/// The protocol version offered to a client that asks for one this server doesn't speak.
pub const LATEST_PROTOCOL_VERSION : &str = "2025-11-25";

/// The protocol versions this server speaks; a client asking for one of them gets it.
pub const SUPPORTED_PROTOCOL_VERSIONS : &[ &str ] = &[ "2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05" ];

type ContextHook = dyn Fn( &CallInfo< '_ > ) -> ExecutionContext + Send + Sync;

/// What the context hook knows about a call when it builds the call's `ExecutionContext`.
#[ non_exhaustive ]
#[ derive( Debug ) ]
pub struct CallInfo< 'a >
{
  /// The command's full name: `.video.cut` for the tool `video.cut`.
  pub command : &'a str,
  /// The arguments, as the client sent them.
  pub arguments : &'a Map< String, Value >,
  /// The HTTP request's headers — credentials, a trace id — or `None` over stdio.
  #[ cfg( feature = "http" ) ]
  pub headers : Option< &'a axum::http::HeaderMap >,
}

impl< 'a > CallInfo< 'a >
{
  pub( crate ) fn new( command : &'a str, arguments : &'a Map< String, Value > ) -> Self
  {
    Self
    {
      command,
      arguments,
      #[ cfg( feature = "http" ) ]
      headers : None,
    }
  }
}

/// A `tools/call` to run: what the transport hands back to `McpServer::run`.
#[ derive( Debug ) ]
pub( crate ) struct Call
{
  pub( crate ) id : Value,
  pub( crate ) command : String,
  pub( crate ) arguments : Map< String, Value >,
}

/// What a message asks the transport to do.
#[ derive( Debug ) ]
pub( crate ) enum Step
{
  /// Send this reply, or nothing for a notification or a response.
  Reply( Option< Value > ),
  /// Run this call, then send its reply.
  Call( Call ),
  /// Cancel the call with this request id; send nothing.
  Cancel( Value ),
}

/// An MCP server over a command registry.
///
/// Every command exposed on the `mcp` surface (`SURFACE_MCP`) and not hidden from listings
/// is a tool named after the command without its leading dot. Its `inputSchema` and
/// `outputSchema` come from the definition (`unilang_schema`, standard keywords only), its
/// annotations from the declared effect and idempotence. `tools/call` runs the command as a
/// JSON call (`Pipeline::process_json_command`) in an `ExecutionContext` built by the hook
/// given to `with_context`, on the `mcp` surface.
///
/// A failed command, including bad arguments, is a tool result with `isError` and the error
/// envelope `{ code, message, details }` as its text, so a model can read and correct it. A
/// name that isn't a tool is a JSON-RPC error. Output becomes `content` text plus
/// `structuredContent`; an output whose kind isn't an object is wrapped as `{ "result" }`.
pub struct McpServer
{
  pipeline : Arc< Pipeline >,
  name : String,
  version : String,
  instructions : Option< String >,
  hook : Box< ContextHook >,
  #[ cfg( feature = "http" ) ]
  pub( crate ) origins : Vec< String >,
}

impl core::fmt::Debug for McpServer
{
  fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
  {
    f.debug_struct( "McpServer" )
      .field( "name", &self.name )
      .field( "version", &self.version )
      .field( "instructions", &self.instructions )
      .finish_non_exhaustive()
  }
}

impl McpServer
{
  /// A server for `registry`'s commands, introducing itself as `unilang` at this crate's
  /// version, with default contexts.
  #[ must_use ]
  pub fn new( registry : impl Into< Arc< CommandRegistry > > ) -> Self
  {
    Self
    {
      pipeline : Arc::new( Pipeline::new( registry ) ),
      name : "unilang".to_string(),
      version : env!( "CARGO_PKG_VERSION" ).to_string(),
      instructions : None,
      hook : Box::new( | _ | ExecutionContext::default() ),
      #[ cfg( feature = "http" ) ]
      origins : Vec::new(),
    }
  }

  /// Sets the `serverInfo` the server introduces itself with.
  #[ must_use ]
  pub fn with_server_info( mut self, name : impl Into< String >, version : impl Into< String > ) -> Self
  {
    self.name = name.into();
    self.version = version.into();
    self
  }

  /// Sets the `instructions` a client may show its model: how the tools fit together.
  #[ must_use ]
  pub fn with_instructions( mut self, instructions : impl Into< String > ) -> Self
  {
    self.instructions = Some( instructions.into() );
    self
  }

  /// Builds each call's `ExecutionContext` with `hook`: the place to resolve the caller, set a
  /// deadline or a trace id, attach extensions. The server then puts the context on the `mcp`
  /// surface, so a tool list and its calls always agree. Over stdio it also gives each call its
  /// own cancellation, replacing any the hook set, for `notifications/cancelled` to trigger
  /// without reaching other calls; elsewhere the hook's cancellation stands.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::interpreter::ExecutionContext;
  /// use unilang::registry::CommandRegistry;
  /// use unilang_mcp::McpServer;
  ///
  /// let server = McpServer::new( CommandRegistry::new() )
  ///   .with_context( | call | ExecutionContext::default().with_trace_id( format!( "mcp:{}", call.command ) ) );
  /// ```
  #[ must_use ]
  pub fn with_context( mut self, hook : impl Fn( &CallInfo< '_ > ) -> ExecutionContext + Send + Sync + 'static ) -> Self
  {
    self.hook = Box::new( hook );
    self
  }

  /// The `tools/list` entries, ordered by name.
  #[ must_use ]
  pub fn tools( &self ) -> Vec< Value >
  {
    let mut definitions : Vec< CommandDefinition > = self.pipeline.registry().commands().into_values().filter( tool::is_tool ).collect();
    definitions.sort_by_key( CommandDefinition::full_name );
    definitions.iter().map( tool::tool_entry ).collect()
  }

  /// Answers one JSON-RPC message, running a `tools/call` to the end on this thread; `None`
  /// for a message that gets no reply, a notification or a response. Transports call it, or
  /// a host routing MCP messages itself.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::registry::CommandRegistry;
  /// use unilang_mcp::McpServer;
  ///
  /// let server = McpServer::new( CommandRegistry::new() );
  /// let ping = serde_json::json!( { "jsonrpc" : "2.0", "id" : 1, "method" : "ping" } );
  /// assert_eq!( server.handle( &ping ).unwrap()[ "result" ], serde_json::json!( {} ) );
  /// ```
  #[ must_use ]
  pub fn handle( &self, message : &Value ) -> Option< Value >
  {
    match self.step( message )
    {
      Step::Reply( reply ) => reply,
      Step::Cancel( _ ) => None,
      Step::Call( call ) =>
      {
        let context = self.context( &CallInfo::new( &call.command, &call.arguments ) );
        Some( self.run( &call, context ) )
      },
    }
  }

  #[ cfg( feature = "http" ) ]
  pub( crate ) fn pipeline( &self ) -> Arc< Pipeline >
  {
    self.pipeline.clone()
  }

  /// The context a call runs in: the hook's, on the `mcp` surface.
  pub( crate ) fn context( &self, info : &CallInfo< '_ > ) -> ExecutionContext
  {
    ( self.hook )( info ).with_surface( SURFACE_MCP )
  }

  /// Reads one message and says what to do about it.
  pub( crate ) fn step( &self, message : &Value ) -> Step
  {
    let Some( object ) = message.as_object() else
    {
      let reason = if message.is_array() { "Invalid Request: batches aren't supported" } else { "Invalid Request: a message is a JSON object" };
      return Step::Reply( Some( failure( &Value::Null, INVALID_REQUEST, reason ) ) );
    };
    let id = object.get( "id" );
    if object.get( "jsonrpc" ).and_then( Value::as_str ) != Some( "2.0" )
    {
      return Step::Reply( Some( failure( id.unwrap_or( &Value::Null ), INVALID_REQUEST, "Invalid Request: 'jsonrpc' must be \"2.0\"" ) ) );
    }
    let params = object.get( "params" );
    match ( object.get( "method" ).and_then( Value::as_str ), id )
    {
      // A response to a request of ours: this server sends none, so there's nothing to match.
      ( None, Some( _ ) ) if object.contains_key( "result" ) || object.contains_key( "error" ) => Step::Reply( None ),
      ( None, id ) => Step::Reply( Some( failure( id.unwrap_or( &Value::Null ), INVALID_REQUEST, "Invalid Request: no 'method'" ) ) ),
      ( Some( "notifications/cancelled" ), None ) => params
        .and_then( | params | params.get( "requestId" ) )
        .map_or( Step::Reply( None ), | request | Step::Cancel( request.clone() ) ),
      ( Some( _ ), None ) => Step::Reply( None ),
      ( Some( _ ), Some( id ) ) if !( id.is_string() || id.is_i64() || id.is_u64() ) =>
        Step::Reply( Some( failure( &Value::Null, INVALID_REQUEST, "Invalid Request: 'id' must be a string or an integer" ) ) ),
      ( Some( method ), Some( id ) ) => self.request( id, method, params ),
    }
  }

  fn request( &self, id : &Value, method : &str, params : Option< &Value > ) -> Step
  {
    let reply = match method
    {
      "initialize" => success( id, self.initialize( params ) ),
      "ping" => success( id, json!( {} ) ),
      // This server never pages, so it never hands out a cursor to come back with.
      "tools/list" if params.and_then( | params | params.get( "cursor" ) ).is_some() => failure( id, INVALID_PARAMS, "Invalid params: unknown cursor" ),
      "tools/list" => success( id, json!( { "tools" : self.tools() } ) ),
      "tools/call" => return self.call( id, params ),
      _ => failure( id, METHOD_NOT_FOUND, format!( "Method not found: {method}" ) ),
    };
    Step::Reply( Some( reply ) )
  }

  fn initialize( &self, params : Option< &Value > ) -> Value
  {
    let requested = params.and_then( | params | params.get( "protocolVersion" ) ).and_then( Value::as_str );
    let version = requested.filter( | version | SUPPORTED_PROTOCOL_VERSIONS.contains( version ) ).unwrap_or( LATEST_PROTOCOL_VERSION );
    let mut result = json!(
    {
      "protocolVersion" : version,
      "capabilities" : { "tools" : { "listChanged" : false } },
      "serverInfo" : { "name" : self.name, "version" : self.version },
    });
    if let Some( instructions ) = &self.instructions
    {
      result[ "instructions" ] = json!( instructions );
    }
    result
  }

  fn call( &self, id : &Value, params : Option< &Value > ) -> Step
  {
    let invalid = | reason : String | Step::Reply( Some( failure( id, INVALID_PARAMS, reason ) ) );
    let Some( name ) = params.and_then( | params | params.get( "name" ) ).and_then( Value::as_str ) else
    {
      return invalid( "Invalid params: 'name' must name a tool".to_string() );
    };
    let arguments = match params.and_then( | params | params.get( "arguments" ) )
    {
      None | Some( Value::Null ) => Map::new(),
      Some( Value::Object( arguments ) ) => arguments.clone(),
      Some( _ ) => return invalid( "Invalid params: 'arguments' must be an object".to_string() ),
    };
    let command = tool::command_name( name );
    match self.pipeline.registry().command( &command )
    {
      Some( definition ) if tool::is_tool( &definition ) => Step::Call( Call { id : id.clone(), command, arguments } ),
      _ => invalid( format!( "Unknown tool: {name}" ) ),
    }
  }

  /// Runs a call to the end on this thread and builds its reply.
  pub( crate ) fn run( &self, call : &Call, context : ExecutionContext ) -> Value
  {
    self.call_reply( call, &self.pipeline.process_json_command( &call.command, &call.arguments, context ) )
  }

  /// A finished call's reply.
  pub( crate ) fn call_reply( &self, call : &Call, result : &CommandResult ) -> Value
  {
    success( &call.id, self.tool_result( &call.command, result ) )
  }

  /// A command's result as a `CallToolResult`.
  fn tool_result( &self, command : &str, result : &CommandResult ) -> Value
  {
    if !result.success
    {
      let envelope = result.error_data.as_ref().map_or_else(
        || ErrorData::new( ErrorCode::InternalError, result.error.clone().unwrap_or_default() ).to_json(),
        ErrorData::to_json,
      );
      return error_result( &envelope );
    }
    let ( Some( definition ), Some( output ) ) = ( self.pipeline.registry().command( command ), result.outputs.last() ) else
    {
      return internal_error( format!( "{command} produced no output" ) );
    };
    match definition.output_schema().output_json( output )
    {
      Ok( value ) => json!(
      {
        "content" : [ { "type" : "text", "text" : output.content } ],
        "structuredContent" : tool::structured( &definition.output_schema().kind, value ),
      }),
      Err( mismatch ) => internal_error( format!( "{command}'s output doesn't match its output schema: {mismatch}" ) ),
    }
  }
}

/// A `CallToolResult` reporting an error: the envelope as text, for the model to read.
pub( crate ) fn error_result( envelope : &Value ) -> Value
{
  json!( { "content" : [ { "type" : "text", "text" : envelope.to_string() } ], "isError" : true } )
}

pub( crate ) fn internal_error( message : String ) -> Value
{
  error_result( &ErrorData::new( ErrorCode::InternalError, message ).to_json() )
}
