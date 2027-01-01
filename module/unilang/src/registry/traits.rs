use crate::data::{ ErrorData, OutputData };
use crate::interpreter::ExecutionContext;

/// Type alias for a command routine.
/// A routine takes a `VerifiedCommand` and an `ExecutionContext`, and returns a `Result` of `OutputData` or `ErrorData`.
pub type CommandRoutine = Box< dyn Fn( crate::semantic::VerifiedCommand, ExecutionContext ) -> Result< OutputData, ErrorData > + Send + Sync + 'static >;

/// The future an async routine returns: boxed and `Send`, so any executor can drive it.
#[ cfg( feature = "async" ) ]
pub type CommandFuture = core::pin::Pin< Box< dyn core::future::Future< Output = Result< OutputData, ErrorData > > + Send + 'static > >;

/// Type alias for an async command routine (feature `async`): like `CommandRoutine`, but it
/// returns a future. Registered with `CommandRegistry::register_async`.
#[ cfg( feature = "async" ) ]
pub type AsyncCommandRoutine = Box< dyn Fn( crate::semantic::VerifiedCommand, ExecutionContext ) -> CommandFuture + Send + Sync + 'static >;

/// Registry operation mode for hybrid command lookup optimization
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegistryMode {
  /// Only static commands are used (compile-time optimized lookup only)
  StaticOnly,
  /// Only dynamic commands are used (HashMap lookup only)
  DynamicOnly,
  /// Hybrid mode with both static and dynamic commands (default)
  #[default]
  Hybrid,
  /// Automatic mode selection based on usage patterns
  Auto,
}

// Fix(BUG-144): the doc states what the trait is — the read interface both registries
//   implement — instead of naming consumers that take the concrete `CommandRegistry`.
// Root cause: the doc described planned genericity of Pipeline, SemanticAnalyzer and
//   Interpreter that was never implemented, and nothing compiled the claim.
// Pitfall: an interface doc naming its consumers goes stale when they aren't migrated;
//   show generic use in a compiled example instead of listing names.
/// The read interface both registry types implement: `CommandRegistry` and
/// `StaticCommandRegistry`.
///
/// Code that only reads commands can be generic over it. `Pipeline`, `SemanticAnalyzer` and
/// `Interpreter` take the concrete `CommandRegistry`; convert a `StaticCommandRegistry` with
/// `CommandRegistry::from` to run commands from it.
///
/// # Examples
///
/// ```rust
/// use unilang::registry::{ CommandRegistry, CommandRegistryTrait };
///
/// fn command_names( registry : &impl CommandRegistryTrait ) -> Vec< String >
/// {
///   let mut names : Vec< String > = registry.commands().into_keys().collect();
///   names.sort();
///   names
/// }
///
/// assert!( command_names( &CommandRegistry::new() ).contains( &".help".to_string() ) );
/// ```
pub trait CommandRegistryTrait {
  /// Get a command definition by name.
  fn command(&self, name: &str) -> Option<crate::data::CommandDefinition>;

  /// Get all commands as a HashMap.
  fn commands(&self) -> std::collections::HashMap<String, crate::data::CommandDefinition>;

  /// Get a command routine for execution.
  fn routine(&self, name: &str) -> Option<&CommandRoutine>;

  /// Get formatted help text for a command.
  fn help_for_command(&self, command_name: &str) -> Option<String>;
}
