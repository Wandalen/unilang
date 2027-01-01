//! Serde Serialize/Deserialize implementations for CommandDefinition.
//!
//! Deserializing reads the entry with `unilang_types::CommandManifest`, the one reading of a
//! manifest command that the build-time generator (`unilang_build`) shares — required fields,
//! defaults, name forms and checks — so a command loaded here and one compiled into a static
//! registry from the same manifest are the same command.

use super::super::command_name::CommandName;
use super::super::version_type::VersionType;
use super::super::argument_types::ArgumentDefinition;
use unilang_types::CommandManifest;
use super::core::CommandDefinition;

impl serde::Serialize for CommandDefinition
{
  fn serialize< S >( &self, serializer : S ) -> Result< S::Ok, S::Error >
  where
    S : serde::Serializer,
  {
    use serde::ser::SerializeStruct;

    let mut state = serializer.serialize_struct( "CommandDefinition", 27 )?;

    state.serialize_field( "name", &self.name )?;
    state.serialize_field( "description", &self.description )?;
    state.serialize_field( "arguments", &self.arguments )?;
    state.serialize_field( "routine_link", &self.routine_link )?;
    state.serialize_field( "namespace", &self.namespace )?;
    state.serialize_field( "hint", &self.hint )?;
    state.serialize_field( "status", &self.status )?;
    state.serialize_field( "version", &self.version )?;
    state.serialize_field( "tags", &self.tags )?;
    state.serialize_field( "aliases", &self.aliases )?;
    state.serialize_field( "permissions", &self.permissions )?;
    state.serialize_field( "idempotent", &self.idempotent )?;
    state.serialize_field( "deprecation_message", &self.deprecation_message )?;
    state.serialize_field( "http_method_hint", &self.http_method_hint )?;
    state.serialize_field( "examples", &self.examples )?;
    state.serialize_field( "auto_help_enabled", &self.auto_help_enabled )?;
    state.serialize_field( "category", &self.category )?;
    state.serialize_field( "short_desc", &self.short_desc )?;
    state.serialize_field( "hidden_from_list", &self.hidden_from_list )?;
    state.serialize_field( "priority", &self.priority )?;
    state.serialize_field( "group", &self.group )?;
    state.serialize_field( "show_version_in_help", &self.show_version_in_help )?;
    state.serialize_field( "output_schema", &self.output_schema )?;
    state.serialize_field( "error_schema", &self.error_schema )?;
    state.serialize_field( "effect", &self.effect )?;
    state.serialize_field( "surfaces", &self.surfaces )?;
    state.serialize_field( "annotations", &self.annotations )?;

    state.end()
  }
}

impl< 'de > serde::Deserialize< 'de > for CommandDefinition
{
  fn deserialize< D >( deserializer : D ) -> Result< Self, D::Error >
  where
    D : serde::Deserializer< 'de >,
  {
    let manifest = < CommandManifest as serde::Deserialize >::deserialize( deserializer )?;
    command_from_manifest( manifest ).map_err( serde::de::Error::custom )
  }
}

/// The command a manifest entry declares. The manifest reader has already checked the name and
/// version by the rules the validated types apply, so their constructors accept them.
fn command_from_manifest( manifest : CommandManifest ) -> Result< CommandDefinition, crate::error::Error >
{
  let CommandManifest
  {
    name,
    namespace,
    description,
    arguments,
    routine_link,
    hint,
    status,
    version,
    tags,
    aliases,
    permissions,
    idempotent,
    deprecation_message,
    http_method_hint,
    examples,
    auto_help_enabled,
    category,
    short_desc,
    hidden_from_list,
    priority,
    group,
    show_version_in_help,
    output_schema,
    error_schema,
    effect,
    surfaces,
    annotations,
  } = manifest;
  Ok( CommandDefinition
  {
    name : CommandName::new( name )?,
    description,
    arguments : arguments.into_iter().map( ArgumentDefinition::from ).collect(),
    routine_link,
    namespace,
    hint,
    status,
    version : VersionType::new( version )?,
    tags,
    aliases,
    permissions,
    idempotent,
    deprecation_message,
    http_method_hint,
    examples,
    auto_help_enabled,
    category,
    short_desc,
    hidden_from_list,
    priority,
    group,
    show_version_in_help,
    output_schema,
    error_schema,
    effect,
    surfaces,
    annotations,
  })
}
