//! JSON-RPC 2.0 replies: the error codes MCP uses, and building responses.

use serde_json::{ json, Value };

pub( crate ) const PARSE_ERROR : i64 = -32700;
pub( crate ) const INVALID_REQUEST : i64 = -32600;
pub( crate ) const METHOD_NOT_FOUND : i64 = -32601;
pub( crate ) const INVALID_PARAMS : i64 = -32602;

pub( crate ) fn success( id : &Value, result : Value ) -> Value
{
  json!( { "jsonrpc" : "2.0", "id" : id, "result" : result } )
}

pub( crate ) fn failure( id : &Value, code : i64, message : impl Into< String > ) -> Value
{
  json!( { "jsonrpc" : "2.0", "id" : id, "error" : { "code" : code, "message" : message.into() } } )
}

/// The reply to a line or body that isn't JSON: its id is unknown, so `null`.
pub( crate ) fn parse_error( error : &serde_json::Error ) -> Value
{
  failure( &Value::Null, PARSE_ERROR, format!( "Parse error: {error}" ) )
}
