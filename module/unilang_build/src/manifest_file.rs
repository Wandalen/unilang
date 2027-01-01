//! Reading one manifest file — YAML (`.yaml`, `.yml`) or JSON (`.json`) — with every entry read
//! by `unilang_types::CommandManifest`, as unilang's runtime loader reads it.

use std::path::{ Path, PathBuf };
use unilang_types::CommandManifest;
use crate::build_error::BuildError;

  /// The commands one manifest file declares, with the file they came from, so every problem
  /// found later can name it.
  #[ derive( Debug, Clone, PartialEq ) ]
  pub struct Manifest
  {
    /// The file, as given to `read_manifest`.
    pub path : PathBuf,
    /// Its commands, in file order.
    pub commands : Vec< CommandManifest >,
  }

  /// Reads the manifest at `path`: a list of command entries, in YAML for `.yaml` and `.yml`,
  /// JSON for `.json`.
  ///
  /// Each entry is read by `CommandManifest`, so it's accepted or rejected, and gets its
  /// defaults, exactly as when unilang's runtime loader reads the same file.
  ///
  /// # Errors
  ///
  /// A `BuildError` naming the file when it can't be read, has another extension, or doesn't
  /// parse — the parser's message says which entry and field.
  ///
  /// # Examples
  ///
  /// ```rust
  /// let dir = tempfile::tempdir().unwrap();
  /// let path = dir.path().join( "tools.commands.yaml" );
  /// std::fs::write( &path, "- name: .lint\n  description: Lints the crate\n  output_schema: { kind: String }\n" ).unwrap();
  ///
  /// let manifest = unilang_build::read_manifest( &path ).unwrap();
  /// assert_eq!( manifest.commands[ 0 ].full_name(), ".lint" );
  /// assert_eq!( manifest.commands[ 0 ].version, "1.0.0" );
  ///
  /// std::fs::write( &path, "- name: .lint\n  description: Lints the crate\n" ).unwrap();
  /// let error = unilang_build::read_manifest( &path ).unwrap_err();
  /// assert!( error.message().starts_with( &format!( "In file '{}'", path.display() ) ) );
  /// assert!( error.message().contains( "has no output_schema" ) );
  /// ```
  pub fn read_manifest( path : &Path ) -> Result< Manifest, BuildError >
  {
    let text = read_text( path )?;
    let commands = parse_commands( path, &text )?;
    Ok( Manifest { path : path.to_path_buf(), commands } )
  }

  /// The text of the manifest at `path`.
  pub( crate ) fn read_text( path : &Path ) -> Result< String, BuildError >
  {
    std::fs::read_to_string( path )
      .map_err( | error | BuildError::new( format!( "In file '{}': can't read it: {error}", path.display() ) ) )
  }

  /// `text`'s command entries, in the format `path`'s extension names.
  ///
  /// Names, namespaces and versions are validated here, so no static command's conversion to
  /// `CommandDefinition` can fail at run time (H27, H37).
  // Fix(BUG-122): the build reads each entry with `CommandManifest`, from the text, as the
  // runtime loader does, so required fields, defaults (`version` 1.0.0, `idempotent` true,
  // `http_method_hint` GET, partial `attributes`) and name forms can't differ between the two.
  // Root cause: the build walked an untyped YAML value with its own per-field defaults and a
  // second full-name computation, while the runtime deserialized typed definitions.
  // Pitfall: reading from a parsed `Value` instead of the text isn't the same reading — an
  // unquoted `version: 1.10` is text to the runtime but a number in a `Value`.
  // Fix(BUG-123): argument kinds, validation rules and defaults come from the runtime's own
  // `Kind`/`ValidationRule` parsers and string reading, and anything they reject fails the build.
  // Root cause: the build script mapped kind text through an 11-keyword table that turned
  // every other kind into `StaticKind::String`, never parsed validation rules, and read a
  // default only when YAML typed it as a string.
  // Pitfall: a second, hand-written reader for manifest data drifts from the runtime one in
  // silence; read through the shared types instead.
  pub( crate ) fn parse_commands( path : &Path, text : &str ) -> Result< Vec< CommandManifest >, BuildError >
  {
    let in_file = | error : &dyn core::fmt::Display | BuildError::new( format!( "In file '{}': {error}", path.display() ) );
    match path.extension().and_then( | extension | extension.to_str() )
    {
      Some( "yaml" | "yml" ) => serde_yaml_ng::from_str( text ).map_err( | error | in_file( &error ) ),
      Some( "json" ) => serde_json::from_str( text ).map_err( | error | in_file( &error ) ),
      _ => Err( in_file( &"a command manifest is .yaml, .yml or .json" ) ),
    }
  }
