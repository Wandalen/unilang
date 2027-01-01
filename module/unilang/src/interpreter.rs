//!
//! The interpreter for the Unilang framework.
//!

mod cancellation;
mod execution_context;
#[ cfg( feature = "async" ) ]
mod async_execution;

/// Internal namespace.
mod private
{
  use crate::data::{ ErrorData, ErrorCode, OutputData, OutputConformance, ErrorConformance };
  use crate::error::Error;
  use crate::semantic::VerifiedCommand;
  use super::execution_context::ExecutionContext;

///
/// The interpreter for Unilang commands.
///
/// This struct takes a list of verified commands and executes them sequentially.
#[ derive() ]
#[ allow( missing_debug_implementations ) ]
pub struct Interpreter< 'a >
{
  commands : & 'a [ VerifiedCommand ],
  /// Reference to the registry for accessing command routines
  registry : & 'a crate::registry::CommandRegistry,
}

impl< 'a > Interpreter< 'a >
{
  ///
  /// Creates a new `Interpreter`.
  ///
  #[ must_use ]
  pub fn new
  (
    commands : & 'a [ VerifiedCommand ],
    registry : & 'a crate::registry::CommandRegistry,
  )
  -> Self
  {
    Self { commands, registry }
  }

  ///
  /// Runs the commands and returns a list of outputs or an error.
  ///
  /// No command starts once the caller has cancelled or its deadline has passed; a sync
  /// routine already running checks for itself. A command registered with an async routine
  /// (feature `async`) runs on the calling thread, which parks while the routine waits;
  /// cancelling interrupts the wait at once, and the deadline once it passes.
  ///
  /// ## Performance Monitoring
  ///
  /// Each command's execution time is automatically captured and included in the
  /// `OutputData` result via the `execution_time_ms` field. This allows for
  /// performance tracking and optimization of command routines.
  #[allow(clippy::missing_errors_doc)]
  pub fn run
  (
    &self,
    context : &mut ExecutionContext,
  )
  -> Result< Vec< OutputData >, Error >
  {
    let mut results = Vec::new();
    for command in self.commands
    {
      context.check_interrupted().map_err( Error::Execution )?;
      if let Some( listing ) = self.global_help( command, context )
      {
        return Ok( vec![ listing ] );
      }

      let start_time = std::time::Instant::now();
      let outcome = self.call_blocking( command, context )?;
      results.push( finish( command, outcome, start_time.elapsed() )? );
    }
    Ok( results )
  }

  ///
  /// Runs the commands like `run`, awaiting async routines (feature `async`) on the caller's
  /// executor — any executor: unilang depends on none.
  ///
  /// Cancelling the context's token interrupts a waiting async routine at once: its future is
  /// dropped and the command fails with `Cancelled`. The deadline is checked before each
  /// command and each time a routine's future is polled, but nothing wakes a waiting routine
  /// when it passes; to interrupt one at the deadline, also bound the call with your runtime's
  /// timeout. A sync routine runs inline, blocking the executor's thread, as in `run`.
  ///
  /// # Errors
  ///
  /// As `run`.
  #[ cfg( feature = "async" ) ]
  pub async fn run_async( &self, context : &mut ExecutionContext ) -> Result< Vec< OutputData >, Error >
  {
    let mut results = Vec::new();
    for command in self.commands
    {
      context.check_interrupted().map_err( Error::Execution )?;
      if let Some( listing ) = self.global_help( command, context )
      {
        return Ok( vec![ listing ] );
      }

      let start_time = std::time::Instant::now();
      let outcome = match self.registry.async_routine( &command.definition.full_name() )
      {
        Some( routine ) => super::async_execution::call( routine, command, context ).await,
        None => self.call_blocking( command, context )?,
      };
      results.push( finish( command, outcome, start_time.elapsed() )? );
    }
    Ok( results )
  }

  /// The global `.help` listing, generated from the registry (limited to the context's
  /// surface) rather than by the mandatory help routine's fixed text; `None` for any other
  /// command.
  fn global_help( &self, command : &VerifiedCommand, context : &ExecutionContext ) -> Option< OutputData >
  {
    if command.definition.full_name() != ".help"
    {
      return None;
    }
    let mut help_gen = crate::help::HelpGenerator::new( self.registry );
    if let Some( surface ) = context.surface()
    {
      help_gen = help_gen.with_surface( surface );
    }
    Some( OutputData
    {
      content : help_gen.list_commands_filtered( None ),
      format : "text".to_string(),
      execution_time_ms : Some( 0 ),
    })
  }

