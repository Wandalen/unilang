//! `.new` command handler
//!
//! Creates new unilang project with correct structure, preventing common mistakes.

use crate::templates::{ cargo_toml, build_rs, main_rs_minimal, main_rs_full, commands_yaml_minimal, commands_yaml_full };
use std::{ fs, path::{ Path, PathBuf } };

/// Parameters for `.new` command
#[derive( Debug )]
pub struct NewParams
{
  pub project : String,
  pub template : String,
  pub author : Option< String >,
  pub license : Option< String >,
  pub verbosity : u8,
}

impl NewParams
{
  /// Parse parameters from command arguments
  pub fn parse( args : &[ ( String, String ) ] ) -> Result< Self, String >
  {
    let mut project = None;
    let mut template = "minimal".to_string();
    let mut author = None;
    let mut license = None;
    let mut verbosity = 2u8;

    for ( key, value ) in args
    {
      match key.as_str()
      {
        "project" | "p" => project = Some( value.clone() ),
        "template" | "t" => template = value.clone(),
        "author" | "a" => author = Some( value.clone() ),
        "license" | "l" => license = Some( value.clone() ),
        "verbosity" | "v" => verbosity = validate_verbosity( value )?,
        _ => return Err( format!( "Unknown parameter: {}", key ) ),
      }
    }

    let project = project.ok_or( "Missing required parameter: project" )?;

    // Validate parameters
    validate_project_name( &project )?;
    validate_template( &template )?;

    Ok( Self { project, template, author, license, verbosity } )
  }
}

/// Validate project name
pub fn validate_project_name( name : &str ) -> Result< (), String >
{
  // Must not be empty
  if name.is_empty()
  {
    return Err( "Project name cannot be empty".to_string() );
  }

  // Length: 1-64 characters
  if name.len() > 64
  {
    return Err( "Project name too long (max 64 characters)".to_string() );
  }

  // Security: Prevent path traversal
  if name.contains( ".." ) || name.contains( "/" ) || name.contains( "\\" )
  {
    return Err( "Project name cannot contain path separators".to_string() );
  }

  // Must start with letter or underscore
  let first_char = name.chars().next().unwrap();
  if !first_char.is_ascii_alphabetic() && first_char != '_'
  {
    return Err( "Project name must start with letter or underscore".to_string() );
  }

  // Only alphanumeric, underscore, hyphen
  for ch in name.chars()
  {
    if !ch.is_ascii_alphanumeric() && ch != '_' && ch != '-'
    {
      return Err( format!( "Invalid character '{}' in project name", ch ) );
    }
  }

  Ok( () )
}

/// Validate template name
fn validate_template( template : &str ) -> Result< (), String >
{
  match template
  {
    "minimal" | "full" => Ok( () ),
    _ => Err( format!( "Unknown template '{}'. Valid: minimal, full", template ) ),
  }
}

/// Validate verbosity level
fn validate_verbosity( level : &str ) -> Result< u8, String >
{
  match level.parse::< u8 >()
  {
    Ok( n ) if n <= 5 => Ok( n ),
    Ok( n ) => Err( format!( "Verbosity must be 0-5, got {}", n ) ),
    Err( _ ) => Err( format!( "Invalid verbosity '{}', must be 0-5", level ) ),
  }
}

