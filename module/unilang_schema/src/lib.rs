//! JSON Schema (draft 2020-12) for unilang commands — the inputs, outputs and errors MCP
//! tools and OpenAPI operations describe — written from a `CommandDefinition` and read back
//! without loss.
//!
//! Standard keywords describe each value for any JSON Schema consumer; `x-unilang-*`
//! keywords carry what JSON Schema has no word for (a kind's exact text, aliases, the
//! declaration order of arguments), so every `*_schema` function has a `*_from_schema`
//! counterpart returning what it was given. `strip_extensions` removes them for consumers
//! that read standard JSON Schema only. `CommandContract` bundles one command's schemas with
//! its name and semantics as a typed descriptor for JSON or YAML.
//!
//! ```rust
//! use unilang::data::{ ArgumentDefinition, CommandDefinition, Kind };
//!
//! let definition = CommandDefinition::former()
//!   .name( ".greet" )
//!   .description( "Greets someone" )
//!   .arguments( vec![ ArgumentDefinition::former().name( "name" ).kind( Kind::String ).end() ] )
//!   .output_schema( Kind::String )
//!   .end();
//!
//! let input = unilang_schema::input_schema( definition.arguments() );
//! assert_eq!( input[ "properties" ][ "name" ][ "type" ], "string" );
//! assert_eq!( input[ "required" ], serde_json::json!( [ "name" ] ) );
//! ```

#![ warn( missing_docs, missing_debug_implementations, rust_2018_idioms ) ]

#[ cfg( feature = "enabled" ) ]
mod contract;
#[ cfg( feature = "enabled" ) ]
mod error;
#[ cfg( feature = "enabled" ) ]
mod error_schema;
#[ cfg( feature = "enabled" ) ]
mod extensions;
#[ cfg( feature = "enabled" ) ]
mod input_schema;
#[ cfg( feature = "enabled" ) ]
mod kind_schema;
#[ cfg( feature = "enabled" ) ]
mod output_schema;

#[ cfg( feature = "enabled" ) ]
pub use contract::CommandContract;
#[ cfg( feature = "enabled" ) ]
pub use error::SchemaError;
#[ cfg( feature = "enabled" ) ]
pub use error_schema::{ error_from_schema, error_schema };
#[ cfg( feature = "enabled" ) ]
pub use extensions::strip_extensions;
#[ cfg( feature = "enabled" ) ]
pub use input_schema::{ input_from_schema, input_schema };
#[ cfg( feature = "enabled" ) ]
pub use kind_schema::{ kind_from_schema, kind_schema };
#[ cfg( feature = "enabled" ) ]
pub use output_schema::{ output_from_schema, output_schema };
