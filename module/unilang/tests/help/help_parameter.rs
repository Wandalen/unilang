//! The `help` parameter every command accepts (FR-HELP-13, invariant 009).
//!
//! ## Test Matrix
//!
//! | Test | Spec | Input | Expected |
//! |------|------|-------|----------|
//! | `true_values_render_page_and_false_values_run` | FT-25 | `help::1`/`true`/`yes`, `help::0`/`false` | page = `.matrix.help`; false runs without `help` |
//! | `help_request_wins_over_binding_but_not_parameter_help` | FT-26 | `.strict help::1`, `count::abc help::1`, `tag::?? help::1` | page, page, `tag` page; no routine |
//! | `help_values_must_be_booleans` | FT-27 | `help::maybe`, `help::?`, `help::0 help::1`, `help::1 help::maybe` | mismatch, mismatch + nudge, page, mismatch |
//! | `help_without_command_path` | FT-29 | `help::1` with and without a default command | listing; default's page |
//! | `help_parameter_page_and_suggestions` | FT-29 | `help::??`, `hlep::1`, `help::1`, `bogus::??` | Boolean page; `Did you mean 'help'?`; `help` unlisted |
//! | `builder_and_framework_commands_answer_help` | IN-1 | `help::1` on `.greet`, `.greet.help`, `.help` | each its own page; no routine |
//! | `static_converted_command_answers_help` | IN-1 | `help::1` on a `CommandDefinition::from( &static )` | page = its `.help` companion |
//! | `routines_never_observe_help` | IN-2 | `name::x` with no, `0`, and `false` `help` | routine sees exactly `name` |
//! | `static_registry_routes_refuse_help_declarations` | IN-3 | `.bad` declaring `help` via `register()`; `.smuggled`'s struct-literal `help` via conversion | `register()` refuses `.bad`; conversion fails naming `.smuggled` |

use unilang::data::{ ArgumentAttributes, ArgumentDefinition, CommandDefinition, ErrorCode, Kind, OutputData };
use unilang::error::Error;
use unilang::help::HelpGenerator;
use unilang::interpreter::ExecutionContext;
use unilang::pipeline::Pipeline;
use unilang::registry::CommandRegistry;
use unilang::semantic::{ SemanticAnalyzer, VerifiedCommand };
use unilang_parser::{ Parser, UnilangParserOptions };
use std::sync::{ Arc, Mutex };

/// Argument names each routine run received, in run order (sorted within a run).
type Runs = Arc< Mutex< Vec< Vec< String > > > >;

fn optional( name : &str, kind : Kind, description : &str ) -> ArgumentDefinition
{
  ArgumentDefinition
  {
    name : name.to_string(),
    description : description.to_string(),
    kind,
    hint : String::new(),
    attributes : ArgumentAttributes { optional : true, ..Default::default() },
    validation_rules : vec![],
    aliases : vec![],
    tags : vec![],
  }
}

/// A routine that records the names of the arguments it receives.
fn recording_routine( runs : &Runs ) -> unilang::registry::CommandRoutine
{
  let runs = Arc::clone( runs );
  Box::new( move | cmd : VerifiedCommand, _ctx : ExecutionContext |
  {
    let mut names : Vec< String > = cmd.arguments.keys().cloned().collect();
    names.sort();
    let content = format!( "ran {}", names.join( "," ) );
    runs.lock().unwrap().push( names );
    Ok( OutputData { content, format : "text".to_string(), execution_time_ms : None } )
  })
}

/// `.matrix mode::enum count::integer tag::string` (alias `t`), plus `.strict` with a
/// required Integer `count`; both routines record their arguments.
fn build_registry( runs : &Runs ) -> CommandRegistry
{
  let mut registry = CommandRegistry::new();
  let mut tag = optional( "tag", Kind::String, "Free-form tag" );
  tag.aliases = vec![ "t".to_string() ];
  let matrix = CommandDefinition::former()
    .name( ".matrix" )
    .description( "Help parameter probe command" )
    .arguments( vec!
    [
      optional( "mode", Kind::Enum( vec![ "fast".to_string(), "slow".to_string() ] ), "Processing mode" ),
      optional( "count", Kind::Integer, "How many times to run" ),
      tag,
    ])
    .output_schema( Kind::String )
    .end();
  registry.register_with_routine( &matrix, recording_routine( runs ) ).expect( ".matrix must register" );

  let mut count = optional( "count", Kind::Integer, "Required count" );
  count.attributes.optional = false;
  let strict = CommandDefinition::former()
    .name( ".strict" )
    .description( "Command with a required argument" )
    .arguments( vec![ count ] )
    .output_schema( Kind::String )
    .end();
  registry.register_with_routine( &strict, recording_routine( runs ) ).expect( ".strict must register" );
  registry
}

