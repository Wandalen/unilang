use crate::data::{ ErrorCode, ErrorData, OutputData };
use crate::error::Error;
use crate::interpreter::{ ExecutionContext, Interpreter };
use crate::registry::CommandRegistry;
use crate::semantic::{ SemanticAnalyzer, VerifiedCommand };
use core::ops::ControlFlow;
use std::sync::Arc;
use unilang_parser::{ Parser, UnilangParserOptions };
use super::result::CommandResult;


///
/// A high-level pipeline processor that combines parsing, semantic analysis, and execution.
///
/// This struct provides convenient methods for processing commands through the
/// complete Unilang pipeline, handling common patterns and error scenarios.
#[ allow( missing_debug_implementations ) ]
pub struct Pipeline
{
  pub( in super ) parser : Parser,
  /// Shared, so a pipeline can run commands from a `SharedCommandRegistry` snapshot.
  pub( in super ) registry : Arc< CommandRegistry >,
}

impl Pipeline
{
  ///
  /// Creates a new pipeline with the given command registry — owned, or a shared snapshot
  /// such as `SharedCommandRegistry::load()`.
  ///
  #[ must_use ]
  pub fn new( registry : impl Into< Arc< CommandRegistry > > ) -> Self
  {
    Self
    {
      parser : Parser::new( UnilangParserOptions::default() ),
      registry : registry.into(),
    }
  }

  ///
  /// Creates a new pipeline from a static command registry.
  ///
  /// This constructor enables using compile-time optimized static registries
  /// with the Pipeline API. The static registry is converted to a CommandRegistry
  /// with `CommandRegistry::try_from`, which registers every command again under
  /// `CommandRegistry`'s rules.
  ///
  /// # Performance
  ///
  /// While the static registry provides 10-50x faster command lookups during
  /// registration, the conversion to CommandRegistry happens once at pipeline
  /// creation time. Subsequent command processing maintains the performance
  /// benefits of pre-registered commands.
  ///
  /// # Examples
  ///
  /// ```rust,no_run
  /// # #[cfg(feature = "static_registry")]
  /// # {
  /// use unilang::pipeline::Pipeline;
  /// use unilang::registry::StaticCommandRegistry;
  ///
  /// let static_registry = StaticCommandRegistry::new();
  /// let pipeline = Pipeline::from_static( static_registry ).expect( "every command registers" );
  /// # }
  /// ```
  ///
  /// # Errors
  ///
  /// The conversion's `Error::Registration`, naming the first command, in name order, that
  /// `CommandRegistry` refuses to register, and why.
  ///
  /// # Feature Gate
  ///
  /// Requires the `static_registry` feature to be enabled.
  #[ cfg( feature = "static_registry" ) ]
  pub fn from_static( static_registry : crate::registry::StaticCommandRegistry ) -> Result< Self, crate::error::Error >
  {
    let registry = CommandRegistry::try_from( static_registry )?;
    Ok( Self::new( registry ) )
  }

  ///
  /// Creates a new pipeline with custom parser options.
  ///
  #[ must_use ]
  pub fn with_parser_options( registry : impl Into< Arc< CommandRegistry > >, parser_options : UnilangParserOptions ) -> Self
  {
    Self
    {
      parser : Parser::new( parser_options ),
      registry : registry.into(),
    }
  }

  ///
  /// Gets a reference to the command registry.
  ///
  #[ must_use ]
  pub fn registry( &self ) -> &CommandRegistry
  {
    &self.registry
  }

  ///
  /// Gets a mutable reference to the command registry. A pipeline made from a shared
  /// snapshot first takes its own copy, so the change never reaches the snapshot's other
  /// holders.
  ///
  pub fn registry_mut( &mut self ) -> &mut CommandRegistry
  {
    Arc::make_mut( &mut self.registry )
  }

  ///
  /// Processes a single command string through the complete pipeline.
  ///
  /// This method handles parsing, semantic analysis, and execution in one call,
  /// returning a structured result with outputs or error information.
  ///
  /// # Arguments
  /// * `command_str` - The command string to process
  /// * `context` - The execution context (will be moved and consumed)
  ///
  /// # Examples
  /// ```rust
  /// use unilang::pipeline::Pipeline;
  /// use unilang::registry::CommandRegistry;
  /// use unilang::interpreter::ExecutionContext;
  ///
  /// let registry = CommandRegistry::new();
  /// let pipeline = Pipeline::new(registry);
  /// let context = ExecutionContext::default();
  ///
  /// let result = pipeline.process_command(".help", context);
  /// # drop(result); // Suppress unused variable warning
  /// ```
  #[ allow( clippy::needless_pass_by_value ) ]
  #[ must_use ]
  pub fn process_command( &self, command_str : &str, mut context : ExecutionContext ) -> CommandResult
  {
    execute_parsed( command_str.to_string(), self.parser.parse_repl_input( command_str ), &self.registry, &mut context )
  }

