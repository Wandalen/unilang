//! A command as an MCP tool: its name, schemas and annotations.

use serde_json::{ json, Map, Value };
use unilang::data::{ CommandDefinition, Effect, Kind, OutputSchema, SURFACE_MCP };
use unilang_schema::strip_extensions;

/// A command's tool name: its full name without the leading dot, `video.cut` for `.video.cut`.
/// MCP allows dots in tool names, and dropping only the prefix keeps every name distinct.
pub( crate ) fn tool_name( definition : &CommandDefinition ) -> String
{
  let full_name = definition.full_name();
  full_name.strip_prefix( '.' ).unwrap_or( &full_name ).to_string()
}

/// The command a tool name stands for.
pub( crate ) fn command_name( tool : &str ) -> String
{
  format!( ".{tool}" )
}

/// Whether a command is a tool: exposed on the `mcp` surface and listed. Help companions and
/// other commands hidden from listings aren't.
pub( crate ) fn is_tool( definition : &CommandDefinition ) -> bool
{
  definition.is_exposed_on( SURFACE_MCP ) && !definition.hidden_from_list()
}

/// The `tools/list` entry for a command. Schemas carry standard keywords only: the
/// `x-unilang-*` extras would cost a model tokens and offer aliases a JSON call doesn't take.
pub( crate ) fn tool_entry( definition : &CommandDefinition ) -> Value
{
  let mut tool = Map::new();
  tool.insert( "name".to_string(), json!( tool_name( definition ) ) );
  if !definition.description().is_empty()
  {
    tool.insert( "description".to_string(), json!( definition.description() ) );
  }
  tool.insert( "inputSchema".to_string(), strip_extensions( &unilang_schema::input_schema( definition.arguments() ) ) );
  tool.insert( "outputSchema".to_string(), output_schema( definition.output_schema() ) );
  if let Some( annotations ) = annotations( definition )
  {
    tool.insert( "annotations".to_string(), annotations );
  }
  Value::Object( tool )
}

/// MCP's `structuredContent` is a JSON object, so an output of any other kind goes under
/// `result`.
fn wraps( kind : &Kind ) -> bool
{
  !matches!( kind, Kind::Record( _ ) | Kind::Object | Kind::Map( .. ) )
}

fn output_schema( output : &OutputSchema ) -> Value
{
  let schema = strip_extensions( &unilang_schema::output_schema( output ) );
  if wraps( &output.kind )
  {
    json!( { "type" : "object", "properties" : { "result" : schema }, "required" : [ "result" ], "additionalProperties" : false } )
  }
  else
  {
    schema
  }
}

/// An output value as `structuredContent`, matching the tool's `outputSchema`.
pub( crate ) fn structured( kind : &Kind, value : Value ) -> Value
{
  if wraps( kind )
  {
    json!( { "result" : value } )
  }
  else
  {
    value
  }
}

/// Tool annotations from the declared effect and idempotence. With no effect declared, the
/// hints MCP defaults conservatively — not read-only, maybe destructive — stay unset.
fn annotations( definition : &CommandDefinition ) -> Option< Value >
{
  let mut hints = Map::new();
  match definition.effect()
  {
    Some( Effect::ReadOnly ) =>
    {
      hints.insert( "readOnlyHint".to_string(), Value::Bool( true ) );
    },
    Some( effect ) =>
    {
      hints.insert( "readOnlyHint".to_string(), Value::Bool( false ) );
      hints.insert( "destructiveHint".to_string(), Value::Bool( effect == Effect::Destructive ) );
      hints.insert( "idempotentHint".to_string(), Value::Bool( definition.idempotent() ) );
    },
    None if definition.idempotent() =>
    {
      hints.insert( "idempotentHint".to_string(), Value::Bool( true ) );
    },
    None => {},
  }
  ( !hints.is_empty() ).then_some( Value::Object( hints ) )
}
