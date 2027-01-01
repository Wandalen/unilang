//! Mode detection and prefix application — internal  helpers.

use super::*;

impl CliBuilder
{
  /// Detect optimal aggregation mode based on environment
  pub fn detect_optimal_mode( &self ) -> RegistryMode
  {
    let has_static = !self.static_modules.is_empty();
    let has_dynamic = !self.dynamic_modules.is_empty();
    let has_conditional = !self.conditional_modules.is_empty();

    // If any modules are present that require dynamic registration, use Hybrid or DynamicOnly
    if has_static || has_conditional
    {
      if has_dynamic
      {
        RegistryMode::Hybrid
      }
      else
      {
        // Static or conditional modules exist (both use dynamic registration), use Hybrid
        RegistryMode::Hybrid
      }
    }
    else if has_dynamic
    {
      RegistryMode::DynamicOnly
    }
    else
    {
      // No modules configured, default to StaticOnly
      RegistryMode::StaticOnly
    }
  }

  /// Check if a feature is enabled using real Cargo features
  pub( super ) fn is_feature_enabled( &self, feature: &str ) -> bool
  {
    match feature
    {
      "enabled" => cfg!( feature = "enabled" ),
      "simd" => cfg!( feature = "simd" ),
      "repl" => cfg!( feature = "repl" ),
      "enhanced_repl" => cfg!( feature = "enhanced_repl" ),
      "static_registry" => cfg!( feature = "static_registry" ),
      "static_commands" => cfg!( feature = "static_registry" ), // Legacy alias
      "multi_file" => cfg!( feature = "multi_file" ),
      "multi_yaml" => cfg!( feature = "multi_file" ), // Legacy alias
      // NOTE: Benchmark features removed - see unilang_benchmarks workspace crate
      "advanced_benchmarks" => false,
      "advanced_cli_tests" => cfg!( feature = "advanced_cli_tests" ),
      "wasm" => cfg!( feature = "wasm" ),
      "benchmarks" => false,
      "on_unknown_suggest" => cfg!( feature = "on_unknown_suggest" ),
      "full" => cfg!( feature = "full" ),
      // Legacy compatibility for existing tests
      "test_feature" => cfg!( feature = "advanced_cli_tests" ),
      "advanced" => cfg!( feature = "full" ),
      _ => false,
    }
  }

  /// Apply prefixes to a command
  pub( super ) fn apply_prefixes( &self, mut cmd: CommandDefinition, module_prefix: Option< &String > ) -> CommandDefinition
  {
    // Apply module prefix
    if let Some( prefix ) = module_prefix
    {
      let new_namespace = if cmd.namespace().is_empty()
      {
        format!( ".{}", prefix )
      }
      else
      {
        format!( ".{}{}", prefix, cmd.namespace() )
      };
      cmd = cmd.with_namespace( new_namespace.clone() );
    }

    // Apply global prefix
    if let Some( global_prefix ) = &self.config.global_prefix
    {
      let new_namespace = if cmd.namespace().is_empty()
      {
        format!( ".{}", global_prefix )
      }
      else
      {
        format!( ".{}{}", global_prefix, cmd.namespace() )
      };
      cmd = cmd.with_namespace( new_namespace.clone() );
    }

    cmd
  }

  /// Register static modules
  pub( super ) fn register_static_modules( &self, registry: &mut CommandRegistry ) -> Result< (), Error >
  {
    for module in &self.static_modules
    {
      if !module.enabled
      {
        continue;
      }

      for cmd in module.commands.clone()
      {
        let processed_cmd = self.apply_prefixes( cmd, module.prefix.as_ref() );
        registry.register( processed_cmd )?;
      }
    }
    Ok(())
  }

  // Fix(BUG-104): register_dynamic_modules re-registered temp_registry's
  // auto-generated `.help` entries a second time, colliding with the help
  // companion that registry.register() below already generates for the real
  // command.
  // Root cause: `temp_registry.build()` runs full auto-registration -- including
  // auto-help -- before this loop ever inspects it, so `temp_registry.commands()`
  // holds both the authored command and its already-generated `.help` companion.
  // Reprocessing both through apply_prefixes()+register() makes the `.help`
  // entry's own full_name() land on the exact same prefixed key that
  // register()'s internal auto-help step already produced for the real command.
  // Pitfall: this collision was silently masked before BUG-103's fix, because
  // the old construct_full_command_name heuristic produced two *different*
  // (both wrong) keys for the same logical help command, so they never
  // collided; correcting that heuristic made both computations agree and
  // surfaced this as a loud "already registered" error.
  /// The commands a dynamic module's YAML declares, as registration and conflict detection both
  /// read them.
  ///
  /// # Errors
  ///
  /// `Error::Registration` naming the module and its path when the file is missing or
  /// unreadable, or declares commands unilang refuses to load.
  //
  // Fix(BUG-127): A module that can't load is an error, not a module without commands.
  // Root cause: Each failure — missing file, unreadable file, a manifest the loader refused —
  // printed a warning and moved on, so `build()` returned Ok with the module's commands missing
  // and `detect_conflicts_report()` skipped the module without a word.
  // Pitfall: A library function returning `Result` mustn't decide for its caller that a failure
  // is ignorable; return the error, naming what failed, and let the caller choose.
  pub( super ) fn dynamic_module_commands( module : &DynamicModule ) -> Result< Vec< CommandDefinition >, Error >
  {
    let load_error = | problem : String | Error::Registration( format!( "module '{}': can't load {}: {problem}", module.name, module.yaml_path.display() ) );
    let yaml_content = std::fs::read_to_string( &module.yaml_path ).map_err( | error | load_error( error.to_string() ) )?;
    let temp_registry = CommandRegistry::builder()
      .load_from_yaml_str( &yaml_content )
      .map_err( | error | load_error( error.to_string() ) )?
      .build();

    // Skip entries that are themselves auto-generated `.help` companions:
    // registering the real command regenerates its `.help` companion
    // correctly-prefixed on its own (see Fix(BUG-104) above).
    Ok
    (
      temp_registry.commands().into_iter()
      .filter( | ( name, _ ) | !crate::command_validation::is_help_command( name ) )
      .map( | ( _, command ) | command )
      .collect()
    )
  }

  /// Register dynamic modules
  pub( super ) fn register_dynamic_modules( &self, registry: &mut CommandRegistry ) -> Result< (), Error >
  {
    for module in &self.dynamic_modules
    {
      if !module.enabled
      {
        continue;
      }

      // Register all commands from the YAML file with proper prefixes
      for cmd in Self::dynamic_module_commands( module )?
      {
        let processed_cmd = self.apply_prefixes( cmd, module.prefix.as_ref() );
        registry.register( processed_cmd )?;
      }
    }
    Ok(())
  }

  /// Register conditional modules
  pub( super ) fn register_conditional_modules( &self, registry: &mut CommandRegistry ) -> Result< (), Error >
  {
    for cond_module in &self.conditional_modules
    {
      if self.is_feature_enabled( &cond_module.feature )
      {
        for cmd in cond_module.module.commands.clone()
        {
          let mut processed_cmd = cmd;
          // Apply conditional module namespace
          let new_namespace = format!( ".{}", cond_module.name );
          processed_cmd = processed_cmd.with_namespace( new_namespace.clone() );

          // Apply global prefix if configured
          if let Some( global_prefix ) = &self.config.global_prefix
          {
            let new_namespace = format!( ".{}{}", global_prefix, processed_cmd.namespace() );
            processed_cmd = processed_cmd.with_namespace( new_namespace.clone() );
          }

          registry.register( processed_cmd )?;
        }
      }
    }
    Ok(())
  }

}
