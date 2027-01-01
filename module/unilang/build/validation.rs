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
/// grammar (nothing silently becomes `String`), and the kind must describe its records
/// (`Kind::output_kind_error`). `full_name` is used only in error messages.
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

  match schema.kind.output_kind_error()
  {
    Some( problem ) => Err( format!( "Command '{full_name}' has a malformed output_schema: {problem}" ) ),
    None => Ok( schema ),
  }
}

/// An argument's kind, validation rules and default, read as the runtime loader reads them.
pub struct ParsedArgument
{
  pub kind : crate::kind::Kind,
  pub validation_rules : Vec< crate::validation_rule::ValidationRule >,
  pub default : Option< String >,
}

// Fix(BUG-123): argument kinds, validation rules and defaults go through the runtime's own
// `Kind`/`ValidationRule` parsers and serde's string reading, and anything they reject fails
// the build.
// Root cause: the build script mapped kind text through an 11-keyword table that turned every
// other kind into `StaticKind::String`, never parsed validation rules, and read a default only
// when YAML typed it as a string.
// Pitfall: a second, hand-written reader for manifest data drifts from the runtime one in
// silence; compile the runtime's parser in instead (`#[path]` modules in `build/main.rs`).
/// Parses one argument's `kind`, `validation_rules` and `attributes.default`.
///
/// `kind` must parse with `Kind`'s grammar and pass `Kind::structure_error`; each rule must
/// parse as a `ValidationRule`; a default may be any YAML scalar, read as text the way the
/// runtime loader reads it (`default: false` is `"false"`). A number arrives here already
/// parsed, so it's written in canonical form (`1.50` as `1.5`); a quoted default keeps its
/// exact text. `full_name` is used only in error messages.
pub fn parse_argument( full_name : &str, argument : &serde_yaml_ng::Value ) -> Result< ParsedArgument, String >
{
  let name = argument[ "name" ].as_str().unwrap_or( "" );
  let problem = | what : &str, error : &dyn core::fmt::Display | format!( "Command '{full_name}' argument '{name}' has an invalid {what}: {error}" );

  let kind : crate::kind::Kind = serde_yaml_ng::from_value( argument[ "kind" ].clone() )
    .map_err( | error | problem( "kind", &error ) )?;
  if let Some( structure ) = kind.structure_error()
  {
    return Err( problem( "kind", &structure ) );
  }
  let validation_rules = match &argument[ "validation_rules" ]
  {
    serde_yaml_ng::Value::Null => Vec::new(),
    rules => serde_yaml_ng::from_value( rules.clone() ).map_err( | error | problem( "validation rule", &error ) )?,
  };
  let default = match &argument[ "attributes" ][ "default" ]
  {
    serde_yaml_ng::Value::Null => None,
    serde_yaml_ng::Value::String( text ) => Some( text.clone() ),
    serde_yaml_ng::Value::Bool( flag ) => Some( flag.to_string() ),
    serde_yaml_ng::Value::Number( number ) => Some( number.to_string() ),
    other => return Err( problem( "default", &format!( "expected a scalar, found {other:?}" ) ) ),
  };
  Ok( ParsedArgument { kind, validation_rules, default } )
}

/// The command fields beyond name, arguments and output schema whose values the generated
/// static command carries: listing metadata and the command's contract and semantics.
pub struct ParsedCommandFields
{
  pub short_desc : String,
  pub hidden_from_list : bool,
  pub priority : i32,
  pub group : String,
  pub error_schema : crate::error_schema::ErrorSchema,
  pub effect : Option< crate::command_semantics::Effect >,
  pub surfaces : Vec< String >,
  pub annotations : std::collections::BTreeMap< String, String >,
}

/// Reads `short_desc`, `hidden_from_list`, `priority`, `group`, `error_schema`, `effect`,
/// `surfaces` and `annotations` with the types and defaults the runtime's deserializer uses —
/// an absent or null field takes the default — and checks surfaces and annotation keys by the
/// runtime's own rules (`src/data/command_semantics.rs`, compiled into the build script).
/// `full_name` is used only in error messages.
pub fn parse_command_fields( full_name : &str, command : &serde_yaml_ng::Value ) -> Result< ParsedCommandFields, String >
{
  fn field< T : serde::de::DeserializeOwned + Default >( full_name : &str, command : &serde_yaml_ng::Value, name : &str ) -> Result< T, String >
  {
    match &command[ name ]
    {
      serde_yaml_ng::Value::Null => Ok( T::default() ),
      value => serde_yaml_ng::from_value( value.clone() ).map_err( | error | format!( "Command '{full_name}' has an invalid {name}: {error}" ) ),
    }
  }

  let fields = ParsedCommandFields
  {
    short_desc : field( full_name, command, "short_desc" )?,
    hidden_from_list : field( full_name, command, "hidden_from_list" )?,
    priority : field( full_name, command, "priority" )?,
    group : field( full_name, command, "group" )?,
    error_schema : field( full_name, command, "error_schema" )?,
    effect : field( full_name, command, "effect" )?,
    surfaces : field( full_name, command, "surfaces" )?,
    annotations : field( full_name, command, "annotations" )?,
  };
  crate::command_semantics::check_exposure( fields.surfaces.iter().map( String::as_str ), fields.annotations.keys().map( String::as_str ) )
    .map_err( | problem | format!( "Command '{full_name}': {problem}" ) )?;
  Ok( fields )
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