fn page( pipeline : &Pipeline, input : &str ) -> String
{
  let result = pipeline.process_command( input, ExecutionContext::default() );
  assert!( result.success, "{input} must render help; error: {:?}", result.error );
  result.outputs[ 0 ].content.clone()
}

fn analyze( registry : &CommandRegistry, input : &str ) -> Result< Vec< VerifiedCommand >, Error >
{
  let instruction = Parser::new( UnilangParserOptions::default() ).parse_repl_input( input ).expect( "input must parse" );
  let instructions = [ instruction ];
  SemanticAnalyzer::new( &instructions, registry ).analyze()
}

fn error_of( registry : &CommandRegistry, input : &str ) -> ( ErrorCode, String )
{
  match analyze( registry, input )
  {
    Err( Error::Execution( data ) ) => ( data.code, data.message ),
    other => panic!( "{input} must fail semantic analysis; got: {other:?}" ),
  }
}

/// FT-25: true values render `.matrix.help`'s page; false values run as if `help` were absent.
// test_kind: ft_spec(FT-25)  [feature/04_help_system]
#[ test ]
fn true_values_render_page_and_false_values_run()
{
  let runs = Runs::default();
  let pipeline = Pipeline::new( build_registry( &runs ) );
  let companion = page( &pipeline, ".matrix.help" );

  for input in [ ".matrix help::1", ".matrix help::true", ".matrix help::yes" ]
  {
    assert_eq!( page( &pipeline, input ), companion, "{input} must render the page .matrix.help renders" );
  }
  assert!( runs.lock().unwrap().is_empty(), "No true help value may run the routine" );

  for input in [ ".matrix tag::x help::0", ".matrix tag::x help::false" ]
  {
    let result = pipeline.process_command( input, ExecutionContext::default() );
    assert!( result.success, "{input} must run the routine; error: {:?}", result.error );
    let received = runs.lock().unwrap().last().cloned().expect( "the routine must have run" );
    assert!( received.contains( &"tag".to_string() ), "{input} must deliver tag; got: {received:?}" );
    assert!( !received.contains( &"help".to_string() ), "{input} must not deliver help; got: {received:?}" );
  }
}

/// FT-26: a help request is answered before binding, but a named `name::??` outranks it.
// test_kind: ft_spec(FT-26)  [feature/04_help_system]
#[ test ]
fn help_request_wins_over_binding_but_not_parameter_help()
{
  let runs = Runs::default();
  let pipeline = Pipeline::new( build_registry( &runs ) );
  let strict_page = page( &pipeline, ".strict.help" );

  assert_eq!( page( &pipeline, ".strict help::1" ), strict_page,
    "A missing required argument must not mask help::1" );
  assert_eq!( page( &pipeline, ".strict count::abc help::1" ), strict_page,
    "A broken sibling value must not mask help::1" );
  assert!( runs.lock().unwrap().is_empty(), "No help request may run the routine" );

  let tag_page = page( &pipeline, ".matrix tag::?? help::1" );
  assert!( tag_page.contains( "Parameter: tag" ), "Named tag::?? must outrank help::1; got: {tag_page:?}" );
}

/// FT-27: every `help` value must coerce to a Boolean before any is acted on.
// test_kind: ft_spec(FT-27)  [feature/04_help_system]
#[ test ]
fn help_values_must_be_booleans()
{
  let runs = Runs::default();
  let registry = build_registry( &runs );

  let ( code, message ) = error_of( &registry, ".matrix help::maybe" );
  assert_eq!( code, ErrorCode::ArgumentTypeMismatch, "help::maybe must be a type mismatch; got: {message}" );
  assert!( message.contains( "'help'" ), "The error must name help; got: {message}" );

  let ( code, message ) = error_of( &registry, ".matrix help::?" );
  assert_eq!( code, ErrorCode::ArgumentTypeMismatch, "help::? must be a type mismatch; got: {message}" );
  assert!( message.contains( "Did you mean 'help::??' for parameter help?" ),
    "help::? must nudge toward help::??; got: {message}" );

  let ( code, message ) = error_of( &registry, ".matrix help::0 help::1" );
  assert_eq!( code, ErrorCode::HelpRequested, "Any true value must request help; got: {message}" );

  let ( code, message ) = error_of( &registry, ".matrix help::1 help::maybe" );
  assert_eq!( code, ErrorCode::ArgumentTypeMismatch,
    "An invalid value must fail even beside a true one; got: {message}" );
  assert!( runs.lock().unwrap().is_empty(), "No case here may run the routine" );
}

