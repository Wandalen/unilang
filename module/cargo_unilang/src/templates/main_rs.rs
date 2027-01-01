//! main.rs template generator

/// Generate main.rs content for unilang project
pub fn main_rs_minimal() -> &'static str
{
r#"//! A unilang CLI. Its commands are declared in `unilang.commands.yaml`, `build.rs` compiles
//! them into a static registry, and `main` gives each one its routine.

use unilang::prelude::*;

// The registry build.rs generated: `STATIC_COMMANDS`, looked up by perfect hash
include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );

fn main()
{
  let mut registry = StaticCommandRegistry::from_commands( &STATIC_COMMANDS );
  let greet = registry.command( ".greet" ).expect( "declared in unilang.commands.yaml" );
  // Refused if the routine's output doesn't match the output_schema the manifest declares
  registry.register_typed( greet, | command, _context |
  {
    Ok( format!( "Hello, {}!", command.get_string( "name" ).unwrap_or( "World" ) ) )
  })
  .expect( ".greet prints a String, as its output_schema says" );
  let pipeline = Pipeline::from_static( registry ).expect( "every command in unilang.commands.yaml registers" );

  // `cargo run -- .greet name::Alice`; without a command, `.help` lists them all
  let mut argv : Vec< String > = std::env::args().skip( 1 ).collect();
  if argv.is_empty()
  {
    argv.push( ".help".to_string() );
  }
  let result = pipeline.process_command_from_argv_simple( &argv );
  for output in &result.outputs
  {
    println!( "{}", output.content );
  }
  if let Some( error ) = result.error
  {
    eprintln!( "{error}" );
    std::process::exit( 1 );
  }
}
"#
}

/// Generate main.rs content for full-featured project
pub fn main_rs_full() -> &'static str
{
r#"//! A unilang CLI with exit codes. Its commands are declared in `unilang.commands.yaml`,
//! `build.rs` compiles them into a static registry, and `registry()` gives each one its routine.

use unilang::prelude::*;
use std::{ env, process };

// The registry build.rs generated: `STATIC_COMMANDS`, looked up by perfect hash
include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );

fn main()
{
  let exit_code = match run()
  {
    Ok( () ) => 0,
    Err( message ) =>
    {
      eprintln!( "Error: {message}" );
      1
    }
  };

  process::exit( exit_code );
}

/// Runs the command the arguments name; without one, `.help` lists them all.
fn run() -> Result< (), String >
{
  let pipeline = registry().and_then( Pipeline::from_static ).map_err( | error | error.to_string() )?;

  let mut argv : Vec< String > = env::args().skip( 1 ).collect();
  if argv.is_empty()
  {
    argv.push( ".help".to_string() );
  }
  let result = pipeline.process_command_from_argv_simple( &argv );
  for output in &result.outputs
  {
    println!( "{}", output.content );
  }
  match result.error
  {
    Some( error ) => Err( error ),
    None => Ok( () ),
  }
}

/// The commands `unilang.commands.yaml` declares, each with its routine. Registration refuses a
/// routine whose output doesn't match the command's declared output_schema.
fn registry() -> Result< StaticCommandRegistry, unilang::Error >
{
  let mut registry = StaticCommandRegistry::from_commands( &STATIC_COMMANDS );

  let greet = registry.command( ".greet" ).expect( "declared in unilang.commands.yaml" );
  registry.register_typed( greet, | command, _context |
  {
    let name = command.get_string( "name" ).unwrap_or_default();
    // `style` is an Enum, so its value arrives as `Value::Enum`
    Ok( match command.get_value( "style" )
    {
      Some( Value::Enum( style ) ) if style == "formal" => format!( "Good day, {name}." ),
      _ => format!( "Hey, {name}!" ),
    })
  })?;

  let echo = registry.command( ".echo" ).expect( "declared in unilang.commands.yaml" );
  registry.register_typed( echo, | command, _context |
  {
    Ok( command.get_string( "message" ).unwrap_or_default().to_string() )
  })?;

  Ok( registry )
}
"#
}

