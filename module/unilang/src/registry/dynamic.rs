use crate::data::{ CommandDefinition, ErrorData, ErrorCode };
use crate::error::Error;
use std::collections::HashMap;
use std::sync::Arc;
use super::metrics::PerformanceMetrics;
use super::traits::{ CommandRoutine, RegistryMode };
use super::version_requirement::VersionRequirement;
use super::map::DynamicCommandMap;
use super::builder::CommandRegistryBuilder;

///
/// A registry for commands, responsible for storing and managing all
/// available command definitions.
///
/// Uses a hybrid model: static commands are stored in a compile-time optimized registry for zero overhead,
/// while dynamic commands are stored in an optimized `DynamicCommandMap` with
/// intelligent caching for runtime flexibility and performance.
///
/// Cloning is cheap enough for copy-on-write updates (`SharedCommandRegistry`): definitions
/// are copied, routines are shared.
///
#[ derive( Clone ) ]
pub struct CommandRegistry
{
  /// Optimized dynamic command storage with intelligent caching
  pub( super ) dynamic_commands : DynamicCommandMap,
  /// A map of command names to their executable routines, shared between clones.
  pub( super ) routines : HashMap< String, Arc< CommandRoutine > >,
  /// Routines registered with `register_async`; a command has a routine here or in `routines`.
  #[ cfg( feature = "async" ) ]
  pub( super ) async_routines : HashMap< String, Arc< super::traits::AsyncCommandRoutine > >,
  /// Opt-in fallback command name for empty-path invocations that carry arguments (FR-REG-10).
  pub( super ) default_command : Option< String >,
  // NOTE: help_conventions_enabled field removed - help is now mandatory for all commands
}

impl std::fmt::Debug for CommandRegistry
{
  fn fmt( &self, f : &mut std::fmt::Formatter< '_ > ) -> std::fmt::Result
  {
    let mut debug = f.debug_struct( "CommandRegistry" );
    debug
      .field( "dynamic_commands", &self.dynamic_commands )
      .field( "routines_count", &self.routines.len() ); // CommandRoutine is Box<dyn Fn>, which doesn't impl Debug
    #[ cfg( feature = "async" ) ]
    debug.field( "async_routines_count", &self.async_routines.len() );
    debug.field( "default_command", &self.default_command ).finish()
  }
}

impl CommandRegistry
{
  ///
  /// Creates a new, empty `CommandRegistry` for runtime command registration.
  ///
  /// ## ⚠️ Performance Notice
  ///
  /// Runtime command registration has **10-50x slower performance** than compile-time registration.
  ///
  /// ## When to Use This Constructor
  ///
  /// ✅ **Appropriate for:**
  /// - REPL applications requiring interactive command definition
  /// - Plugin systems with runtime command loading
  /// - Prototyping and rapid development workflows
  ///
  /// ⚡ **For production CLIs, use instead:**
  /// ```text
  /// StaticCommandRegistry::from_commands(&STATIC_COMMANDS)  // 50x faster
  /// ```
  ///
  /// ## Recommended Alternative for Production
  ///
  /// ```text
  /// // In build.rs, with unilang_build in [build-dependencies]:
  /// fn main() { unilang_build::generate_static_registry().unwrap(); }
  ///
  /// // In your application:
  /// include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );
  /// let registry = StaticCommandRegistry::from_commands(&STATIC_COMMANDS);
  /// ```
  ///
  #[ must_use ]
  pub fn new() -> Self
  {
    let mut registry = Self
    {
      dynamic_commands : DynamicCommandMap::new(RegistryMode::default()),
      routines : HashMap::new(),
      #[ cfg( feature = "async" ) ]
      async_routines : HashMap::new(),
      default_command : None,
    };

    // MANDATORY GLOBAL HELP COMMAND - NO FLEXIBILITY
    // Every registry MUST have a global .help command - this is non-negotiable
    registry.register_mandatory_global_help_command();

    registry
  }