  ///
  /// Processes a single command string like `process_command`, awaiting async routines on the
  /// caller's executor (feature `async`). See `Interpreter::run_async` for how cancellation
  /// and the deadline interrupt a running command. The returned future is `Send`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ CommandDefinition, Kind, OutputData };
  /// use unilang::interpreter::ExecutionContext;
  /// use unilang::pipeline::Pipeline;
  /// use unilang::registry::CommandRegistry;
  ///
  /// let mut registry = CommandRegistry::new();
  /// let fetch = CommandDefinition::former().name( ".fetch" ).description( "Fetches" ).output_schema( Kind::String ).end();
  /// registry.register_async( &fetch, Box::new( | _cmd, _ctx | Box::pin( async { Ok( OutputData::new( "fetched", "text" ) ) } ) ) ).unwrap();
  /// let pipeline = Pipeline::new( registry );
  ///
  /// // Any executor drives it: tokio, async-std, smol, or a hand-rolled one.
  /// let future = pipeline.process_command_async( ".fetch", ExecutionContext::default() );
  /// # use std::future::Future;
  /// # struct Unpark( std::thread::Thread );
  /// # impl std::task::Wake for Unpark { fn wake( self : std::sync::Arc< Self > ) { self.0.unpark(); } }
  /// # let waker = std::task::Waker::from( std::sync::Arc::new( Unpark( std::thread::current() ) ) );
  /// # let mut future = std::pin::pin!( future );
  /// # let result = loop { match future.as_mut().poll( &mut std::task::Context::from_waker( &waker ) ) { std::task::Poll::Ready( result ) => break result, std::task::Poll::Pending => std::thread::park() } };
  /// # assert_eq!( result.outputs[ 0 ].content, "fetched" );
  /// ```
  #[ cfg( feature = "async" ) ]
  pub async fn process_command_async( &self, command_str : &str, mut context : ExecutionContext ) -> CommandResult
  {
    let parsed = self.parser.parse_repl_input( command_str );
    let analyzed = analyze_parsed( command_str, parsed, &self.registry, &context );
    match analyzed
    {
      ControlFlow::Continue( verified_commands ) =>
      {
        let outcome = Interpreter::new( &verified_commands, &self.registry ).run_async( &mut context ).await;
        executed( command_str.to_string(), outcome )
      },
      ControlFlow::Break( result ) => result,
    }
  }

  ///
  /// Runs `command` with JSON arguments instead of command text (feature `json_parser`): the
  /// entry point for adapters receiving structured calls, such as MCP `tools/call` or an HTTP
  /// request body. Arguments are checked as `SemanticAnalyzer::verify_json_call` describes,
  /// against the context's surface; the result's `command` field holds `command`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ ArgumentDefinition, CommandDefinition, Kind, OutputData };
  /// use unilang::interpreter::ExecutionContext;
  /// use unilang::pipeline::Pipeline;
  /// use unilang::registry::CommandRegistry;
  ///
  /// let mut registry = CommandRegistry::new();
  /// let greet = CommandDefinition::former()
  ///   .name( ".greet" )
  ///   .description( "Greets" )
  ///   .arguments( vec![ ArgumentDefinition::former().name( "name" ).kind( Kind::String ).end() ] )
  ///   .output_schema( Kind::String )
  ///   .end();
  /// registry.register_with_routine( &greet, Box::new( | command, _ |
  /// {
  ///   Ok( OutputData::new( format!( "hello, {}", command.get_string( "name" ).unwrap_or_default() ), "text" ) )
  /// })).unwrap();
  ///
  /// let arguments = serde_json::json!( { "name" : "Ada" } );
  /// let result = Pipeline::new( registry ).process_json_command( ".greet", arguments.as_object().unwrap(), ExecutionContext::default() );
  /// assert_eq!( result.outputs[ 0 ].content, "hello, Ada" );
  /// ```
  #[ cfg( feature = "json_parser" ) ]
  #[ must_use ]
  pub fn process_json_command( &self, command : &str, arguments : &serde_json::Map< String, serde_json::Value >, mut context : ExecutionContext ) -> CommandResult
  {
    match verify_json_call( command, arguments, &self.registry, &context )
    {
      ControlFlow::Continue( verified ) =>
      {
        let outcome = Interpreter::new( core::slice::from_ref( &verified ), &self.registry ).run( &mut context );
        executed( command.to_string(), outcome )
      },
      ControlFlow::Break( result ) => result,
    }
  }

