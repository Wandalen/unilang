//! A REST API for any unilang command registry, on axum. Each command is served at a path
//! made from its name, on a method chosen from its declared effect; its arguments come from
//! the query string or a JSON body, its output is the JSON response body, and each error code
//! is an HTTP status. Calls run through the unilang pipeline in an `ExecutionContext` the host
//! builds.
//!
//! ```rust
//! use axum::body::Body;
//! use axum::http::Request;
//! use tower::ServiceExt;
//! use unilang::data::{ ArgumentDefinition, CommandDefinition, Effect, Kind };
//! use unilang::registry::CommandRegistry;
//! use unilang_http::HttpApi;
//!
//! let mut registry = CommandRegistry::new();
//! let add = CommandDefinition::former()
//!   .name( ".math.add" )
//!   .description( "Adds two integers" )
//!   .arguments( vec!
//!   [
//!     ArgumentDefinition::former().name( "a" ).kind( Kind::Integer ).end(),
//!     ArgumentDefinition::former().name( "b" ).kind( Kind::Integer ).end(),
//!   ])
//!   .effect( Effect::ReadOnly )
//!   .output_schema( Kind::Integer )
//!   .end();
//! registry.register_typed( &add, | command, _ | Ok( command.get_integer( "a" ).unwrap_or_default() + command.get_integer( "b" ).unwrap_or_default() ) ).unwrap();
//! let router = HttpApi::new( registry ).router();
//!
//! tokio::runtime::Runtime::new().unwrap().block_on( async
//! {
//!   // Read-only, so served on GET, its arguments in the query.
//!   let response = router.oneshot( Request::get( "/math/add?a=2&b=3" ).body( Body::empty() ).unwrap() ).await.unwrap();
//!   assert_eq!( response.status(), 200 );
//!   assert_eq!( &axum::body::to_bytes( response.into_body(), usize::MAX ).await.unwrap()[ .. ], b"5" );
//! });
//! ```
//!
//! It also holds what any HTTP adapter for unilang needs — `unilang_mcp`'s Streamable HTTP
//! transport uses both: `run_json_call` runs a call on tokio without stalling the runtime, and
//! `origin_allowed` turns away pages from other sites.

#![ warn( missing_docs, missing_debug_implementations, rust_2018_idioms ) ]

#[ cfg( feature = "enabled" ) ]
mod api;
#[ cfg( feature = "enabled" ) ]
mod arguments;
#[ cfg( feature = "enabled" ) ]
mod origin;
#[ cfg( feature = "enabled" ) ]
mod route;
#[ cfg( feature = "enabled" ) ]
mod runtime;
#[ cfg( feature = "enabled" ) ]
mod status;

#[ cfg( feature = "enabled" ) ]
pub use api::{ CallInfo, HttpApi };
#[ cfg( feature = "enabled" ) ]
pub use origin::origin_allowed;
#[ cfg( feature = "enabled" ) ]
pub use runtime::run_json_call;