  ///
  /// Retrieves a command definition by name using hybrid lookup.
  ///
  /// This is the backward-compatible version that doesn't update metrics
  /// or use caching to maintain immutable access.
  ///
  #[ must_use ]
  pub fn command( &self, name : &str ) -> Option< CommandDefinition >
  {
    // CommandRegistry only handles dynamic commands
    // For static command support, use StaticCommandRegistry instead
    self.dynamic_commands.lookup( name )
  }

  ///
  /// Retrieves a command definition by name using optimized hybrid lookup with metrics.
  ///
  /// This version updates performance metrics and uses intelligent caching.
  /// The lookup strategy depends on the registry mode:
  /// - StaticOnly: Only check static registry
  /// - DynamicOnly: Only check dynamic commands
  /// - Hybrid: Check static first, then dynamic (default)
  /// - Auto: Use usage patterns to optimize lookup order
  ///
  #[ must_use ]
  pub fn command_optimized( &mut self, name : &str ) -> Option< CommandDefinition >
  {
    // CommandRegistry only handles dynamic commands
    // For static command support with optimized lookup, use StaticCommandRegistry instead
    self.dynamic_commands.get( name )
  }

  ///
  /// Registers a command, adding it to the dynamic registry.
  ///
  /// **Automatic Help Generation:** When `command.auto_help_enabled()` is `true` (default),
  /// this method automatically generates a `.command.help` variant, ensuring all registered
  /// commands appear in help listings.
  ///
  /// This prevents the help divergence bug where commands are registered but invisible
  /// in help output.
  ///
  /// **Validation:** This method validates the command definition before registration,
  /// checking for proper naming conventions, namespace format, and parameter storage types.
  /// This ensures both `register()` and `register_with_routine()` enforce identical invariants.
  ///
  /// **Duplicate Detection:** If a command with the same name already exists, this method
  /// returns an error. To replace an existing command, use `unregister()` first or use
  /// `register_or_replace()` for explicit overwrite behavior.
  ///
  /// Note: Static commands cannot be overwritten and will take precedence in lookups.
  ///
  /// # Errors
  ///
  /// Returns `Error::Registration` if:
  /// - Command name doesnt start with '.' prefix
  /// - Namespace is non-empty but doesnt start with '.' prefix
  /// - Parameter has `multiple:true` but non-List storage type
  /// - Output schema is malformed (FR-SCHEMA-5)
  /// - Command with same name already exists (duplicate)
  pub fn register( &mut self, command : CommandDefinition ) -> Result< (), Error >
  {
    // VALIDATION: Enforce same invariants as register_with_routine (Phase 1 Fix)
    // This closes the code path divergence vulnerability where register() didn't validate
    // but register_with_routine() did, allowing invalid commands via one path.
    crate::command_validation::validate_command_for_registration( &command )?;

    let full_name = command.full_name();

    // DUPLICATE DETECTION: Prevent silent overwrite (Phase 1 Fix)
    // Previously, duplicate registration silently overwrote the first command.
    // This caused production bugs where first registration disappeared without warning.
    if self.dynamic_commands.contains_key( &full_name )
    {
      return Err( Error::Registration( format!(
        "Command '{}' is already registered. Cannot register duplicate commands. \
        Use unregister() first or register_or_replace() for explicit overwrite.",
        full_name
      )));
    }

    self.insert_with_auto_help( full_name, command );
    Ok(())
  }

  ///
  /// Registers a command, replacing any dynamic command already registered under the same
  /// full name — the explicit-overwrite alternative `register()`'s duplicate error points to.
  ///
  /// Equivalent to `unregister()` followed by `register()`, except validation runs before
  /// anything is removed: a replacement that fails validation returns `Err` and leaves the
  /// existing command, its help companion, and its routine untouched. The help companion is
  /// regenerated from the replacement. Like `unregister()`, a successful replacement drops the
  /// old command's routine — to replace a routine-bound command, use `unregister()` followed
  /// by `register_with_routine()`.
  ///
  /// Returns the replaced definition, or `None` if nothing was registered under that name.
  ///
  /// # Errors
  ///
  /// Returns `Error::Registration` under the same validation rules as `register()`.
  pub fn register_or_replace( &mut self, command : CommandDefinition ) -> Result< Option< CommandDefinition >, Error >
  {
    crate::command_validation::validate_command_for_registration( &command )?;

    let full_name = command.full_name();
    let previous = self.unregister( &full_name );
    self.insert_with_auto_help( full_name, command );
    Ok( previous )
  }

