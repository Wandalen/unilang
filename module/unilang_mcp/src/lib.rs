//! An MCP server for any unilang command registry. Each command is a tool whose
//! `inputSchema`, `outputSchema` and annotations are generated from its definition; calls run
//! through the pipeline in an `ExecutionContext` the host builds. Served over stdio, or over
//! Streamable HTTP with the `http` feature.
//!
//! ```rust
//! use unilang::data::{ CommandDefinition, Effect, Kind };
//! use unilang::registry::CommandRegistry;
//! use unilang_mcp::McpServer;
//!
//! let mut registry = CommandRegistry::new();
//! let count = CommandDefinition::former()
//!   .name( ".files.count" )
//!   .description( "Counts files" )
//!   .effect( Effect::ReadOnly )
//!   .output_schema( Kind::Integer )
//!   .end();
//! registry.register_typed( &count, | _, _ | Ok( 3_i64 ) ).unwrap();
//! let server = McpServer::new( registry );
//!
//! let tools = server.tools();
//! assert_eq!( tools[ 0 ][ "name" ], "files.count" );
//! assert_eq!( tools[ 0 ][ "annotations" ][ "readOnlyHint" ], true );
//!
//! let call = serde_json::json!( { "jsonrpc" : "2.0", "id" : 1, "method" : "tools/call", "params" : { "name" : "files.count" } } );
//! assert_eq!( server.handle( &call ).unwrap()[ "result" ][ "structuredContent" ], serde_json::json!( { "result" : 3 } ) );
//! // `server.serve_stdio()` serves an MCP client that started this process.
//! ```

#![ warn( missing_docs, missing_debug_implementations, rust_2018_idioms ) ]

#[ cfg( feature = "http" ) ]
mod http;
#[ cfg( feature = "enabled" ) ]
mod jsonrpc;
#[ cfg( feature = "enabled" ) ]
mod server;
#[ cfg( feature = "enabled" ) ]
mod stdio;
#[ cfg( feature = "enabled" ) ]
mod tool;

#[ cfg( feature = "enabled" ) ]
pub use server::{ CallInfo, McpServer, LATEST_PROTOCOL_VERSION, SUPPORTED_PROTOCOL_VERSIONS };
