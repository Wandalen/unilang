use crate::data::CommandDefinition;
use crate::error::Error;
use std::collections::HashMap;
use super::map::DynamicCommandMap;
use super::metrics::PerformanceMetrics;
use super::traits::{ CommandRoutine, RegistryMode };

///
/// Static command registry with hybrid lookup functionality.
///
/// **Requires feature**: `static_registry` (automatically enabled by approach features like
/// `approach_yaml_single_build`, `approach_yaml_multi_build`, `approach_rust_dsl_const`, etc.)
///
/// Provides optimal performance through compile-time optimized static maps (using PHF)
/// for static commands while supporting dynamic runtime commands as fallback.
/// Static commands always take priority for predictable performance characteristics.
///
/// ## Performance Characteristics
///
/// - **Static command lookup**: O(1), typically ~80-100ns per operation
///   - Uses Perfect Hash Functions (PHF) for zero-overhead lookups
///   - Zero heap allocations during lookup
///   - 50x faster than runtime `CommandRegistry` (~4,000ns)
/// - **Dynamic command lookup**: O(1) average case with LRU caching, ~4,000ns
/// - **Hybrid mode**: Prioritizes static commands for optimal hot path performance
///
/// ## Recommended Usage Pattern
///
/// **DO NOT manually construct static maps!** Instead, declare commands in a manifest and let
/// your crate's build script generate the map with `unilang_build`:
///
/// ```text
/// # Cargo.toml
/// [dependencies]
/// unilang = "0.60"   # default features enable multi-YAML static registration
///
/// [build-dependencies]
/// unilang_build = "0.1"
///
/// // build.rs — reads unilang.commands.yaml, writes the map to this crate's OUT_DIR
/// fn main()
/// {
///   unilang_build::generate_static_registry().unwrap();
/// }
///
/// // src/main.rs — include the generated STATIC_COMMANDS, bind each command's routine
/// include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );
///
/// let mut registry = StaticCommandRegistry::from_commands( &STATIC_COMMANDS );
/// let greet = registry.command( ".greet" ).expect( "declared in unilang.commands.yaml" );
/// registry.register_typed( greet, | _command, _context | Ok( "Hello!".to_string() ) )?;
/// let pipeline = Pipeline::from_static( registry )?;
/// ```
///
/// The readme's Minimal Example is the complete program, which
/// `tests/build/downstream_static_registry.rs` builds and runs in a crate of its own.
///
/// ## Hybrid Mode Example
/// ```no_run
/// use unilang::registry::{StaticCommandRegistry, RegistryMode};
///
/// // Create registry with hybrid mode (default)
/// let mut registry = StaticCommandRegistry::new();
///
/// // Or create with specific mode
/// let mut static_only = StaticCommandRegistry::with_mode(RegistryMode::StaticOnly);
/// ```
pub struct StaticCommandRegistry {
  /// Compile-time optimized static command storage
  static_commands: Option<&'static crate::static_data::StaticCommandMap>,
  /// Dynamic command storage with intelligent caching
  dynamic_commands: DynamicCommandMap,
  /// Runtime command routines
  routines: HashMap<String, CommandRoutine>,
  /// Registry mode controlling lookup behavior
  mode: RegistryMode,
  /// Performance metrics for monitoring
  metrics: PerformanceMetrics,
}

impl std::fmt::Debug for StaticCommandRegistry
{
  fn fmt( &self, f : &mut std::fmt::Formatter< '_ > ) -> std::fmt::Result
  {
    f.debug_struct( "StaticCommandRegistry" )
      .field( "has_static_commands", &self.static_commands.is_some() )
      .field( "mode", &self.mode )
      .field( "metrics", &self.metrics )
      .field( "dynamic_commands", &self.dynamic_commands )
      .field( "routines_count", &self.routines.len() ) // CommandRoutine is Box<dyn Fn>, which doesn't impl Debug
      .finish()
  }
}

impl StaticCommandRegistry {
  /// Create a new static command registry with default hybrid mode.
  ///
  /// The registry will check static commands first, then fall back to
  /// dynamic commands for optimal performance.
  #[must_use]
  pub fn new() -> Self {
    Self {
      static_commands: None,
      dynamic_commands: DynamicCommandMap::new(RegistryMode::Hybrid),
      routines: HashMap::new(),
      mode: RegistryMode::Hybrid,
      metrics: PerformanceMetrics::default(),
    }
  }

  /// Create a static command registry with specific mode.
  ///
  /// # Arguments
  /// * `mode` - Registry operation mode controlling lookup behavior
  #[must_use]
  pub fn with_mode(mode: RegistryMode) -> Self {
    Self {
      static_commands: None,
      dynamic_commands: DynamicCommandMap::new(mode),
      routines: HashMap::new(),
      mode,
      metrics: PerformanceMetrics::default(),
    }
  }