  ///
  /// `process_json_command` awaiting async routines on the caller's executor (features
  /// `json_parser` and `async`). The returned future is `Send`.
  ///
  #[ cfg( all( feature = "json_parser", feature = "async" ) ) ]
  pub async fn process_json_command_async( &self, command : &str, arguments : &serde_json::Map< String, serde_json::Value >, mut context : ExecutionContext ) -> CommandResult
  {
    let verified = verify_json_call( command, arguments, &self.registry, &context );
    match verified
    {
      ControlFlow::Continue( verified ) =>
      {
        let outcome = Interpreter::new( core::slice::from_ref( &verified ), &self.registry ).run_async( &mut context ).await;
        executed( command.to_string(), outcome )
      },
      ControlFlow::Break( result ) => result,
    }
  }

  ///
  /// Processes a single command string with a default execution context.
  ///
  /// This is a convenience method that creates a default execution context
  /// for simple use cases.
  #[ must_use ]
  pub fn process_command_simple( &self, command_str : &str ) -> CommandResult
  {
    self.process_command( command_str, ExecutionContext::default() )
  }

  ///
  /// Validates a command string without executing it.
  ///
  /// This method runs the command through parsing and semantic analysis
  /// but does not execute it, useful for validation scenarios.
  ///
  /// # Returns
  /// - `Ok(())` if the command is valid and would be executable
  /// - `Err(Error)` if the command has syntax or semantic errors
  #[ allow( clippy::missing_errors_doc ) ]
  pub fn validate_command( &self, command_str : &str ) -> Result< (), Error >
  {
    // Step 1: Parsing
    let instruction = self.parser.parse_repl_input( command_str )?;

    // Step 2: Semantic Analysis
    let instructions = [ instruction ];
    let analyzer = SemanticAnalyzer::new( &instructions, &self.registry );
    analyzer.analyze()?;

    Ok(())
  }

  ///
  /// Validates multiple command strings without executing them.
  ///
  /// Returns a vector of validation results, one for each command.
  /// This is useful for batch validation scenarios.
  #[ must_use ]
  pub fn validate_batch( &self, commands : &[ &str ] ) -> Vec< Result< (), Error > >
  {
    commands.iter()
    .map( | &cmd_str | self.validate_command( cmd_str ) )
    .collect()
  }

  ///
  /// Processes help requests uniformly across the framework.
  ///
  /// This method provides a standardized way to handle help requests for any registered command.
  /// It generates comprehensive help information including command description, arguments,
  /// usage examples, and metadata.
  ///
  /// # Arguments
  /// * `command_name` - The full name of the command to get help for (e.g., ".example" or ".cmd2.list")
  /// * `context` - The execution context for the help request
  ///
  /// # Returns
  /// * `Result<OutputData, Error>` - Formatted help output or error if command not found
  ///
  /// # Examples
  /// ```rust
  /// use unilang::{pipeline::Pipeline, registry::CommandRegistry, interpreter::ExecutionContext};
  ///
  /// let registry = CommandRegistry::new();
  /// let pipeline = Pipeline::new(registry);
  /// let context = ExecutionContext::default();
  ///
  /// match pipeline.process_help_request(".help", context) {
  ///     Ok(output) => println!("{}", output.content),
  ///     Err(e) => eprintln!("Help error: {}", e),
  /// }
  /// ```
  #[ allow( clippy::needless_pass_by_value ) ]
  pub fn process_help_request( &self, command_name : &str, _context : ExecutionContext ) -> Result< OutputData, Error >
  {
    match self.registry.help_for_command( command_name )
    {
      Some( help_text ) => Ok( OutputData
      {
        content : help_text,
        format : "text".to_string(),
        execution_time_ms : None,
      }),
      None => Err( Error::Registration( format!(
        "Help Error: Command '{}' not found. Use '.' to see all available commands.",
        command_name
      ))),
    }
  }
}

///
/// Convenience function to process a single command with a registry.
///
/// This is a shorthand for creating a pipeline and processing one command.
/// Useful for simple scenarios where you don't need to reuse the pipeline.
/// Note: This creates a new parser each time, so it's less efficient than reusing a Pipeline.
///
/// # Examples
/// ```rust
/// use unilang::pipeline::process_single_command;
/// use unilang::registry::CommandRegistry;
/// use unilang::interpreter::ExecutionContext;
///
/// #[allow(deprecated)]
/// let registry = CommandRegistry::new();
/// let context = ExecutionContext::default();
/// let result = process_single_command(".help", &registry, context);
/// # drop(result); // Suppress unused variable warning
/// ```
#[ must_use ]
pub fn process_single_command
(
  command_str : &str,
  registry : &CommandRegistry,
  context : ExecutionContext,
)
->
CommandResult
{
  let parser = Parser::new( UnilangParserOptions::default() );
  let mut context = context;
  execute_parsed( command_str.to_string(), parser.parse_repl_input( command_str ), registry, &mut context )
}

