//! A command's contract: one typed descriptor holding what a caller outside the process needs.

use std::collections::BTreeMap;
use serde::{ Deserialize, Serialize };
use serde_json::Value;
use unilang::data::{ ArgumentDefinition, CommandDefinition, Effect, ErrorSchema, OutputSchema };
use crate::error::SchemaError;

/// What a caller outside the process needs to call a command: its name and version, its
/// declared semantics, and JSON Schemas of its input, output and errors.
///
/// It serializes with serde — as JSON, or as YAML for a checked-in descriptor — and reads
/// back unchanged. `arguments`, `output_schema` and `error_schema` give back the parts of the
/// `CommandDefinition` it was made from.
///
/// # Examples
///
/// ```rust
/// use unilang::data::{ CommandDefinition, Effect, Kind };
/// use unilang_schema::CommandContract;
///
/// let definition = CommandDefinition::former()
///   .name( ".video.stats" )
///   .description( "Counts frames" )
///   .effect( Effect::ReadOnly )
///   .output_schema( Kind::Integer )
///   .end();
/// let contract = CommandContract::of( &definition );
///
/// let yaml = serde_yaml_ng::to_string( &contract ).unwrap();
/// assert!( yaml.contains( "effect: read_only" ) );
/// let read : CommandContract = serde_yaml_ng::from_str( &yaml ).unwrap();
/// assert_eq!( read, contract );
/// assert_eq!( read.output_schema().unwrap(), *definition.output_schema() );
/// ```
#[ derive( Debug, Clone, PartialEq, Serialize, Deserialize ) ]
pub struct CommandContract
{
  /// The full command name, with its leading dot: `.video.stats`.
  pub name : String,
  /// What the command does.
  #[ serde( default, skip_serializing_if = "String::is_empty" ) ]
  pub description : String,
  /// The command's version.
  #[ serde( default, skip_serializing_if = "String::is_empty" ) ]
  pub version : String,
  /// What running the command does to state; `None` when it doesn't say.
  #[ serde( default, skip_serializing_if = "Option::is_none" ) ]
  pub effect : Option< Effect >,
  /// Whether running it again with the same input changes nothing more.
  #[ serde( default ) ]
  pub idempotent : bool,
  /// The surfaces it's exposed on; empty means all.
  #[ serde( default, skip_serializing_if = "Vec::is_empty" ) ]
  pub surfaces : Vec< String >,
  /// Free-form annotations, ordered by key.
  #[ serde( default, skip_serializing_if = "BTreeMap::is_empty" ) ]
  pub annotations : BTreeMap< String, String >,
  /// The arguments, as `input_schema` writes them.
  pub input : Value,
  /// The output, as `output_schema` writes it.
  pub output : Value,
  /// The declared errors, as `error_schema` writes them.
  pub errors : Value,
}

impl CommandContract
{
  /// The contract of `definition`.
  #[ must_use ]
  pub fn of( definition : &CommandDefinition ) -> Self
  {
    Self
    {
      name : definition.full_name(),
      description : definition.description().to_string(),
      version : definition.version().to_string(),
      effect : definition.effect(),
      idempotent : definition.idempotent(),
      surfaces : definition.surfaces().to_vec(),
      annotations : definition.annotations().clone(),
      input : crate::input_schema( definition.arguments() ),
      output : crate::output_schema( definition.output_schema() ),
      errors : crate::error_schema( definition.error_schema() ),
    }
  }

  /// The arguments `input` describes, in declaration order.
  ///
  /// # Errors
  ///
  /// A `SchemaError` when `input` doesn't read back (see `input_from_schema`).
  pub fn arguments( &self ) -> Result< Vec< ArgumentDefinition >, SchemaError >
  {
    crate::input_from_schema( &self.input )
  }

  /// The output schema `output` describes.
  ///
  /// # Errors
  ///
  /// A `SchemaError` when `output` doesn't read back (see `output_from_schema`).
  pub fn output_schema( &self ) -> Result< OutputSchema, SchemaError >
  {
    crate::output_from_schema( &self.output )
  }

  /// The error declarations `errors` describes.
  ///
  /// # Errors
  ///
  /// A `SchemaError` when `errors` doesn't read back (see `error_from_schema`).
  pub fn error_schema( &self ) -> Result< ErrorSchema, SchemaError >
  {
    crate::error_from_schema( &self.errors )
  }
}