  /// Inserts an already-validated definition plus its auto-generated help companion.
  fn insert_with_auto_help( &mut self, full_name : String, command : CommandDefinition )
  {
    self.dynamic_commands.insert( full_name.clone(), command.clone() );

    if command.auto_help_enabled() && !crate::command_validation::is_help_command( &full_name )
    {
      let help_command = command.generate_help_command();
      let help_name = crate::command_validation::make_help_command_name( &full_name );

      if !self.dynamic_commands.contains_key( &help_name )
      {
        self.dynamic_commands.insert( help_name.clone(), help_command );
        let help_routine = self.create_help_routine( &command );
        self.routines.insert( help_name, Arc::new( help_routine ) );
      }
    }
  }

  ///
  /// Registers a command with its executable routine at runtime.
  ///
  /// ## ⚠️ Performance Notice
  ///
  /// Runtime command registration has **10-50x slower performance** than compile-time registration.
  ///
  /// ## When to Use This Method
  ///
  /// ✅ **Appropriate for:**
  /// - REPL applications requiring interactive command definition
  /// - Plugin systems where commands are loaded from external sources
  /// - Prototyping and rapid development workflows
  ///
  /// ⚡ **For production CLI applications:**
  /// Generate the command definitions at build time with `unilang_build`, called from your
  /// crate's `build.rs`, and load them with `StaticCommandRegistry::from_commands(&STATIC_COMMANDS)`
  /// for zero-cost lookups.
  ///
  /// # Arguments
  ///
  /// * `command_def` - The command definition
  /// * `routine` - The function that executes the command logic
  ///
  /// # Errors
  ///
  /// Returns an `Error::Registration` if a command with the same name
  /// is already registered and cannot be overwritten (e.g., if it was
  /// a compile-time registered command).
  ///
  pub fn register_with_routine( &mut self, command_def : &CommandDefinition, routine : CommandRoutine ) -> Result< (), Error >
  {
    // EXPLICIT COMMAND NAMING ENFORCEMENT (FR-REG-6)
    // Following the governing principle: minimum implicit magic!

    // Validate command definition using centralized validation module
    crate::command_validation::validate_command_for_registration( command_def )?;

    // Build full command name using CommandDefinition's method
    let full_name = command_def.full_name();
    // Check if command exists in dynamic registry
    // Note: Static command conflicts should be checked by StaticCommandRegistry
    if self.dynamic_commands.contains_key( &full_name )
    {
      return Err( Error::Execution( ErrorData::new(
        ErrorCode::CommandAlreadyExists,
        format!( "Registration Error: Command '{full_name}' already exists. Use a different name or remove the existing command first." ),
      )));
    }

    // Register the main command
    self.dynamic_commands.insert( full_name.clone(), command_def.clone() );
    self.routines.insert( full_name.clone(), Arc::new( routine ) );

    // AUTO HELP GENERATION - Respects auto_help_enabled field
    // Generate help command only if auto_help_enabled is true
    if command_def.auto_help_enabled() && !crate::command_validation::is_help_command( &full_name )
    {
      let help_command = command_def.generate_help_command();
      let help_routine = self.create_help_routine( command_def );

      // Register the auto-generated help command
      let help_name = crate::command_validation::make_help_command_name( &full_name );
      if !self.dynamic_commands.contains_key( &help_name )
      {
        self.dynamic_commands.insert( help_name.clone(), help_command );
        self.routines.insert( help_name, Arc::new( help_routine ) );
      }
    }

    Ok(())
  }

