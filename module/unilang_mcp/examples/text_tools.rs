//! Serves one command as an MCP tool, over stdio or (feature `http`) Streamable HTTP.
//!
//! Over stdio, as an MCP client runs it:
//!
//! ```sh
//! printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | cargo run -q -p unilang_mcp --example text_tools
//! ```
//!
//! Over HTTP, at `http://127.0.0.1:3000/mcp`:
//!
//! ```sh
//! cargo run -q -p unilang_mcp --features http --example text_tools -- --http &
//! curl -s http://127.0.0.1:3000/mcp -H 'content-type: application/json' \
//!   -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"text.reverse","arguments":{"text":"abc"}}}'
//! ```

use unilang::data::{ ArgumentDefinition, CommandDefinition, Effect, Kind };
use unilang::registry::CommandRegistry;
use unilang::types::Value;
use unilang_mcp::McpServer;

fn main() -> std::io::Result< () >
{
  let server = McpServer::new( registry() ).with_server_info( "text-tools", "1.0.0" );
  match std::env::args().nth( 1 ).as_deref()
  {
    None => server.serve_stdio(),
    #[ cfg( feature = "http" ) ]
    Some( "--http" ) => serve_http( server ),
    Some( other ) => Err( std::io::Error::new( std::io::ErrorKind::InvalidInput, format!( "unknown option {other}: run with none for stdio, or --http (feature http)" ) ) ),
  }
}

fn registry() -> CommandRegistry
{
  let mut registry = CommandRegistry::new();
  let reverse = CommandDefinition::former()
    .name( ".text.reverse" )
    .description( "Reverses text" )
    .arguments( vec![ ArgumentDefinition::former().name( "text" ).kind( Kind::String ).description( "Text to reverse" ).end() ] )
    .output_schema( Kind::String )
    .effect( Effect::ReadOnly )
    .idempotent( true )
    .end();
  registry.register_typed( &reverse, | command, _ | match command.arguments.get( "text" )
  {
    Some( Value::String( text ) ) => Ok( text.chars().rev().collect::< String >() ),
    other => unreachable!( "arguments are verified before a routine runs: {other:?}" ),
  }).expect( "the definition is valid" );
  registry
}

#[ cfg( feature = "http" ) ]
fn serve_http( server : McpServer ) -> std::io::Result< () >
{
  tokio::runtime::Runtime::new()?.block_on( async
  {
    let listener = tokio::net::TcpListener::bind( "127.0.0.1:3000" ).await?;
    eprintln!( "MCP on http://127.0.0.1:3000/mcp" );
    axum::serve( listener, server.router( "/mcp" ) ).await
  })
}
