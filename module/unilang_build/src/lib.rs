//! Build-script code generator for unilang's static command registry.
//!
//! A crate that declares its commands in manifests calls [`generate_static_registry`] from its
//! `build.rs`. The registry is written to that crate's own `OUT_DIR`, where the crate includes it
//! and hands `STATIC_COMMANDS` to unilang — lookups are then a perfect-hash probe, and no
//! manifest is parsed at run time.
//!
//! ```toml
//! [dependencies]
//! unilang = "0.60"
//!
//! [build-dependencies]
//! unilang_build = "0.1"
//! ```
//!
//! ```rust,no_run
//! // build.rs
//! fn main()
//! {
//!   unilang_build::generate_static_registry().unwrap();
//! }
//! ```
//!
//! The crate's `src/main.rs` then includes the file and builds a pipeline from it — see
//! unilang's readme for a complete program:
//!
//! ```text
//! include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );
//! let pipeline = unilang::Pipeline::from_static( unilang::registry::StaticCommandRegistry::from_commands( &STATIC_COMMANDS ) )?;
//! ```
//!
//! ## Which manifests
//!
//! - `UNILANG_STATIC_COMMANDS_PATH` set: that one file, whatever its name.
//! - Otherwise every manifest under the discovery roots — `UNILANG_YAML_DISCOVERY_PATHS`
//!   (separated like `PATH`), or the crate's directory — named `unilang.commands.yaml` or
//!   `*.commands.yaml|yml|json`, outside `tests`, `test_data`, `examples`, `target` and hidden
//!   directories ([`discover_manifests`]).
//!
//! Relative paths are relative to the crate's directory. Cargo reruns the build when a manifest
//! or one of those variables changes, or a new manifest appears in a watched directory — every
//! directory holding one, except one holding the build output (the crate root, when `target/` is
//! in it): a manifest added there is picked up the next time the build script runs for another
//! reason, so keep several manifests in a directory of their own.
//!
//! Cargo gives every build script in a build the same environment, so a library whose own
//! examples include a registry calls [`generate_static_registry_from`] with its manifests
//! instead — the variables belong to whichever crate is being built on top of it.
//!
//! ## One reading, registration's rules
//!
//! Every entry is read by `unilang_types::CommandManifest` — the reading unilang's runtime loader
//! does — and checked by the rules registration applies, so a manifest gets the same verdict
//! and the same commands whether it's compiled in or loaded at run time. Anything that can't be
//! read or is rejected fails the build with a [`BuildError`] naming the file.
//!
//! ## Example
//!
//! ```rust
//! let dir = tempfile::tempdir().unwrap();
//! let path = dir.path().join( "unilang.commands.yaml" );
//! std::fs::write( &path, "- name: .greet\n  description: Greets\n  output_schema: { kind: String }\n" ).unwrap();
//!
//! let manifests = vec![ unilang_build::read_manifest( &path ).unwrap() ];
//! let source = unilang_build::registry_source( &manifests ).unwrap();
//! assert!( source.contains( "\".greet\" => &CMD_0" ) );
//! ```
#![ cfg_attr( docsrs, feature( doc_auto_cfg ) ) ]
#![ doc( html_logo_url = "https://raw.githubusercontent.com/Wandalen/wTools/master/asset/img/logo_v3_hr.png" ) ]
#![ doc( html_favicon_url = "https://raw.githubusercontent.com/Wandalen/wTools/alpha/asset/img/logo_v3_hr.png" ) ]
#![ warn( missing_docs ) ]
#![ warn( missing_debug_implementations ) ]
#![ warn( rust_2018_idioms ) ]
// The crate docs show a whole build.rs, so its `fn main` is the point, not noise
#![ allow( clippy::needless_doctest_main ) ]