  /// Create a static command registry from a static command map.
  ///
  /// This method initializes the registry with compile-time generated commands
  /// for zero-overhead lookups (~80ns per command).
  ///
  /// # Arguments
  /// * `commands` - Static command map (typically `&STATIC_COMMANDS` from generated code)
  ///
  /// # Examples
  /// ```text
  /// // STATIC_COMMANDS generated by build.rs
  /// let registry = StaticCommandRegistry::from_commands(&STATIC_COMMANDS);
  /// ```
  #[must_use]
  pub fn from_commands(commands: &'static crate::static_data::StaticCommandMap) -> Self {
    Self {
      static_commands: Some(commands),
      dynamic_commands: DynamicCommandMap::new(RegistryMode::Hybrid),
      routines: HashMap::new(),
      mode: RegistryMode::Hybrid,
      metrics: PerformanceMetrics::default(),
    }
  }

  /// Get a command definition using hybrid lookup with performance tracking.
  ///
  /// Lookup strategy depends on registry mode:
  /// - StaticOnly: Static registry only
  /// - DynamicOnly: Dynamic commands only
  /// - Hybrid: Static first, then dynamic fallback
  /// - Auto: Usage pattern optimization
  #[must_use]
  pub fn command_with_metrics(&mut self, name: &str) -> Option<CommandDefinition> {
    self.metrics.total_lookups += 1;

    match self.mode {
      RegistryMode::StaticOnly => {
        if let Some(static_commands) = &self.static_commands {
          if let Some(static_cmd) = static_commands.get(name) {
            self.metrics.static_lookups += 1;
            Some(static_cmd.into())
          } else {
            None
          }
        } else {
          None
        }
      }
      RegistryMode::DynamicOnly => {
        self.dynamic_commands.get(name)
      }
      RegistryMode::Hybrid | RegistryMode::Auto => {
        // Static commands take priority for performance
        if let Some(static_commands) = &self.static_commands {
          if let Some(static_cmd) = static_commands.get(name) {
            self.metrics.static_lookups += 1;
            Some(static_cmd.into())
          } else {
            // Fall back to dynamic commands
            self.dynamic_commands.get(name)
          }
        } else {
          // No static commands available, use dynamic only
          self.dynamic_commands.get(name)
        }
      }
    }
  }

  /// Get a command definition (immutable access for compatibility with CommandRegistry).
  ///
  /// This provides the same interface as CommandRegistry::command() for components
  /// like SemanticAnalyzer that require immutable registry access.
  #[must_use]
  pub fn command(&self, name: &str) -> Option<CommandDefinition> {
    self.command_readonly(name)
  }

  /// Get a command definition without updating metrics (immutable access).
  #[must_use]
  pub fn command_readonly(&self, name: &str) -> Option<CommandDefinition> {
    match self.mode {
      RegistryMode::StaticOnly => {
        self.static_commands.as_ref().and_then( | m | m.get( name ).map( | c | c.into() ) )
      }
      RegistryMode::DynamicOnly => {
        self.dynamic_commands.lookup(name)
      }
      RegistryMode::Hybrid | RegistryMode::Auto => {
        // Static commands take priority
        if let Some(static_commands) = &self.static_commands {
          if let Some(static_cmd) = static_commands.get(name) {
            Some(static_cmd.into())
          } else {
            self.dynamic_commands.lookup(name)
          }
        } else {
          // No static commands available, use dynamic only
          self.dynamic_commands.lookup(name)
        }
      }
    }
  }

  /// Registers a dynamic command, checked by the rules `CommandRegistry::register()` applies.
  ///
  /// A name either tier already holds is refused, in every mode: in hybrid mode a static
  /// command shadows a dynamic one of the same name, and `set_mode()` can change which tier
  /// lookups see. `unregister()` removes a dynamic command to make room for a replacement.
  ///
  /// # Errors
  ///
  /// `Error::Registration` when the command fails `validate_command_for_registration()` (its
  /// name, namespace, parameters or output schema), or when its full name is already registered.
  //
  // Fix(BUG-128): register validates the command and refuses a name already registered, as CommandRegistry::register does.
  // Root cause: It inserted into the dynamic map unconditionally and returned `()`, so a malformed command was accepted and a duplicate silently replaced the first, with no way to report either.
  // Pitfall: Registries meant to behave alike drift when each carries its own copy of the checks; call the shared `validate_command_for_registration` and return its error.
  pub fn register( &mut self, command : CommandDefinition ) -> Result< (), Error >
  {
    crate::command_validation::validate_command_for_registration( &command )?;
    let full_name = command.full_name();
    let static_holds = self.static_commands.as_ref().is_some_and( | commands | commands.contains_key( &full_name ) );
    if static_holds || self.dynamic_commands.contains_key( &full_name )
    {
      return Err( Error::Registration( format!(
        "Command '{full_name}' is already registered. Cannot register duplicate commands. \
        Use unregister() first to replace a dynamic command."
      )));
    }
    self.dynamic_commands.insert( full_name, command );
    Ok( () )
  }

