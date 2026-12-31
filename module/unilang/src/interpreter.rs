//!
//! The interpreter for the Unilang framework.
//!

/// Internal namespace.
mod private
{
  use crate::data::{ ErrorData, ErrorCode, OutputData };
  use crate::error::Error;
  use crate::semantic::VerifiedCommand;

///
/// The execution context for a command.
///
/// This struct holds all the necessary information for a command to be
/// executed, such as global arguments, configuration, and I/O streams.
///
/// `Interpreter::run` takes this by `&mut` and clones it once per command before
/// handing the clone to that command's routine (`CommandRoutine` receives `ExecutionContext`
/// by value, not by reference). `trace_id` and `deadline` are plain read-only data, so the
/// per-call clone is exactly what a routine should see. `cancelled` is specifically
/// `Option<Arc<AtomicBool>>` rather than a plain `bool` so that cloning still shares the
/// same underlying flag — a caller holding the original `Arc` can request cancellation from
/// another thread after routines have already received their cloned context, and a routine
/// that polls `is_cancelled()` will observe it.
#[ derive( Debug, Default, Clone ) ]
pub struct ExecutionContext
{
  /// Optional correlation identifier for distributed tracing / log correlation across a command's execution.
  pub trace_id : Option< String >,
  /// Optional wall-clock deadline. A routine **may** check `is_deadline_exceeded()` to abort
  /// long-running work before a caller-imposed timeout; the framework does not enforce this itself.
  pub deadline : Option< std::time::Instant >,
  /// Optional cooperative cancellation flag. A routine **may** poll `is_cancelled()` to detect
  /// caller-requested cancellation; nothing interrupts a routine that never checks it.
  pub cancelled : Option< std::sync::Arc< std::sync::atomic::AtomicBool > >,
}

impl ExecutionContext
{
  /// Returns `true` if a `deadline` is set and has already passed.
  ///
  /// Returns `false` when no deadline is set — a context with no deadline never "exceeds" one.
  #[ must_use ]
  pub fn is_deadline_exceeded( &self ) -> bool
  {
    self.deadline.is_some_and( | d | std::time::Instant::now() >= d )
  }

  /// Returns `true` if cancellation has been requested via the shared `cancelled` flag.
  ///
  /// Returns `false` when no cancellation flag is set.
  #[ must_use ]
  pub fn is_cancelled( &self ) -> bool
  {
    self.cancelled.as_ref().is_some_and( | flag | flag.load( std::sync::atomic::Ordering::Relaxed ) )
  }
}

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
  /// This method currently does not return errors directly from command execution,
  /// but it is designed to propagate `Error` from command routines in future implementations.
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
      // For now, just print the command to simulate execution
      // println!( "Executing: {command:?}" );

      // EXPLICIT COMMAND NAMING (FR-REG-6): Use command names exactly as registered
      // Following the governing principle: minimum implicit magic!
      // Command names are now required to have dot prefixes and are used as-is
      let full_command_name = command.definition.full_name();

      // Special handling for .help - generate dynamic help using HelpGenerator
      // instead of using the broken mandatory help routine with hardcoded text
      if full_command_name == ".help"
      {
        let help_gen = crate::help::HelpGenerator::new( self.registry );
        let help_content = help_gen.list_commands_filtered( None );

        return Ok( vec![ OutputData
        {
          content : help_content,
          format : "text".to_string(),
          execution_time_ms : Some( 0 ),
        }]);
      }

      let routine = self.registry.routine( &full_command_name ).ok_or_else( ||
      {
        Error::Execution( ErrorData::new(
          ErrorCode::InternalError,
          format!( "Internal Error: No executable routine found for command '{}'. This is a system error, please report it.", command.definition.name().as_str() ),
        ))
      })?;

      // Capture execution timing
      let start_time = std::time::Instant::now();
      let output_or_error = std::panic::catch_unwind( std::panic::AssertUnwindSafe( ||
      {
        routine( command.clone(), context.clone() )
      }));
      let execution_time_ms = start_time.elapsed().as_millis() as u64;

      match output_or_error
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
          output.execution_time_ms = Some( execution_time_ms );
          results.push( output );
        },
        Ok( Err( error_data ) ) => return Err( Error::Execution( error_data ) ),
        Err( _panic_info ) =>
        {
          return Err( Error::Execution( ErrorData::new(
            ErrorCode::InternalError,
            format!(
              "Internal Error: Command handler for '{}' panicked. \
              This is a bug in the command implementation.",
              command.definition.name().as_str()
            ),
          )));
        }
      }
    }
    Ok( results )
  }
}

}

mod_interface::mod_interface!
{
  exposed use private::ExecutionContext;
  exposed use private::Interpreter;
  
  prelude use private::ExecutionContext;
  prelude use private::Interpreter;
}
