//! Build script for unilang crate.
//!
//! Generates the static registry unilang's own examples and tests include, from the package's
//! `unilang.commands.yaml`, with `unilang_build` — the generator any crate's build script calls.
//! It names its manifest rather than reading `UNILANG_STATIC_COMMANDS_PATH` and
//! `UNILANG_YAML_DISCOVERY_PATHS`: cargo passes one environment to every build script, and those
//! variables belong to the crate built on top of unilang. Without `static_registry` it writes a
//! stand-in, since those targets include the file either way.

fn main()
{
  #[ cfg( feature = "static_registry" ) ]
  unilang_build::generate_static_registry_from( &[ "unilang.commands.yaml" ] ).unwrap();

  #[ cfg( not( feature = "static_registry" ) ) ]
  {
    let out_dir = std::env::var( "OUT_DIR" ).unwrap();
    std::fs::write( std::path::Path::new( &out_dir ).join( "static_commands.rs" ), "// Static registry not enabled\n" ).unwrap();
  }
}