  ///
  /// Registers a command with a typed routine (FR-REG-14).
  ///
  /// The routine returns any `T : CommandOutput` instead of `OutputData`. Before anything is
  /// registered, `T`'s schema is compared with the command's declared `output_schema` —
  /// kind, field names, field kinds, field optionality; descriptions and field order aren't
  /// compared — so a definition loaded from YAML can't drift from the routine bound to it.
  /// Otherwise identical to `register_with_routine()`.
  ///
  /// # Errors
  ///
  /// `Error::Registration` naming both schemas when they differ, plus everything
  /// `register_with_routine()` returns.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ CommandDefinition, Kind };
  /// use unilang::registry::CommandRegistry;
  ///
  /// let mut registry = CommandRegistry::new();
  /// let count = CommandDefinition::former()
  ///   .name( ".count" )
  ///   .description( "Counts things" )
  ///   .output_schema( Kind::Integer )
  ///   .end();
  /// registry.register_typed( &count, | _cmd, _ctx | Ok( 42_i64 ) ).unwrap();
  ///
  /// let drifted = CommandDefinition::former()
  ///   .name( ".drifted" )
  ///   .description( "Declares text but returns a number" )
  ///   .output_schema( Kind::String )
  ///   .end();
  /// assert!( registry.register_typed( &drifted, | _cmd, _ctx | Ok( 42_i64 ) ).is_err() );
  /// ```
  pub fn register_typed< T, F >( &mut self, command_def : &CommandDefinition, routine : F ) -> Result< (), Error >
  where
    T : crate::data::CommandOutput,
    F : Fn( crate::semantic::VerifiedCommand, crate::interpreter::ExecutionContext ) -> Result< T, ErrorData > + Send + Sync + 'static,
  {
    let routine = super::typed::typed_routine( command_def, routine )?;
    self.register_with_routine( command_def, routine )
  }

  ///
  /// Registers a command with an async routine (feature `async`); otherwise identical to
  /// `register()` plus a routine.
  ///
  /// `Pipeline::process_command_async` awaits the routine on the caller's executor, and the
  /// sync entry points block on it, so one registration serves both. Cancellation reaches a
  /// waiting routine through its `ExecutionContext` (`Interpreter::run_async`).
  ///
  /// # Errors
  ///
  /// Everything `register()` returns.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ CommandDefinition, Kind, OutputData };
  /// use unilang::registry::CommandRegistry;
  ///
  /// let mut registry = CommandRegistry::new();
  /// let fetch = CommandDefinition::former().name( ".fetch" ).description( "Fetches" ).output_schema( Kind::String ).end();
  /// registry.register_async( &fetch, Box::new( | _cmd, _ctx | Box::pin( async { Ok( OutputData::new( "fetched", "text" ) ) } ) ) ).unwrap();
  ///
  /// let result = unilang::pipeline::Pipeline::new( registry ).process_command_simple( ".fetch" );
  /// assert_eq!( result.outputs[ 0 ].content, "fetched" );
  /// ```
  #[ cfg( feature = "async" ) ]
  pub fn register_async( &mut self, command_def : &CommandDefinition, routine : super::traits::AsyncCommandRoutine ) -> Result< (), Error >
  {
    self.register( command_def.clone() )?;
    self.async_routines.insert( command_def.full_name(), Arc::new( routine ) );
    Ok( () )
  }

  ///
  /// Removes a dynamically-registered command, returning its definition if it existed.
  ///
  /// This is the method `register()` and `register_with_routine()` already point users at
  /// in their duplicate-registration error messages — closing that previously-dangling
  /// reference. Also removes the command's auto-generated `.{name}.help` companion
  /// (mirroring the same `auto_help_enabled()` condition `register()` uses to create it),
  /// so unregistering a command never leaves an orphaned help entry behind.
  ///
  /// Only the dynamic tier is affected. This type has no static tier at all — for
  /// `StaticCommandRegistry`, see its own `unregister()`, which likewise can only ever
  /// remove from its dynamic tier.
  ///
  /// Note: this does not special-case the mandatory global `.help` command — calling
  /// `unregister( ".help" )` removes it like any other command. Callers that depend on
  /// global help remaining present should avoid unregistering it, or re-register it afterward.
  ///
  /// Returns `None` if `name` was not registered.
  pub fn unregister( &mut self, name : &str ) -> Option< CommandDefinition >
  {
    let removed = self.dynamic_commands.remove( name )?;
    self.routines.remove( name );
    #[ cfg( feature = "async" ) ]
    self.async_routines.remove( name );

    if removed.auto_help_enabled()
    {
      let help_name = crate::command_validation::make_help_command_name( name );
      self.dynamic_commands.remove( &help_name );
      self.routines.remove( &help_name );
    }

    Some( removed )
  }

