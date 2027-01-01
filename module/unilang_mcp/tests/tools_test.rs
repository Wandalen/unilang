//! Tests for `tools/list`: which commands are tools, and the schemas and annotations each
//! carries.
//!
//! ## Test Matrix
//!
//! **Test Factors:**
//! - Exposure: every surface, CLI only, hidden from listings
//! - Output kind: record, integer, nullable, string
//! - Effect: read-only, mutating, destructive, none; idempotent or not
//!
//! **Test Combinations:**
//!
//! | ID   | Aspect              | Input                                 | Expected                                              |
//! |------|---------------------|---------------------------------------|-------------------------------------------------------|
//! | T1.1 | which are tools     | the fixture registry                  | exposed, listed commands, dotless, ordered by name    |
//! | T1.2 | input schema        | `math.add`: a rule, a default, alias  | standard keywords only; aliases aren't property names |
//! | T1.3 | output schema       | each output kind                      | objects as they are, any other kind under `result`    |
//! | T1.4 | annotations         | each effect and idempotence           | hints per effect; none without an effect or idempotence |

#![ cfg( feature = "enabled" ) ]

mod inc;

use serde_json::{ json, Value };
use unilang_mcp::McpServer;

fn tool( name : &str ) -> Value
{
  McpServer::new( inc::registry() ).tools().into_iter().find( | tool | tool[ "name" ] == name ).unwrap_or_else( || panic!( "no tool {name}" ) )
}

// T1.1
#[ test ]
fn tools_are_the_exposed_listed_commands()
{
  let tools = McpServer::new( inc::registry() ).tools();
  let names : Vec< &str > = tools.iter().map( | tool | tool[ "name" ].as_str().unwrap() ).collect();

  assert_eq!( names, [ "math.add", "note.purge", "note.save", "tick", "whoami" ] );
  assert_eq!( tools[ 0 ][ "description" ], "Adds two integers" );
}

// T1.2
#[ test ]
fn input_schemas_are_standard_json_schema()
{
  let schema = tool( "math.add" )[ "inputSchema" ].clone();

  assert!( jsonschema::draft202012::meta::is_valid( &schema ), "{schema}" );
  assert!( !schema.to_string().contains( "x-unilang" ), "{schema}" );
  assert_eq!( schema[ "type" ], "object" );
  assert_eq!( schema[ "required" ], json!( [ "a" ] ) );
  assert_eq!( schema[ "properties" ][ "a" ][ "description" ], "First term" );
  assert_eq!( schema[ "properties" ][ "b" ][ "minimum" ], 0 );
  assert_eq!( schema[ "properties" ][ "b" ][ "default" ], 1 );
  let validator = jsonschema::draft202012::new( &schema ).unwrap();
  assert!( validator.is_valid( &json!( { "a" : 2 } ) ) && validator.is_valid( &json!( { "a" : 2, "b" : 0 } ) ) );
  assert!( !validator.is_valid( &json!( { "a" : 2, "b" : -1 } ) ) );
  assert!( !validator.is_valid( &json!( { "first" : 2 } ) ), "a JSON call names arguments canonically" );
}

// T1.3
#[ test ]
fn output_schemas_are_objects_with_other_kinds_under_result()
{
  for tool in McpServer::new( inc::registry() ).tools()
  {
    for key in [ "inputSchema", "outputSchema" ]
    {
      assert_eq!( tool[ key ][ "type" ], "object", "{key} of {tool}" );
      assert!( jsonschema::draft202012::meta::is_valid( &tool[ key ] ), "{key} of {tool}" );
    }
  }

  let record = tool( "note.save" )[ "outputSchema" ].clone();
  assert_eq!( record[ "properties" ][ "saved" ][ "type" ], "boolean" );
  assert!( record[ "properties" ].get( "result" ).is_none() );

  let nullable = jsonschema::draft202012::new( &tool( "note.purge" )[ "outputSchema" ] ).unwrap();
  assert!( nullable.is_valid( &json!( { "result" : 3 } ) ) && nullable.is_valid( &json!( { "result" : null } ) ) );
  assert!( !nullable.is_valid( &json!( 3 ) ) && !nullable.is_valid( &json!( {} ) ) );
  assert_eq!( tool( "tick" )[ "outputSchema" ][ "properties" ][ "result" ][ "type" ], "string" );
}

// T1.4
#[ test ]
fn annotations_follow_effect_and_idempotence()
{
  assert_eq!( tool( "math.add" )[ "annotations" ], json!( { "readOnlyHint" : true } ) );
  assert_eq!( tool( "note.save" )[ "annotations" ], json!( { "readOnlyHint" : false, "destructiveHint" : false, "idempotentHint" : false } ) );
  assert_eq!( tool( "note.purge" )[ "annotations" ], json!( { "readOnlyHint" : false, "destructiveHint" : true, "idempotentHint" : true } ) );
  assert_eq!( tool( "whoami" )[ "annotations" ], json!( { "idempotentHint" : true } ) );
  assert!( tool( "tick" ).get( "annotations" ).is_none(), "with no effect declared, MCP's cautious defaults stand" );
}
