/// Validates version string is non-empty.
pub fn validate_version( version : &str, name : &str, file_path : &str ) -> Result< (), String >
{
  if version.is_empty()
  {
    return Err( format!(
      "In file '{file_path}': Command '{name}' has empty version. Version string cannot be empty."
    ));
  }

  Ok(())
}

/// Computes full command name from namespace and name.
/// Handles both YAML formats (per FR-REG-6):
/// - Format 1: name: ".version" (compound name with dot)
/// - Format 2: namespace: "system", name: "status" (separate, dots added)
///
/// This mirrors the logic in `generate_static_commands` for PHF key generation.
pub fn compute_full_name( namespace : &str, name : &str ) -> String
{
  if namespace.is_empty()
  {
    // If name already has dot, use as-is; otherwise add dot
    if name.starts_with( '.' )
    {
      name.to_string()
    }
    else
    {
      format!( ".{name}" )
    }
  }
  else
  {
    // Namespace present: add dot if missing
    let ns = if namespace.starts_with( '.' )
    {
      namespace.to_string()
    }
    else
    {
      format!( ".{namespace}" )
    };
    format!( "{ns}.{name}" )
  }
}

/// Parses and checks a command's `output_schema` (FR-SCHEMA-1, FR-SCHEMA-5).
///
/// Deserializes into the runtime's own `OutputSchema` (`src/data/output_schema.rs`, compiled
/// into the build script), so a build-time schema is accepted or rejected exactly as a
/// runtime-loaded one: absent or `null` is an error, every `kind` must parse with `Kind`'s
/// grammar (nothing silently becomes `String`), and the fields must fit the kind
/// (`Kind::output_fields_error`). `full_name` is used only in error messages.
pub fn parse_output_schema( full_name : &str, schema_value : &serde_yaml_ng::Value ) -> Result< crate::output_schema::OutputSchema, String >
{
  if schema_value.is_null()
  {
    return Err( format!(
      "Command '{full_name}' has no output_schema; every command must declare one, e.g. `output_schema: {{ kind: String }}`"
    ));
  }

  let schema : crate::output_schema::OutputSchema = serde_yaml_ng::from_value( schema_value.clone() )
    .map_err( | e | format!( "Command '{full_name}' has an invalid output_schema: {e}" ) )?;

  let field_names : Vec< &str > = schema.fields.iter().map( | field | field.name.as_str() ).collect();
  match schema.kind.output_fields_error( &field_names )
  {
    Some( problem ) => Err( format!( "Command '{full_name}' has a malformed output_schema: {problem}" ) ),
    None => Ok( schema ),
  }
}

/// Rejects an argument named `help`, or with the alias `help` (FR-HELP-14).
///
/// The rule is the runtime's own `reserved_parameter_problem` (`src/data/reserved_parameter.rs`,
/// compiled into the build script), so a manifest is rejected exactly when registration would
/// reject the same definition, in the same words. `full_name` is used only in the message.
pub fn check_reserved_parameters( full_name : &str, arguments : &serde_yaml_ng::Value ) -> Result< (), String >
{
  for argument in arguments.as_sequence().into_iter().flatten()
  {
    let name = argument[ "name" ].as_str().unwrap_or( "" );
    let aliases = argument[ "aliases" ].as_sequence().into_iter().flatten().filter_map( serde_yaml_ng::Value::as_str );
    if let Some( problem ) = crate::reserved_parameter::reserved_parameter_problem( name, aliases )
    {
      return Err( format!( "Command '{full_name}' {problem}" ) );
    }
  }
  Ok( () )
}

/// Validates a complete command definition.
/// This validates the FINAL `full_name` after dots are properly added.
/// Supports both YAML formats (FR-REG-6).
///
/// This is called for each command during build to ensure the From conversion
/// will not panic at runtime.
pub fn validate_command(
  name : &str,
  namespace : &str,
  version : &str,
  file_path : &str,
) -> Result< (), String >
{
  // Name must not be empty
  if name.is_empty()
  {
    return Err( format!(
      "In file '{file_path}': Command name cannot be empty"
    ));
  }

  // Validate version
  validate_version( version, name, file_path )?;

  // Compute and validate full name (after dot normalization)
  let full_name = compute_full_name( namespace, name );
  if !full_name.starts_with( '.' )
  {
    return Err( format!(
      "In file '{file_path}': Invalid command '{name}'. Final full name '{full_name}' must start with dot prefix."
    ));
  }

  Ok(())
}
