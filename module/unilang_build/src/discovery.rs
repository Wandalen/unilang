//! Which files are command manifests, and which paths cargo must watch to rerun the build when
//! one changes or a new one appears.

use std::path::{ Path, PathBuf };
use crate::build_error::BuildError;

  /// Directory names never searched below a discovery root: test and example data, build
  /// output, and hidden directories (`.git`, `.github`, ...).
  const SKIPPED_DIRECTORIES : &[ &str ] = &[ "tests", "test_data", "examples", "target" ];

  // Fix(BUG-126): manifests are chosen by name, below roots with build output and hidden
  // directories skipped, and no directory holding the build output is watched.
  // Root cause: discovery parsed every `.yaml`/`.yml`/`.json` file under the root — CI
  // workflows, `package.json`, cargo's own JSON in `target/` — and watched the root itself,
  // which the build writes into, so every build reran the script.
  // Pitfall: never declare a directory holding your own build output as a `rerun-if-changed`
  // input — the build then invalidates itself.
  /// Whether `file_name` names a command manifest: `unilang.commands.yaml`, or any
  /// `*.commands.yaml`, `*.commands.yml` or `*.commands.json`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang_build::is_manifest_name;
  ///
  /// assert!( is_manifest_name( "unilang.commands.yaml" ) );
  /// assert!( is_manifest_name( "tools.commands.json" ) );
  /// assert!( !is_manifest_name( "package.json" ) );
  /// assert!( !is_manifest_name( "ci.yml" ) );
  /// ```
  #[ must_use ]
  pub fn is_manifest_name( file_name : &str ) -> bool
  {
    [ ".commands.yaml", ".commands.yml", ".commands.json" ].iter().any( | suffix | file_name.len() > suffix.len() && file_name.ends_with( suffix ) )
  }

  /// The manifests under `roots`, sorted, so the generated registry doesn't depend on directory
  /// order: files named as `is_manifest_name` says, outside `tests`, `test_data`, `examples`,
  /// `target` and hidden directories below each root. A root is searched even when its own name
  /// is one of those — naming it is asking for it.
  ///
  /// # Errors
  ///
  /// A `BuildError` when a root doesn't exist or a directory under it can't be read — a
  /// manifest there would otherwise be left out without a word.
  ///
  /// # Examples
  ///
  /// ```rust
  /// let dir = tempfile::tempdir().unwrap();
  /// for file in [ "unilang.commands.yaml", "cli/tools.commands.json", "ci.yml", "target/debug/x.commands.json", ".github/a.commands.yaml" ]
  /// {
  ///   let path = dir.path().join( file );
  ///   std::fs::create_dir_all( path.parent().unwrap() ).unwrap();
  ///   std::fs::write( path, "[]" ).unwrap();
  /// }
  ///
  /// let found = unilang_build::discover_manifests( &[ dir.path().to_path_buf() ] ).unwrap();
  /// assert_eq!( found, vec![ dir.path().join( "cli/tools.commands.json" ), dir.path().join( "unilang.commands.yaml" ) ] );
  /// ```
  pub fn discover_manifests( roots : &[ PathBuf ] ) -> Result< Vec< PathBuf >, BuildError >
  {
    let mut found = Vec::new();
    for root in roots
    {
      if !root.exists()
      {
        return Err( BuildError::new( format!( "Discovery path '{}' doesn't exist", root.display() ) ) );
      }
      let entries = walkdir::WalkDir::new( root ).into_iter().filter_entry( | entry | entry.depth() == 0 || !is_skipped_directory( entry ) );
      for entry in entries
      {
        let entry = entry.map_err( | error | BuildError::new( format!( "Can't search '{}' for command manifests: {error}", root.display() ) ) )?;
        if entry.file_type().is_file() && is_manifest_name( &entry.file_name().to_string_lossy() )
        {
          found.push( entry.into_path() );
        }
      }
    }
    found.sort();
    found.dedup();
    Ok( found )
  }

  fn is_skipped_directory( entry : &walkdir::DirEntry ) -> bool
  {
    let name = entry.file_name().to_string_lossy();
    entry.file_type().is_dir() && ( name.starts_with( '.' ) || SKIPPED_DIRECTORIES.contains( &name.as_ref() ) )
  }

  /// The paths cargo must watch so the build reruns when a manifest changes or a new one
  /// appears: every manifest, and every root and directory holding one — except a directory
  /// holding `out_dir`, which the build writes to on every run and so would rerun it every time.
  /// A manifest added directly in such a directory (the crate root, when `target/` is inside it)
  /// is picked up the next time the build script runs for another reason.
  pub( crate ) fn watched_paths( roots : &[ PathBuf ], manifests : &[ PathBuf ], out_dir : &Path ) -> Vec< PathBuf >
  {
    let out_dir = absolute( out_dir );
    let holds_output = | directory : &Path | out_dir.starts_with( absolute( directory ) );
    let directories = roots.iter().map( PathBuf::as_path ).chain( manifests.iter().filter_map( | manifest | manifest.parent() ) );
    let mut watched : Vec< PathBuf > = manifests.to_vec();
    watched.extend( directories.filter( | directory | !holds_output( directory ) ).map( Path::to_path_buf ) );
    watched.sort();
    watched.dedup();
    watched
  }

  /// `path` with `.` and `..` resolved through the filesystem when it exists, as given otherwise.
  fn absolute( path : &Path ) -> PathBuf
  {
    path.canonicalize().unwrap_or_else( | _ | path.to_path_buf() )
  }