/// FT-29: with no command path, `help::1` lists every command, or describes the default command.
// test_kind: ft_spec(FT-29)  [feature/04_help_system]
#[ test ]
fn help_without_command_path()
{
  let runs = Runs::default();
  let pipeline = Pipeline::new( build_registry( &runs ) );
  assert_eq!( page( &pipeline, "help::1" ), page( &pipeline, "." ),
    "help::1 without a path must render the global listing" );

  let mut registry = build_registry( &runs );
  registry.set_default_command( ".matrix" ).expect( ".matrix must be accepted as the default command" );
  let pipeline = Pipeline::new( registry );
  assert_eq!( page( &pipeline, "help::1" ), page( &pipeline, ".matrix help::1" ),
    "help::1 without a path must describe the default command" );
  assert!( runs.lock().unwrap().is_empty(), "No help request may run the routine" );
}

/// FT-29: `help::??` describes `help`; typos suggest it; pages never list it.
// test_kind: ft_spec(FT-29)  [feature/04_help_system]
#[ test ]
fn help_parameter_page_and_suggestions()
{
  let runs = Runs::default();
  let pipeline = Pipeline::new( build_registry( &runs ) );

  let help_page = page( &pipeline, ".matrix help::??" );
  assert!( help_page.contains( "Parameter: help" ), "help::?? must describe help; got: {help_page:?}" );
  assert!( help_page.contains( "Boolean" ), "help must be described as a Boolean; got: {help_page:?}" );
  assert_eq!( page( &pipeline, ".matrix.help help" ), help_page,
    ".matrix.help help must render the page help::?? renders" );

  let ( code, message ) = error_of( pipeline.registry(), ".matrix hlep::1" );
  assert_eq!( code, ErrorCode::UnknownParameter, "hlep must be unknown; got: {message}" );
  assert!( message.contains( "Did you mean 'help'?" ), "hlep must suggest help; got: {message}" );

  let command_page = page( &pipeline, ".matrix help::1" );
  assert!( command_page.lines().all( | line | line.split_whitespace().next() != Some( "help" ) ),
    "The command page must not list help as a parameter; got: {command_page:?}" );

  let listing = page( &pipeline, ".matrix bogus::??" );
  let valid = listing.split( "Valid parameters: " ).nth( 1 ).and_then( | rest | rest.split( '.' ).next() )
    .unwrap_or_else( || panic!( "bogus::?? must list valid parameters; got: {listing:?}" ) );
  assert_eq!( valid, "mode, count, tag", "The listing must name only the declared parameters" );
}

/// IN-1: builder-made and framework-made commands answer `help::1` with their own page.
// test_kind: in_spec(IN-1)  [invariant/09_universal_help_parameter]
#[ test ]
fn builder_and_framework_commands_answer_help()
{
  let runs = Runs::default();
  let mut registry = CommandRegistry::new();
  let greet = CommandDefinition::former()
    .name( ".greet" )
    .description( "Greets" )
    .arguments( vec![ optional( "name", Kind::String, "Who to greet" ) ] )
    .output_schema( Kind::String )
    .end();
  registry.register_with_auto_help( greet, recording_routine( &runs ) ).expect( ".greet must register" );
  let pipeline = Pipeline::new( registry );

  assert_eq!( page( &pipeline, ".greet help::1" ), page( &pipeline, ".greet.help" ),
    ".greet help::1 must render the page its companion renders" );

  // Help commands answer with a page about themselves, not with their routine's output.
  for name in [ ".greet.help", ".help" ]
  {
    let own_page = HelpGenerator::from_env( pipeline.registry() ).command( name )
      .unwrap_or_else( || panic!( "{name} must have a page" ) );
    let routine_output = page( &pipeline, name );
    assert_ne!( own_page, routine_output, "{name}'s own page must differ from its routine's output" );
    assert_eq!( page( &pipeline, &format!( "{name} help::1" ) ), own_page,
      "{name} help::1 must render {name}'s own page" );
  }
  assert!( runs.lock().unwrap().is_empty(), "No help request may run .greet's routine" );
}

/// IN-1: a command converted from a static definition answers `help::1` like any other.
// test_kind: in_spec(IN-1)  [invariant/09_universal_help_parameter]
#[ cfg( feature = "static_registry" ) ]
#[ test ]
fn static_converted_command_answers_help()
{
  use unilang::static_data::{ StaticArgumentDefinition, StaticCommandDefinition, StaticKind, StaticOutputSchema };

  static ARGUMENTS : &[ StaticArgumentDefinition ] = &[ StaticArgumentDefinition::new( "path", StaticKind::String, "Where to look" ) ];
  static STATIC_CMD : StaticCommandDefinition = StaticCommandDefinition::new( ".convert", "", "Converted from a static definition", StaticOutputSchema::new( StaticKind::String ) )
    .with_arguments( ARGUMENTS );

  let runs = Runs::default();
  let mut registry = CommandRegistry::new();
  registry.register_with_routine( &CommandDefinition::from( &STATIC_CMD ), recording_routine( &runs ) ).expect( ".convert must register" );
  let pipeline = Pipeline::new( registry );

  assert_eq!( page( &pipeline, ".convert help::1" ), page( &pipeline, ".convert.help" ),
    "A converted command must answer help::1 with its companion's page" );
  assert!( runs.lock().unwrap().is_empty(), "help::1 must not run the routine" );
}