/// Execute `.new` command
pub fn execute( params : NewParams ) -> Result< i32, String >
{
  // Determine project path
  let project_path = PathBuf::from( &params.project );

  // Check if project already exists
  if project_path.exists()
  {
    return Err( format!( "Project directory '{}' already exists", params.project ) );
  }

  // Output based on verbosity
  if params.verbosity >= 3
  {
    eprintln!( "[INFO] Creating unilang project: {}", params.project );
    eprintln!( "[DEBUG] Validating project name..." );
    eprintln!( "[DEBUG] Project name '{}' is valid", params.project );
  }

  // Create project directory
  if params.verbosity >= 3
  {
    eprintln!( "[DEBUG] Creating directory: {}/", params.project );
  }

  fs::create_dir_all( &project_path )
    .map_err( |e| format!( "Failed to create directory: {}", e ) )?;

  // Generate Cargo.toml
  if params.verbosity >= 3
  {
    eprintln!( "[DEBUG] Generating Cargo.toml from template..." );
  }

  let cargo_toml_content = cargo_toml(
    &params.project,
    params.author.as_deref(),
    params.license.as_deref()
  );

  write_file( &project_path.join( "Cargo.toml" ), &cargo_toml_content, params.verbosity )?;

  // Generate src/main.rs
  if params.verbosity >= 3
  {
    eprintln!( "[DEBUG] Generating src/main.rs from template..." );
  }

  let src_dir = project_path.join( "src" );
  fs::create_dir_all( &src_dir )
    .map_err( |e| format!( "Failed to create src directory: {}", e ) )?;

  let main_rs_content = match params.template.as_str()
  {
    "minimal" => main_rs_minimal(),
    "full" => main_rs_full(),
    _ => main_rs_minimal(), // Default to minimal
  };

  write_file( &src_dir.join( "main.rs" ), main_rs_content, params.verbosity )?;

  // Generate build.rs
  if params.verbosity >= 3
  {
    eprintln!( "[DEBUG] Generating build.rs from template..." );
  }

  // Fix(BUG-133): Writes the build.rs that generates the registry, and names the manifest so it's found.
  // Root cause: The scaffold wrote `commands.yaml` and no build.rs, trusting unilang's own build
  // script to compile it — but that script runs for unilang, into unilang's OUT_DIR, and discovery
  // matches only `unilang.commands.yaml` and `*.commands.yaml`; `src/main.rs` also called
  // `Pipeline::new` with a static registry and `?` on a `CommandResult`, neither of which compiles.
  // Pitfall: A dependency's build script never runs for the crate depending on it; a crate that
  // includes generated code generates it in a build.rs of its own.
  write_file( &project_path.join( "build.rs" ), build_rs(), params.verbosity )?;

  // Generate unilang.commands.yaml
  if params.verbosity >= 3
  {
    eprintln!( "[DEBUG] Generating unilang.commands.yaml from template..." );
  }

  let commands_yaml_content = match params.template.as_str()
  {
    "minimal" => commands_yaml_minimal(),
    "full" => commands_yaml_full(),
    _ => commands_yaml_minimal(),
  };

  write_file( &project_path.join( "unilang.commands.yaml" ), commands_yaml_content, params.verbosity )?;

  // Output based on verbosity
  match params.verbosity
  {
    0 =>
    {
      // Silent - no output
    }
    1 =>
    {
      // Single line
      println!( "Created {}/", params.project );
    }
    2 =>
    {
      // Concise (default)
      println!( "Created project: {}/", params.project );
      println!( "  ├── Cargo.toml (unilang = \"{}\", unilang_build = \"{}\")", unilang::VERSION, unilang_build::VERSION );
      println!( "  ├── build.rs (compiles the manifest into a static registry)" );
      println!( "  ├── src/main.rs (a routine for each command)" );
      println!( "  └── unilang.commands.yaml (the commands)" );
      println!();
      println!( "Next steps:" );
      println!( "  cd {}", params.project );
      println!( "  cargo run -- .greet name::Alice" );
      println!();
      println!( "To add a command, declare it in unilang.commands.yaml and give it a routine in src/main.rs." );
      println!( "Don't add serde_yaml_ng, walkdir or phf to Cargo.toml: unilang and unilang_build bring them." );
    }
    _ =>
    {
      // Debug (3+)
      if params.verbosity >= 3
      {
        eprintln!( "✅ Created project: {}/ (4 files)", params.project );
      }
      println!( "Created project: {}/", params.project );
      println!( "  ├── Cargo.toml" );
      println!( "  ├── build.rs" );
      println!( "  ├── src/main.rs" );
      println!( "  └── unilang.commands.yaml" );
      println!();
      println!( "Next steps:" );
      println!( "  cd {}", params.project );
      println!( "  cargo run -- .greet name::Alice" );
    }
  }

  Ok( 0 ) // Success
}

/// Write file with verbosity logging
fn write_file( path : &Path, content : &str, verbosity : u8 ) -> Result< (), String >
{
  if verbosity >= 3
  {
    eprintln!( "[DEBUG] Writing: {}", path.display() );
  }

  fs::write( path, content )
    .map_err( |e| format!( "Failed to write {}: {}", path.display(), e ) )
}