/// Runs one parsed instruction through semantic analysis and execution — the steps every
/// text entry point (`process_command`, `process_command_from_argv`, `process_single_command`)
/// shares once its own parser has run. A help request becomes successful output; every
/// failure keeps its structured `ErrorData` next to the message.
pub( super ) fn execute_parsed
(
  command : String,
  parsed : Result< unilang_parser::GenericInstruction, unilang_parser::error::ParseError >,
  registry : &CommandRegistry,
  context : &mut ExecutionContext,
)
->
CommandResult
{
  match analyze_parsed( &command, parsed, registry, context )
  {
    ControlFlow::Continue( verified_commands ) =>
    {
      let outcome = Interpreter::new( &verified_commands, registry ).run( context );
      executed( command, outcome )
    },
    ControlFlow::Break( result ) => result,
  }
}

/// The commands a parsed instruction verifies to, or — breaking — the finished result when
/// there is nothing to run: a parse or semantic error, or a help request.
fn analyze_parsed
(
  command : &str,
  parsed : Result< unilang_parser::GenericInstruction, unilang_parser::error::ParseError >,
  registry : &CommandRegistry,
  context : &ExecutionContext,
)
->
ControlFlow< CommandResult, Vec< VerifiedCommand > >
{
  let instruction = match parsed
  {
    Ok( instruction ) => instruction,
    Err( error ) =>
    {
      let message = format!( "Parse error: {error}" );
      return ControlFlow::Break( CommandResult::failed( command.to_string(), message, ErrorData::new( ErrorCode::ParseError, error.to_string() ) ) );
    }
  };

  let instructions = [ instruction ];
  let mut analyzer = SemanticAnalyzer::new( &instructions, registry );
  if let Some( surface ) = context.surface()
  {
    analyzer = analyzer.with_surface( surface );
  }
  match analyzer.analyze()
  {
    Ok( commands ) => ControlFlow::Continue( commands ),
    // Help requests are detected by ErrorCode, not message text, and become successful output.
    Err( Error::Execution( error_data ) ) if error_data.code == ErrorCode::HelpRequested =>
    {
      ControlFlow::Break( CommandResult::succeeded( command.to_string(), vec![ OutputData
      {
        content : error_data.message,
        format : "text".to_string(),
        execution_time_ms : None,
      }]))
    },
    Err( error ) =>
    {
      let message = format!( "Semantic analysis error: {error}" );
      ControlFlow::Break( CommandResult::failed( command.to_string(), message, error.to_error_data() ) )
    }
  }
}

/// The command a JSON call verifies to, or — breaking — the failed result.
#[ cfg( feature = "json_parser" ) ]
fn verify_json_call
(
  command : &str,
  arguments : &serde_json::Map< String, serde_json::Value >,
  registry : &CommandRegistry,
  context : &ExecutionContext,
)
->
ControlFlow< CommandResult, VerifiedCommand >
{
  let mut analyzer = SemanticAnalyzer::new( &[], registry );
  if let Some( surface ) = context.surface()
  {
    analyzer = analyzer.with_surface( surface );
  }
  match analyzer.verify_json_call( command, arguments )
  {
    Ok( verified ) => ControlFlow::Continue( verified ),
    Err( error ) => ControlFlow::Break( CommandResult::failed( command.to_string(), format!( "Semantic analysis error: {error}" ), error.to_error_data() ) ),
  }
}

/// The result of running a command's verified instructions.
fn executed( command : String, outcome : Result< Vec< OutputData >, Error > ) -> CommandResult
{
  match outcome
  {
    Ok( outputs ) => CommandResult::succeeded( command, outputs ),
    Err( error ) =>
    {
      let message = format!( "Execution error: {error}" );
      CommandResult::failed( command, message, error.to_error_data() )
    },
  }
}

///
/// Convenience function to validate a single command with a registry.
///
/// This is a shorthand for creating a pipeline and validating one command.
/// Note: This creates a new parser each time, so it's less efficient than reusing a Pipeline.
#[ allow( clippy::missing_errors_doc ) ]
pub fn validate_single_command
(
  command_str : &str,
  registry : &CommandRegistry,
)
->
Result< (), Error >
{
  // Create parser and validate command directly without Pipeline
  let parser = Parser::new( UnilangParserOptions::default() );

  // Step 1: Parsing
  let instruction = parser.parse_repl_input( command_str )?;

  // Step 2: Semantic Analysis
  let instructions = [ instruction ];
  let analyzer = SemanticAnalyzer::new( &instructions, registry );
  analyzer.analyze()?;

  Ok(())
}
