//! The description types unilang commands are declared with, shared by the runtime (`unilang`)
//! and the build-time code generator (`unilang_build`), so a manifest is read by the same rules
//! at build time and at run time.
//!
//! ## Components
//!
//! - [`Kind`] / [`FieldDefinition`] — the one recursive language describing arguments, outputs
//!   and error details, with a text form that round-trips (`Record(id:Integer,note?:String)`).
//! - [`OutputSchema`] — the shape of a command's successful result.
//! - [`ValidationRule`] — a constraint on an argument's value (`minlength:3`).
//! - [`ErrorCode`] / [`CustomCode`] / [`ErrorSchema`] / [`ErrorDefinition`] — the failures a
//!   command reports and declares.
//! - [`Effect`] and the surface names — what running a command does, and where it's exposed.
//! - [`HELP_PARAMETER`] / [`is_reserved_parameter`] — the parameter name every command shares.
//! - [`SchemaFingerprint`] / [`SchemaEncoding`] — a stable identity of a schema's shape.
//! - [`TextFormError`] — why a `Kind` or `ValidationRule` text didn't parse.
//! - [`CommandStatus`] / [`construct_full_command_name`] — a command's lifecycle stage, and
//!   the name it's registered and looked up by.
//! - [`validate_command_name_core`] and its siblings — the name, namespace and version rules.
//! - [`CommandManifest`] / [`ArgumentManifest`] / [`ArgumentAttributes`] — a manifest's
//!   command and argument entries, read by one set of rules at build time and at run time.
//! - [`storage_problem`] and its siblings — the rules registration applies to a definition,
//!   which the build-time generator applies to manifests too.
//!
//! Applications use these through `unilang::data`, which re-exports the description types;
//! only crates that read manifests without the runtime, such as `unilang_build`, depend on
//! this crate directly.
//!
//! ## Example
//!
//! ```
//! use unilang_types::{ Kind, OutputSchema };
//!
//! let kind : Kind = "List(Record(name:String,stars?:Integer))".parse().unwrap();
//! assert_eq!( kind.to_string(), "List(Record(name:String,stars?:Integer))" );
//! assert!( OutputSchema::new( kind ).kind.output_kind_error().is_none() );
//! assert!( "Strng".parse::< Kind >().is_err() );
//! ```
#![ cfg_attr( docsrs, feature( doc_auto_cfg ) ) ]
#![ doc( html_logo_url = "https://raw.githubusercontent.com/Wandalen/wTools/master/asset/img/logo_v3_hr.png" ) ]
#![ doc( html_favicon_url = "https://raw.githubusercontent.com/Wandalen/wTools/alpha/asset/img/logo_v3_hr.png" ) ]
#![ warn( missing_docs ) ]
#![ warn( missing_debug_implementations ) ]
#![ warn( rust_2018_idioms ) ]

#[ cfg( feature = "enabled" ) ]
mod text_form_error;
#[ cfg( feature = "enabled" ) ]
mod kind;
#[ cfg( feature = "enabled" ) ]
mod output_schema;
#[ cfg( feature = "enabled" ) ]
mod validation_rule;
#[ cfg( feature = "enabled" ) ]
mod error_code;
#[ cfg( feature = "enabled" ) ]
mod error_schema;
#[ cfg( feature = "enabled" ) ]
mod command_semantics;
#[ cfg( feature = "enabled" ) ]
mod reserved_parameter;
#[ cfg( feature = "enabled" ) ]
mod schema_fingerprint;
#[ cfg( feature = "enabled" ) ]
mod command_status;
#[ cfg( feature = "enabled" ) ]
mod validation_core;
#[ cfg( feature = "enabled" ) ]
mod argument_manifest;
#[ cfg( feature = "enabled" ) ]
mod command_manifest;
#[ cfg( feature = "enabled" ) ]
mod definition_rules;

#[ cfg( feature = "enabled" ) ]
pub use text_form_error::TextFormError;
#[ cfg( feature = "enabled" ) ]
pub use kind::{ Kind, FieldDefinition };
#[ cfg( feature = "enabled" ) ]
pub use output_schema::OutputSchema;
#[ cfg( feature = "enabled" ) ]
pub use validation_rule::ValidationRule;
#[ cfg( feature = "enabled" ) ]
pub use error_code::{ ErrorCode, CustomCode, CustomCodeError, RESERVED_NAMESPACE };
#[ cfg( feature = "enabled" ) ]
pub use error_schema::{ ErrorSchema, ErrorDefinition };
#[ cfg( feature = "enabled" ) ]
pub use command_semantics::{ Effect, SURFACE_CLI, SURFACE_REPL, SURFACE_MCP, SURFACE_HTTP, check_exposure };
#[ cfg( feature = "enabled" ) ]
pub use reserved_parameter::{ HELP_PARAMETER, is_reserved_parameter, reserved_parameter_problem };
#[ cfg( feature = "enabled" ) ]
pub use schema_fingerprint::{ SchemaFingerprint, SchemaEncoding };
#[ cfg( feature = "enabled" ) ]
pub use command_status::{ CommandStatus, construct_full_command_name };
#[ cfg( feature = "enabled" ) ]
pub use validation_core::
{
  validate_command_name_core,
  validate_namespace_core,
  validate_version_core,
  validate_full_name_core,
  compute_full_name_core,
  validate_command_definition_core,
};
#[ cfg( feature = "enabled" ) ]
pub use argument_manifest::{ ArgumentAttributes, ArgumentManifest };
#[ cfg( feature = "enabled" ) ]
pub use command_manifest::CommandManifest;
#[ cfg( feature = "enabled" ) ]
pub use definition_rules::{ storage_problem, argument_kind_problem, output_schema_problem, enum_default_problem };