  ///
  /// Retrieves the routine for a given command name.
  ///
  #[ must_use ]
  pub fn routine( &self, command_name : &str ) -> Option< &CommandRoutine >
  {
    self.routines.get( command_name ).map( | routine | &**routine )
  }

  ///
  /// Retrieves the async routine for a given command name (feature `async`).
  ///
  #[ cfg( feature = "async" ) ]
  #[ must_use ]
  pub fn async_routine( &self, command_name : &str ) -> Option< &super::traits::AsyncCommandRoutine >
  {
    self.async_routines.get( command_name ).map( | routine | &**routine )
  }

  ///
  /// The command registered under `name`, if its version satisfies `requirement` — the
  /// guard against version skew between a caller and the commands it calls.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ CommandDefinition, Kind };
  /// use unilang::registry::{ CommandRegistry, VersionRequirement };
  ///
  /// let mut registry = CommandRegistry::new();
  /// let deploy = CommandDefinition::former().name( ".deploy" ).description( "Deploys" ).output_schema( Kind::String ).end();
  /// registry.register( deploy.with_version( unilang::data::VersionType::new( "2.1.0" ).unwrap() ) ).unwrap();
  ///
  /// let v2 : VersionRequirement = "^2.0".parse().unwrap();
  /// let v1 : VersionRequirement = "^1.4".parse().unwrap();
  /// assert!( registry.command_matching( ".deploy", &v2 ).is_some() );
  /// assert!( registry.command_matching( ".deploy", &v1 ).is_none() );
  /// ```
  #[ must_use ]
  pub fn command_matching( &self, name : &str, requirement : &VersionRequirement ) -> Option< CommandDefinition >
  {
    self.command( name ).filter( | command | requirement.matches( command.version().as_str() ) )
  }

  ///
  /// Every command whose full name lies under `namespace` (`.video` holds `.video.play` and
  /// `.video.cut.fast`, not `.videos.list` or `.video` itself), with the help companions of
  /// those commands, sorted by name.
  ///
  #[ must_use ]
  pub fn commands_in( &self, namespace : &str ) -> Vec< CommandDefinition >
  {
    let prefix = format!( "{}.", namespace.trim_end_matches( '.' ) );
    // A help companion belongs where its command does: `.video.help` is `.video`'s, outside.
    let mut commands : Vec< ( &String, &CommandDefinition ) > = self.dynamic_commands.iter()
      .filter( | ( name, _ ) | name.strip_suffix( ".help" ).unwrap_or( name ).starts_with( &prefix ) )
      .collect();
    commands.sort_by( | left, right | left.0.cmp( right.0 ) );
    commands.into_iter().map( | ( _, command ) | command.clone() ).collect()
  }

  ///
  /// Removes every command under `namespace` (see `commands_in`) with its routine — what a
  /// plugin owning that namespace registered — and returns the removed definitions; a help
  /// companion removed along with its command isn't listed separately.
  ///
  pub fn unregister_namespace( &mut self, namespace : &str ) -> Vec< CommandDefinition >
  {
    let mut removed = Vec::new();
    for command in self.commands_in( namespace )
    {
      // A help companion may already have gone with its command.
      if let Some( definition ) = self.unregister( &command.full_name() )
      {
        removed.push( definition );
      }
    }
    removed
  }