#[ cfg( feature = "enabled" ) ]
mod build_error;
#[ cfg( feature = "enabled" ) ]
mod manifest_file;
#[ cfg( feature = "enabled" ) ]
mod discovery;
#[ cfg( feature = "enabled" ) ]
mod registry_check;
#[ cfg( feature = "enabled" ) ]
mod codegen;
#[ cfg( feature = "enabled" ) ]
mod type_hints;

#[ cfg( feature = "enabled" ) ]
pub use build_error::BuildError;
#[ cfg( feature = "enabled" ) ]
pub use manifest_file::{ Manifest, read_manifest };
#[ cfg( feature = "enabled" ) ]
pub use discovery::{ is_manifest_name, discover_manifests };
#[ cfg( feature = "enabled" ) ]
pub use codegen::registry_source;

/// The one manifest to read, when set.
#[ cfg( feature = "enabled" ) ]
pub const STATIC_COMMANDS_PATH : &str = "UNILANG_STATIC_COMMANDS_PATH";
/// The roots to discover manifests under, separated like `PATH`, when set.
#[ cfg( feature = "enabled" ) ]
pub const DISCOVERY_PATHS : &str = "UNILANG_YAML_DISCOVERY_PATHS";
/// Set to anything, silences the summary of what was generated.
#[ cfg( feature = "enabled" ) ]
pub const QUIET_BUILD : &str = "UNILANG_QUIET_BUILD";
/// This crate's version, as a dependency requirement pins it: `cargo_unilang .new` writes
/// `unilang_build = "{VERSION}"` into the build dependencies of the projects it creates.
#[ cfg( feature = "enabled" ) ]
pub const VERSION : &str = env!( "CARGO_PKG_VERSION" );

/// Generates the static registry for the crate whose build script calls it, from that crate's
/// manifests, into `OUT_DIR/static_commands.rs`, and returns that path.
///
/// Reads `CARGO_MANIFEST_DIR` and `OUT_DIR`, which cargo sets for every build script, and
/// [`STATIC_COMMANDS_PATH`] / [`DISCOVERY_PATHS`] to choose manifests (see the crate docs). It
/// prints the `cargo:rerun-if-*` directives for every input it reads, and on stderr — shown
/// with `cargo build -vv` — type hints and a summary of what was generated.
///
/// # Errors
///
/// A [`BuildError`] when it doesn't run in a build script, a discovery root doesn't exist, a
/// manifest can't be read or parsed, a command breaks a definition rule, a full name is defined
/// twice, or the file can't be written — each naming the file involved.
#[ cfg( feature = "enabled" ) ]
pub fn generate_static_registry() -> Result< std::path::PathBuf, BuildError >
{
  // Fix(BUG-124): every variable read and the single manifest file are declared inputs.
  // Root cause: the script declared only `build/main.rs` and `unilang.commands.yaml`, and
  // declaring any input makes cargo rerun on the declared ones alone — so editing the manifest
  // `UNILANG_STATIC_COMMANDS_PATH` names, or changing either variable, never regenerated.
  // Pitfall: every input a build script reads, file or environment variable, must be declared.
  for variable in [ STATIC_COMMANDS_PATH, DISCOVERY_PATHS, QUIET_BUILD, type_hints::SUPPRESS_TYPE_HINTS ]
  {
    println!( "cargo:rerun-if-env-changed={variable}" );
  }
  let crate_dir = std::path::PathBuf::from( build_variable( "CARGO_MANIFEST_DIR" )? );
  let out_dir = std::path::PathBuf::from( build_variable( "OUT_DIR" )? );

  let manifest_paths = match std::env::var_os( STATIC_COMMANDS_PATH )
  {
    Some( path ) =>
    {
      let path = crate_dir.join( path );
      println!( "cargo:rerun-if-changed={}", path.display() );
      vec![ path ]
    },
    None =>
    {
      let roots : Vec< std::path::PathBuf > = match std::env::var_os( DISCOVERY_PATHS )
      {
        Some( paths ) => std::env::split_paths( &paths ).filter( | path | !path.as_os_str().is_empty() ).map( | path | crate_dir.join( path ) ).collect(),
        None => vec![ crate_dir.clone() ],
      };
      let found = discover_manifests( &roots )?;
      for path in discovery::watched_paths( &roots, &found, &out_dir )
      {
        println!( "cargo:rerun-if-changed={}", path.display() );
      }
      found
    },
  };
  write_registry( &manifest_paths, &out_dir )
}

