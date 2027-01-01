// T64: A typed routine returning something that isn't a command output doesn't compile, and the
// error says so, listing what is (FR-SCHEMA-6). `OutputData` carries no schema; a list's items
// need `OutputValue`.
use unilang::data::{ CommandDefinition, Kind, OutputData };
use unilang::registry::CommandRegistry;

struct Opaque;

fn main()
{
  let mut registry = CommandRegistry::new();

  let untyped = CommandDefinition::former().name( ".untyped" ).description( "Returns raw output" ).output_schema( Kind::String ).end();
  let _ = registry.register_typed( &untyped, | _command, _context | Ok( OutputData::new( "hi", "text" ) ) );

  let opaque = CommandDefinition::former().name( ".opaque" ).description( "Returns opaque items" ).output_schema( Kind::String ).end();
  let _ = registry.register_typed( &opaque, | _command, _context | Ok( vec![ Opaque ] ) );
}