  /// Registers a command with its executable routine, checked as `register()` checks it.
  ///
  /// This is also how a routine is bound to a static command: once per command, so a name
  /// that already has a dynamic definition or a routine is refused.
  ///
  /// # Errors
  ///
  /// `Error::Registration` when the command fails validation; `Error::Execution` with
  /// `ErrorCode::CommandAlreadyExists` when the name already has a dynamic definition or a
  /// routine, as `CommandRegistry::register_with_routine()` reports it.
  pub fn register_with_routine( &mut self, command : CommandDefinition, routine : CommandRoutine ) -> Result< (), Error >
  {
    crate::command_validation::validate_command_for_registration( &command )?;
    let full_name = command.full_name();
    if self.dynamic_commands.contains_key( &full_name ) || self.routines.contains_key( &full_name )
    {
      return Err( Error::Execution( crate::data::ErrorData::new(
        crate::data::ErrorCode::CommandAlreadyExists,
        format!( "Registration Error: Command '{full_name}' already exists. Use a different name or remove the existing command first." ),
      )));
    }
    self.routines.insert( full_name.clone(), routine );
    self.dynamic_commands.insert( full_name, command );
    Ok( () )
  }

  /// Registers a command with a typed routine (FR-REG-14).
  ///
  /// Same schema comparison as `CommandRegistry::register_typed()`, which makes this the
  /// safe way to bind a routine to a PHF command: the definition comes from YAML, the
  /// routine from Rust, and registration fails if they disagree. Otherwise identical to
  /// `register_with_routine()`.
  ///
  /// # Errors
  ///
  /// `Error::Registration` naming both schemas when the routine's schema differs from the
  /// command's declared one.
  pub fn register_typed< T, F >( &mut self, command : CommandDefinition, routine : F ) -> Result< (), Error >
  where
    T : crate::data::CommandOutput,
    F : Fn( crate::semantic::VerifiedCommand, crate::interpreter::ExecutionContext ) -> Result< T, crate::data::ErrorData > + Send + Sync + 'static,
  {
    let routine = super::typed::typed_routine( &command, routine )?;
    self.register_with_routine( command, routine )
  }

  ///
  /// Removes a dynamically-registered command, returning its definition if it existed.
  ///
  /// Only the dynamic tier is mutable at runtime — `static_commands` is a compile-time
  /// PHF map behind a `&'static` reference and cannot be modified. Calling `unregister()`
  /// on a name that exists only in the static tier returns `None`, the same as a name
  /// that was never registered at all; `contains()` can distinguish the two beforehand
  /// if that distinction matters to the caller.
  ///
  /// Returns `None` if `name` is not present in the dynamic tier.
  ///
  pub fn unregister( &mut self, name : &str ) -> Option< CommandDefinition >
  {
    let removed = self.dynamic_commands.remove( name )?;
    self.routines.remove( name );
    Some( removed )
  }

  /// Check if a command exists (static or dynamic).
  #[must_use]
  pub fn contains(&self, name: &str) -> bool {
    match self.mode {
      RegistryMode::StaticOnly => {
        if let Some(static_commands) = &self.static_commands {
          static_commands.contains_key(name)
        } else {
          false
        }
      }
      RegistryMode::DynamicOnly => {
        self.dynamic_commands.contains_key(name)
      }
      RegistryMode::Hybrid | RegistryMode::Auto => {
        let static_contains = if let Some(static_commands) = &self.static_commands {
          static_commands.contains_key(name)
        } else {
          false
        };
        static_contains || self.dynamic_commands.contains_key(name)
      }
    }
  }

  /// Get all static command names.
  #[must_use]
  pub fn static_commands(&self) -> Vec<String> {
    if matches!(self.mode, RegistryMode::DynamicOnly) {
      Vec::new()
    } else if let Some(static_commands) = &self.static_commands {
      static_commands.keys().map(|k| (*k).to_string()).collect()
    } else {
      Vec::new()
    }
  }