/// Like [`generate_static_registry`], from exactly `manifests` — paths relative to the crate's
/// directory — whatever [`STATIC_COMMANDS_PATH`] and [`DISCOVERY_PATHS`] say.
///
/// For a library whose own examples and tests include a registry: cargo hands every build
/// script in a build the same environment, so a crate depending on the library and setting
/// those variables for its own manifests would redirect the library's build script too.
///
/// # Errors
///
/// As [`generate_static_registry`], minus discovery.
#[ cfg( feature = "enabled" ) ]
pub fn generate_static_registry_from< P : AsRef< std::path::Path > >( manifests : &[ P ] ) -> Result< std::path::PathBuf, BuildError >
{
  for variable in [ QUIET_BUILD, type_hints::SUPPRESS_TYPE_HINTS ]
  {
    println!( "cargo:rerun-if-env-changed={variable}" );
  }
  let crate_dir = std::path::PathBuf::from( build_variable( "CARGO_MANIFEST_DIR" )? );
  let out_dir = std::path::PathBuf::from( build_variable( "OUT_DIR" )? );
  let manifest_paths : Vec< std::path::PathBuf > = manifests.iter().map( | path | crate_dir.join( path ) ).collect();
  for path in &manifest_paths
  {
    println!( "cargo:rerun-if-changed={}", path.display() );
  }
  write_registry( &manifest_paths, &out_dir )
}

/// Reads `manifest_paths`, checks them, and writes their registry to
/// `out_dir/static_commands.rs`, with type hints and a summary on stderr.
#[ cfg( feature = "enabled" ) ]
fn write_registry( manifest_paths : &[ std::path::PathBuf ], out_dir : &std::path::Path ) -> Result< std::path::PathBuf, BuildError >
{
  // Fix(BUG-125): a manifest that can't be read or parsed fails the build, naming the file.
  // Root cause: load errors were printed with `eprintln!` and the file skipped, so the build
  // succeeded with its commands missing and the message hidden in cargo's captured output.
  // Pitfall: a build script's stderr is invisible on success; anything the user must see has to
  // fail the build.
  let mut manifests = Vec::new();
  let mut hints = Vec::new();
  for path in manifest_paths
  {
    let text = manifest_file::read_text( path )?;
    manifests.push( Manifest { path : path.clone(), commands : manifest_file::parse_commands( path, &text )? } );
    hints.extend( type_hints::analyze_manifest( path, &text ) );
  }
  let source = registry_source( &manifests )?;
  let destination = out_dir.join( "static_commands.rs" );
  std::fs::write( &destination, source )
    .map_err( | error | BuildError::new( format!( "Can't write '{}': {error}", destination.display() ) ) )?;

  type_hints::emit_hints( &hints );
  if std::env::var_os( QUIET_BUILD ).is_none()
  {
    let commands : usize = manifests.iter().map( | manifest | manifest.commands.len() ).sum();
    eprintln!( "unilang_build: {commands} command(s) from {} manifest(s) into {}", manifests.len(), destination.display() );
    for manifest in &manifests
    {
      eprintln!( "  {} ({} command(s))", manifest.path.display(), manifest.commands.len() );
    }
  }
  Ok( destination )
}

/// A variable cargo sets for build scripts.
#[ cfg( feature = "enabled" ) ]
fn build_variable( name : &str ) -> Result< String, BuildError >
{
  std::env::var( name ).map_err( | _ | BuildError::new( format!(
    "{name} isn't set: generate_static_registry runs from a build script (build.rs), where cargo sets it"
  )))
}