  /// Calls the command's routine on this thread: a sync routine directly, an async one
  /// (feature `async`) until its future finishes or the caller interrupts it.
  fn call_blocking( &self, command : &VerifiedCommand, context : &ExecutionContext ) -> Result< Outcome, Error >
  {
    // EXPLICIT COMMAND NAMING (FR-REG-6): command names are used exactly as registered.
    let full_command_name = command.definition.full_name();
    if let Some( routine ) = self.registry.routine( &full_command_name )
    {
      return Ok( std::panic::catch_unwind( std::panic::AssertUnwindSafe( ||
      {
        routine( command.clone(), context.clone() )
      })));
    }
    #[ cfg( feature = "async" ) ]
    if let Some( routine ) = self.registry.async_routine( &full_command_name )
    {
      return Ok( super::async_execution::block_on( super::async_execution::call( routine, command, context ), context.deadline() ) );
    }
    Err( Error::Execution( ErrorData::new(
      ErrorCode::InternalError,
      format!( "Internal Error: No executable routine found for command '{}'. This is a system error, please report it.", command.definition.name().as_str() ),
    )))
  }
}

/// What a command's routine produced: its result, or the panic it raised.
pub( crate ) type Outcome = std::thread::Result< Result< OutputData, ErrorData > >;

/// Turns a routine's outcome into the command's output or error — the step sync and async
/// routines share.
fn finish( command : &VerifiedCommand, outcome : Outcome, elapsed : std::time::Duration ) -> Result< OutputData, Error >
{
  let full_command_name = command.definition.full_name();
  match outcome
  {
    Ok( Ok( mut output ) ) =>
    {
      // FR-SCHEMA-7: a mandatory schema can still be wrong. Debug builds catch a routine
      // whose output contradicts its own declaration before any consumer trusts it;
      // release builds skip the cost (hosts can call `check_output()` themselves).
      if cfg!( debug_assertions )
      {
        if let Err( mismatch ) = command.definition.output_schema().check_output( &output )
        {
          return Err( Error::Execution( ErrorData::new(
            ErrorCode::InternalError,
            format!(
              "Internal Error: Command '{}' returned output that doesn't match its declared output_schema \
              (kind '{}', format '{}'): {}. This is a bug in the command implementation.",
              full_command_name,
              command.definition.output_schema().kind,
              output.format,
              mismatch
            ),
          )));
        }
      }

      // Add execution timing to output
      output.execution_time_ms = Some( elapsed.as_millis() as u64 );
      Ok( output )
    },
    Ok( Err( error_data ) ) =>
    {
      // The failure-side twin of FR-SCHEMA-7: debug builds catch a routine reporting a
      // custom code its command doesn't declare, or details shaped other than declared.
      if cfg!( debug_assertions )
      {
        if let Err( mismatch ) = command.definition.error_schema().check_error( &error_data )
        {
          return Err( Error::Execution( ErrorData::with_source(
            ErrorCode::InternalError,
            format!(
              "Internal Error: Command '{full_command_name}' reported an error that doesn't match its declared \
              error_schema: {mismatch}. This is a bug in the command implementation."
            ),
            error_data,
          )));
        }
      }
      Err( Error::Execution( error_data ) )
    },
    Err( _panic_info ) =>
    {
      Err( Error::Execution( ErrorData::new(
        ErrorCode::InternalError,
        format!(
          "Internal Error: Command handler for '{}' panicked. \
          This is a bug in the command implementation.",
          command.definition.name().as_str()
        ),
      )))
    }
  }
}

}

mod_interface::mod_interface!
{
  exposed use execution_context::{ ExecutionContext, OutputSink };
  exposed use cancellation::{ CancellationToken, Cancelled };
  exposed use private::Interpreter;

  prelude use execution_context::ExecutionContext;
  prelude use cancellation::CancellationToken;
  prelude use private::Interpreter;
}
