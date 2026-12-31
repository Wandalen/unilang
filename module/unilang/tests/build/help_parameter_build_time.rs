//!
//! # Build-Time Reserved Parameter Tests (FR-HELP-14)
//!
//! ## What This Tests
//!
//! The build script's own `generate_static_commands()`, which `tests/build.rs` compiles in from
//! `build/codegen.rs`, run on manifests from `tests/test_data/build_time/`. An argument named
//! `help`, or aliased `help`, fails the build naming the command and the argument; names that
//! only start with `help` build. The build's message matches registration's word for word.
//!
//! ## Why This Matters
//!
//! Every command accepts `help::1` without declaring it (invariant 009), so a declared `help`
//! could never be reached. Generated commands are converted into a `CommandRegistry` at
//! startup, where registration drops them with only a log line; failing the build is what
//! makes the mistake visible.
//!
//! ## Failure Interpretation
//!
//! - `reserved_parameter_names_fail_the_build` reports a manifest that built:
//!   `check_reserved_parameters()` in `build/validation.rs` stopped running from
//!   `generate_static_commands()`, or stopped reading `aliases`.
//! - It reports a message that differs from registration's: the build and
//!   `validate_reserved_parameters()` no longer share `reserved_parameter_problem()`
//!   from `src/data/reserved_parameter.rs`.
//! - `help_like_names_build` fails: the shared rule reserves more than the exact name.

use super::codegen_harness::{ build_failure, destination, manifest };

/// Registration's message for a command whose single argument is `argument` with `aliases`.
fn registration_message( full_name : &str, argument : &str, aliases : &[ &str ] ) -> String
{
  let mut definition = unilang::data::ArgumentDefinition::new( argument, unilang::data::Kind::String );
  definition.aliases = aliases.iter().map( | alias | ( *alias ).to_string() ).collect();
  let command = unilang::data::CommandDefinition::former()
    .name( full_name )
    .description( "Registration counterpart of a build-time manifest" )
    .arguments( vec![ definition ] )
    .output_schema( unilang::data::Kind::String )
    .end();
  match unilang::command_validation::validate_reserved_parameters( &command )
  {
    Err( unilang::error::Error::Registration( message ) ) => message,
    other => panic!( "registration must reject {full_name}; got: {other:?}" ),
  }
}

/// FT-31 / IN-4: each manifest declaring `help` fails the build, in registration's words.
// test_kind: ft_spec(FT-31)  [feature/04_help_system]
// test_kind: in_spec(IN-4)  [invariant/09_universal_help_parameter]
#[ test ]
fn reserved_parameter_names_fail_the_build()
{
  let cases : [ ( &str, &str, &str, &[ &str ] ); 2 ] =
  [
    ( "invalid/help_parameter.yaml", ".test.help_named", "help", &[] ),
    ( "invalid/help_alias.yaml", ".test.help_aliased", "topic", &[ "t", "help" ] ),
  ];
  for ( relative, command, argument, aliases ) in cases
  {
    let message = build_failure( relative );
    assert!( message.contains( "BUILD ERROR: Reserved parameter name" ), "{relative}: failed for another reason: {message}" );
    let expected = registration_message( command, argument, aliases );
    let problem = crate::validation::check_reserved_parameters( command, &manifest( relative )[ 0 ][ "arguments" ] )
      .expect_err( "the build's check must reject the manifest" );
    assert_eq!( problem, expected, "{relative}: the build must reject it in registration's words" );
    assert!( message.contains( &expected ), "{relative}: the panic must carry the whole message, got: {message}" );
  }
}

/// FT-31 / IN-4: names that only start with `help` aren't reserved.
// test_kind: ft_spec(FT-31)  [feature/04_help_system]
// test_kind: in_spec(IN-4)  [invariant/09_universal_help_parameter]
#[ test ]
fn help_like_names_build()
{
  let relative = "valid/help_like_names.yaml";
  let dest = destination( relative );
  crate::codegen::generate_static_commands( &dest, &manifest( relative ) );
  let source = std::fs::read_to_string( &dest ).unwrap_or_else( | error | panic!( "can't read {}: {error}", dest.display() ) );
  for name in [ "\"helper\"", "\"help_by\"", "\"help_text\"" ]
  {
    assert!( source.contains( name ), "generated source must declare {name}:\n{source}" );
  }
}
