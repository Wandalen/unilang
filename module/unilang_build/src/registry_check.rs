//! The checks a set of manifests must pass before a registry is generated from them: every
//! command by the definition rules registration applies, and no name defined twice.

use std::collections::HashMap;
use std::path::Path;
use unilang_types::CommandManifest;
use crate::build_error::BuildError;
use crate::manifest_file::Manifest;

  /// Checks every command in `manifests` by registration's rules, in registration's order, and
  /// rejects a full name defined twice (Task 085 Item #3: no silent overwrite) — naming the
  /// file holding the command, or both files.
  // Fix(BUG-129): each problem names the manifest holding the command — both, for a duplicate.
  // Root cause: commands from every discovered file were merged into one list before checking,
  // and every diagnostic named `unilang.commands.yaml`, whichever file the command came from.
  // Pitfall: when merging inputs from several files, keep each item's origin until the last
  // diagnostic is written — a merged list can't explain itself.
  pub( crate ) fn check_manifests( manifests : &[ Manifest ] ) -> Result< (), BuildError >
  {
    let mut defined : HashMap< String, ( &Path, usize ) > = HashMap::new();
    for manifest in manifests
    {
      for ( index, command ) in manifest.commands.iter().enumerate()
      {
        let full_name = command.full_name();
        if let Some( problem ) = definition_problem( command, &full_name )
        {
          return Err( BuildError::new( format!( "In file '{}': {problem}", manifest.path.display() ) ) );
        }
        if let Some( ( first_path, first_index ) ) = defined.get( &full_name )
        {
          return Err( BuildError::new( format!(
            "Command '{full_name}' is defined twice: command {} in file '{}' and command {} in file '{}'. Every command needs its own name.",
            first_index + 1,
            first_path.display(),
            index + 1,
            manifest.path.display(),
          )));
        }
        defined.insert( full_name, ( &manifest.path, index ) );
      }
    }
    Ok( () )
  }

  /// The first rule registration would reject `command` for, in its words: an argument taking
  /// several values without `List` storage (Task 085 Item #5, the wplan data-loss pattern), a
  /// reserved argument name (FR-HELP-14), a malformed argument kind, a malformed output schema
  /// (FR-SCHEMA-5), an `Enum` default outside its choices. Names, namespaces, versions and
  /// surfaces were checked when the manifest was read.
  fn definition_problem( command : &CommandManifest, full_name : &str ) -> Option< String >
  {
    let arguments = &command.arguments;
    arguments.iter().find_map( | argument | unilang_types::storage_problem( &command.name, &argument.name, &argument.kind, argument.attributes.multiple ) )
      .or_else( || arguments.iter().find_map( | argument |
      {
        unilang_types::reserved_parameter_problem( &argument.name, argument.aliases.iter().map( String::as_str ) )
          .map( | problem | format!( "Command '{full_name}' {problem}" ) )
      }))
      .or_else( || arguments.iter().find_map( | argument | unilang_types::argument_kind_problem( full_name, &argument.name, &argument.kind ) ) )
      .or_else( || unilang_types::output_schema_problem( full_name, &command.output_schema.kind ) )
      .or_else( || arguments.iter().find_map( | argument | unilang_types::enum_default_problem( full_name, &argument.name, &argument.kind, &argument.attributes ) ) )
  }