  /// Get all dynamic command names.
  #[must_use]
  pub fn dynamic_commands(&self) -> Vec<String> {
    if matches!(self.mode, RegistryMode::StaticOnly) {
      Vec::new()
    } else {
      self.dynamic_commands.iter().map(|(k, _)| k.clone()).collect()
    }
  }

  /// Get all command names (static and dynamic).
  #[must_use]
  pub fn all_commands(&self) -> Vec<String> {
    let mut commands = self.static_commands();
    commands.extend(self.dynamic_commands());
    commands.sort();
    commands.dedup();
    commands
  }

  /// Get current registry mode.
  #[must_use]
  pub fn mode(&self) -> RegistryMode {
    self.mode
  }

  /// Set registry mode.
  pub fn set_mode(&mut self, mode: RegistryMode) {
    self.mode = mode;
    self.dynamic_commands.set_mode(mode);
  }

  /// Get performance metrics.
  #[must_use]
  pub fn performance_metrics(&self) -> &PerformanceMetrics {
    &self.metrics
  }

  /// Clear all dynamic commands and reset metrics.
  pub fn clear(&mut self) {
    self.dynamic_commands = DynamicCommandMap::new(self.mode);
    self.routines.clear();
    self.metrics = PerformanceMetrics::default();
  }

  /// Get command routine for execution.
  #[must_use]
  pub fn routine(&self, name: &str) -> Option<&CommandRoutine> {
    self.routines.get(name)
  }

  /// Get all commands as a HashMap (for compatibility with CommandRegistry interface).
  ///
  /// This method provides the same interface as CommandRegistry::commands() for seamless
  /// integration with components like SemanticAnalyzer that expect this method.
  #[must_use]
  pub fn commands(&self) -> std::collections::HashMap<String, crate::data::CommandDefinition> {
    let mut all_commands = std::collections::HashMap::new();

    // Add static commands if not in DynamicOnly mode
    if !matches!(self.mode, RegistryMode::DynamicOnly) {
      if let Some(static_commands) = &self.static_commands {
        for (name, static_cmd) in static_commands.entries() {
          all_commands.insert((*name).to_string(), (*static_cmd).into());
        }
      }
    }

    // Add dynamic commands if not in StaticOnly mode
    if !matches!(self.mode, RegistryMode::StaticOnly) {
      for (name, cmd) in self.dynamic_commands.iter() {
        all_commands.insert(name.clone(), cmd.clone());
      }
    }

    all_commands
  }

  /// Get formatted help text for a command.
  ///
  /// Mirrors `CommandRegistry::help_for_command()`, rendering through the same
  /// `unilang::help::command_help_text()`, and backs this registry's
  /// `CommandRegistryTrait::help_for_command()`.
  #[must_use]
  pub fn help_for_command(&self, command_name: &str) -> Option<String> {
    self.command_readonly(command_name).map( |cmd_def| self.format_help_text(&cmd_def) )
  }

  /// Format help text for a command definition (internal helper).
  fn format_help_text(&self, cmd_def: &crate::data::CommandDefinition) -> String {
    crate::help::command_help_text( cmd_def )
  }

  /// Get number of static commands available.
  #[must_use]
  pub fn static_command_count(&self) -> usize {
    if matches!(self.mode, RegistryMode::DynamicOnly) {
      0
    } else if let Some(static_commands) = &self.static_commands {
      static_commands.len()
    } else {
      0
    }
  }

  /// Get number of dynamic commands registered.
  #[must_use]
  pub fn dynamic_command_count(&self) -> usize {
    if matches!(self.mode, RegistryMode::StaticOnly) {
      0
    } else {
      self.dynamic_commands.iter().count()
    }
  }

  /// Consume this registry and return its routines map.
  ///
  /// Used by `TryFrom<StaticCommandRegistry> for CommandRegistry` to transfer
  /// routines without cloning. For non-consuming access use `routine()`.
  #[ must_use ]
  pub fn into_routines( self ) -> HashMap< String, CommandRoutine >
  {
    self.routines
  }
}

impl Default for StaticCommandRegistry {
  fn default() -> Self {
    Self::new()
  }
}

impl super::traits::CommandRegistryTrait for StaticCommandRegistry {
  fn command(&self, name: &str) -> Option<crate::data::CommandDefinition> {
    self.command(name)
  }

  fn commands(&self) -> std::collections::HashMap<String, crate::data::CommandDefinition> {
    self.commands()
  }

  fn routine(&self, name: &str) -> Option<&CommandRoutine> {
    self.routine(name)
  }

  fn help_for_command(&self, command_name: &str) -> Option<String> {
    self.help_for_command(command_name)
  }
}