/// IN-2: no false `help` value ever reaches a routine.
// test_kind: in_spec(IN-2)  [invariant/09_universal_help_parameter]
#[ test ]
fn routines_never_observe_help()
{
  let runs = Runs::default();
  let mut registry = CommandRegistry::new();
  let greet = CommandDefinition::former()
    .name( ".greet" )
    .description( "Greets" )
    .arguments( vec![ optional( "name", Kind::String, "Who to greet" ) ] )
    .output_schema( Kind::String )
    .end();
  registry.register_with_routine( &greet, recording_routine( &runs ) ).expect( ".greet must register" );
  let pipeline = Pipeline::new( registry );

  for input in [ ".greet name::x", ".greet name::x help::0", ".greet name::x help::false" ]
  {
    let result = pipeline.process_command( input, ExecutionContext::default() );
    assert!( result.success, "{input} must run; error: {:?}", result.error );
  }
  let expected = vec![ vec![ "name".to_string() ]; 3 ];
  assert_eq!( *runs.lock().unwrap(), expected, "Every run must receive exactly name" );
}

/// IN-3: neither static registry route gets a `help` declaration into a `CommandRegistry`:
/// `StaticCommandRegistry::register()` refuses one, and converting a static command whose
/// `help` argument is a struct literal, which nothing checked, fails, naming the command.
// test_kind: in_spec(IN-3)  [invariant/09_universal_help_parameter]
#[ cfg( feature = "static_registry" ) ]
#[ test ]
fn static_registry_routes_refuse_help_declarations()
{
  use unilang::registry::StaticCommandRegistry;
  use unilang::static_data::{ StaticArgumentAttributes, StaticArgumentDefinition, StaticCommandDefinition, StaticCommandMap, StaticKind, StaticOutputSchema };

  let bad = CommandDefinition::former()
    .name( ".bad" )
    .description( "Declares the reserved name" )
    .arguments( vec![ optional( "help", Kind::Boolean, "Shadows the framework's help" ) ] )
    .output_schema( Kind::String )
    .end();
  let good = CommandDefinition::former()
    .name( ".good" )
    .description( "Declares nothing reserved" )
    .arguments( vec![ optional( "helper", Kind::String, "An ordinary name" ) ] )
    .output_schema( Kind::String )
    .end();

  let mut static_registry = StaticCommandRegistry::new();
  let refused = static_registry.register( bad ).expect_err( ".bad declares help, so register() refuses it" ).to_string();
  assert!( refused.contains( "'help' is reserved" ), "The refusal must say why: {refused}" );
  static_registry.register( good ).expect( ".good declares nothing reserved" );

  let registry = CommandRegistry::try_from( static_registry ).expect( "A registry holding only .good converts" );
  assert!( registry.command( ".good" ).is_some(), ".good must survive conversion" );
  assert!( registry.command( ".bad" ).is_none(), ".bad never entered the registry" );

  // A struct literal skips the check `StaticArgumentDefinition::new()` runs in constant evaluation
  static SMUGGLED_ARGUMENTS : &[ StaticArgumentDefinition ] = &[ StaticArgumentDefinition
  {
    name : "help",
    kind : StaticKind::Boolean,
    attributes : StaticArgumentAttributes { optional : true, multiple : false, default : None, sensitive : false, interactive : false },
    hint : "",
    description : "Shadows the framework's help",
    validation_rules : &[],
    aliases : &[],
    tags : &[],
  } ];
  static SMUGGLED : StaticCommandDefinition = StaticCommandDefinition::new( ".smuggled", "", "Declares the reserved name in a struct literal", StaticOutputSchema::new( StaticKind::String ) )
    .with_arguments( SMUGGLED_ARGUMENTS );
  static PHF_MAP : unilang::phf::Map< &'static str, &'static StaticCommandDefinition > = unilang::phf::phf_map!
  {
    ".smuggled" => &SMUGGLED,
  };
  static COMMANDS : StaticCommandMap = StaticCommandMap::from_phf_internal( &PHF_MAP );

  let error = Pipeline::from_static( StaticCommandRegistry::from_commands( &COMMANDS ) ).err().expect( "Converting .smuggled must fail" ).to_string();
  assert!( error.contains( "'.smuggled'" ) && error.contains( "'help' is reserved" ), "The error must name the command and say why: {error}" );
}
