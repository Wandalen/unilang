//! Check for deprecated API usage

use super::CheckResult;
use std::{ fs, path::Path };
use walkdir::WalkDir;

/// Check if project uses deprecated CommandRegistry::new()
pub fn check_deprecated_api( project_path : &Path ) -> CheckResult
{
  let src_dir = project_path.join( "src" );

  if !src_dir.exists()
  {
    return CheckResult::passed();
  }

  // Walk through all .rs files in src/
  for entry in WalkDir::new( &src_dir )
    .into_iter()
    .filter_map( |e| e.ok() )
    .filter( |e| e.path().extension().map( |ext| ext == "rs" ).unwrap_or( false ) )
  {
    let content = match fs::read_to_string( entry.path() )
    {
      Ok( c ) => c,
      Err( _ ) => continue,
    };

    // Check for deprecated API
    // BUG-147 task/cargo_unilang/bug/147_check_flags_registry_new_as_deprecated.md — flags a constructor that isn't deprecated and prescribes a replacement that doesn't exist
    if content.contains( "CommandRegistry::new()" )
    {
      let relative_path = entry.path()
        .strip_prefix( project_path )
        .unwrap_or( entry.path() )
        .display()
        .to_string();

      return CheckResult::failed(
        "Deprecated API usage",
        relative_path,
        "CommandRegistry::new() is deprecated",
        "Use CommandRegistry::with_static_commands() instead",
        "https://docs.rs/unilang/latest/unilang/struct.CommandRegistry.html"
      );
    }
  }

  CheckResult::passed()
}