  ///
  /// Returns a collection of all command definitions (both static and dynamic).
  ///
  /// This is provided for backward compatibility and introspection.
  /// Static commands are converted from the optimized static registry.
  ///
  #[ must_use ]
  pub fn commands( &self ) -> HashMap< String, CommandDefinition >
  {
    let mut all_commands = HashMap::new();

    // Add static commands (none available in CommandRegistry - use StaticCommandRegistry instead)
    // Static commands are only available in StaticCommandRegistry

    // Add dynamic commands (they can override static ones in this view)
    for ( name, cmd ) in self.dynamic_commands.iter()
    {
      all_commands.insert( name.clone(), cmd.clone() );
    }

    all_commands
  }

  ///
  /// Returns a builder for creating a `CommandRegistry` with a fluent API.
  ///
  #[ must_use ]
  pub fn builder() -> CommandRegistryBuilder
  {
    CommandRegistryBuilder::new()
  }

  ///
  /// Set the registry mode for optimized command lookup.
  ///
  /// This controls which command sources are checked during lookup:
  /// - StaticOnly: Only check compile-time optimized registry
  /// - DynamicOnly: Only check runtime-registered commands
  /// - Hybrid: Check both (static first, then dynamic)
  /// - Auto: Use adaptive strategies based on usage patterns
  ///
  /// # Arguments
  /// * `mode` - The registry mode to use
  ///
  /// # Examples
  /// ```rust
  /// use unilang::{CommandRegistry, RegistryMode};
  ///
  /// let mut registry = CommandRegistry::new();
  /// registry.set_mode(RegistryMode::StaticOnly);
  /// ```
  pub fn set_mode( &mut self, mode : RegistryMode )
  {
    self.dynamic_commands.set_mode( mode );
  }

  ///
  /// Get the current registry mode.
  ///
  #[ must_use ]
  pub fn registry_mode( &self ) -> RegistryMode
  {
    self.dynamic_commands.mode()
  }

  ///
  /// Get performance metrics for command lookups.
  ///
  /// Returns metrics including cache hit rates, lookup counts,
  /// and static vs dynamic usage patterns.
  ///
  #[ must_use ]
  pub fn performance_metrics( &self ) -> &PerformanceMetrics
  {
    self.dynamic_commands.metrics()
  }

  ///
  /// Clear the dynamic command cache.
  ///
  /// This forces all subsequent dynamic command lookups to go through
  /// the main IndexMap storage, useful for testing or memory management.
  ///
  pub fn clear_cache( &mut self )
  {
    self.dynamic_commands.clear_cache();
  }

  ///
  /// Returns the configured default command name, if any (FR-REG-10).
  ///
  /// The default command is the fallback an empty command path carrying at least one
  /// argument routes to (see `set_default_command`). Returns `None` when no default has
  /// been configured — the ordinary case, and the only case for a registry that never
  /// calls `set_default_command`.
  ///
  #[ must_use ]
  pub fn default_command( &self ) -> Option< &str >
  {
    self.default_command.as_deref()
  }

  ///
  /// Configures a fallback command for empty-path invocations that carry arguments (FR-REG-10).
  ///
  /// When set, an invocation whose command path is empty (no dot-prefixed token resolves
  /// into `command_path_slices`) but carries at least one named or positional argument
  /// routes to `name` instead of failing with an unknown-parameter error. An invocation
  /// that resolves any explicit command path is never affected. This is strictly opt-in:
  /// a registry that never calls this method sees no behavior change.
  ///
  /// `name` is validated with the same rules as command registration (`CommandName::new`),
  /// but existence is **not** checked here — `name` need not already be registered. An
  /// invocation that falls back to an unregistered default surfaces the ordinary
  /// `CommandNotFound` error at analysis time, not at configuration time.
  ///
  /// # Errors
  ///
  /// Returns `Error::MissingDotPrefix` or `Error::EmptyCommandName` if `name` fails
  /// `CommandName` validation.
  ///
  pub fn set_default_command( &mut self, name : &str ) -> Result< (), Error >
  {
    let validated = crate::data::CommandName::new( name )?;
    self.default_command = Some( validated.into_inner() );
    Ok(())
  }
}

impl Default for CommandRegistry
{
  fn default() -> Self
  {
    #[ allow( deprecated ) ]
    Self::new()
  }
}
