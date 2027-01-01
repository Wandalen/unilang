use crate::data::{ CommandDefinition, ErrorData, ErrorCode, HELP_PARAMETER };
use crate::error::Error;
use crate::registry::CommandRegistry;
use crate::types::Value;
use unilang_parser::{ Argument, GenericInstruction };
use std::borrow::Cow;
use std::collections::HashMap;
use super::argument_binding::coerce_arg_value;

///
/// Represents a command that has been verified against the command registry.
///
/// This struct holds the command's definition and the arguments provided
/// by the user, ensuring that the command is valid and ready for execution.
#[ derive( Debug, Clone ) ]
pub struct VerifiedCommand
{
  /// The definition of the command.
  pub definition : crate::data::CommandDefinition,
  /// The arguments provided for the command, parsed and typed.
  pub arguments : HashMap< String, Value >,
}

impl VerifiedCommand
{
  /// Extracts a string argument by name, returning None if not found or wrong type.
  ///
  /// # Examples
  /// ```
  /// # use unilang::prelude::*;
  /// # use std::collections::HashMap;
  /// # let mut args = HashMap::new();
  /// # args.insert("name".to_string(), Value::String("Alice".to_string()));
  /// # let definition = CommandDefinition::former().name(".test").description("Test").output_schema(Kind::String).end();
  /// # let cmd = VerifiedCommand { definition, arguments: args };
  /// let name = cmd.get_string("name").unwrap_or("World");
  /// assert_eq!(name, "Alice");
  /// ```
  #[ must_use ]
  pub fn get_string( &self, name : &str ) -> Option< &str >
  {
    self.arguments.get( name ).and_then( | v |
      if let Value::String( s ) = v { Some( s.as_str() ) } else { None }
    )
  }

  /// Extracts a required string argument, returning an error if not found or wrong type.
  ///
  /// # Errors
  /// Returns `Error::Execution` if argument is missing or has wrong type.
  ///
  /// # Examples
  /// ```
  /// # use unilang::prelude::*;
  /// # use std::collections::HashMap;
  /// # let mut args = HashMap::new();
  /// # args.insert("name".to_string(), Value::String("Alice".to_string()));
  /// # let definition = CommandDefinition::former().name(".test").description("Test").output_schema(Kind::String).end();
  /// # let cmd = VerifiedCommand { definition, arguments: args };
  /// let name = cmd.require_string("name")?;
  /// assert_eq!(name, "Alice");
  /// # Ok::<(), unilang::Error>(())
  /// ```
  pub fn require_string( &self, name : &str ) -> Result< &str, Error >
  {
    self.get_string( name ).ok_or_else( ||
      Error::Execution( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "Argument Error: Expected string value for argument '{}'", name ),
      ))
    )
  }

  /// Extracts and trims an optional string argument.
  ///
  /// Returns `Some("")` for whitespace-only input; callers use `.filter( | s | !s.is_empty() )`
  /// if a non-empty value is required. No allocation — borrows from self.
  ///
  /// # Examples
  /// ```
  /// # use unilang::prelude::*;
  /// # use std::collections::HashMap;
  /// # let mut args = HashMap::new();
  /// # args.insert("name".to_string(), Value::String("  Alice  ".to_string()));
  /// # let definition = CommandDefinition::former().name(".test").description("Test").output_schema(Kind::String).end();
  /// # let cmd = VerifiedCommand { definition, arguments: args };
  /// let name = cmd.get_string_normalized("name");
  /// assert_eq!(name, Some("Alice"));
  /// # Ok::<(), unilang::Error>(())
  /// ```
  #[ must_use ]
  pub fn get_string_normalized< 'a >( &'a self, name : &str ) -> Option< &'a str >
  {
    self.get_string( name ).map( | s | s.trim() )
  }

  /// Extracts and trims a required string argument.
  ///
  /// Same trim semantics as `get_string_normalized()`. Returns `Ok("")` for whitespace-only
  /// input; `require` only checks presence, not non-emptiness.
  ///
  /// # Errors
  /// Returns `Error::Execution` if argument is missing or has wrong type.
  ///
  /// # Examples
  /// ```
  /// # use unilang::prelude::*;
  /// # use std::collections::HashMap;
  /// # let mut args = HashMap::new();
  /// # args.insert("name".to_string(), Value::String("  Alice  ".to_string()));
  /// # let definition = CommandDefinition::former().name(".test").description("Test").output_schema(Kind::String).end();
  /// # let cmd = VerifiedCommand { definition, arguments: args };
  /// let name = cmd.require_string_normalized("name")?;
  /// assert_eq!(name, "Alice");
  /// # Ok::<(), unilang::Error>(())
  /// ```
  pub fn require_string_normalized< 'a >( &'a self, name : &str ) -> Result< &'a str, Error >
  {
    self.require_string( name ).map( | s | s.trim() )
  }

  /// Extracts an integer argument by name, returning None if not found or wrong type.
  #[ must_use ]
  pub fn get_integer( &self, name : &str ) -> Option< i64 >
  {
    self.arguments.get( name ).and_then( | v |
      if let Value::Integer( i ) = v { Some( *i ) } else { None }
    )
  }

  /// Extracts a required integer argument, returning an error if not found or wrong type.
  ///
  /// # Errors
  /// Returns `Error::Execution` if argument is missing or has wrong type.
  pub fn require_integer( &self, name : &str ) -> Result< i64, Error >
  {
    self.get_integer( name ).ok_or_else( ||
      Error::Execution( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "Argument Error: Expected integer value for argument '{}'", name ),
      ))
    )
  }

  /// Extracts a float argument by name, returning None if not found or wrong type.
  #[ must_use ]
  pub fn get_float( &self, name : &str ) -> Option< f64 >
  {
    self.arguments.get( name ).and_then( | v |
      if let Value::Float( f ) = v { Some( *f ) } else { None }
    )
  }

  /// Extracts a required float argument, returning an error if not found or wrong type.
  ///
  /// # Errors
  /// Returns `Error::Execution` if argument is missing or has wrong type.
  pub fn require_float( &self, name : &str ) -> Result< f64, Error >
  {
    self.get_float( name ).ok_or_else( ||
      Error::Execution( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "Argument Error: Expected float value for argument '{}'", name ),
      ))
    )
  }

  /// Extracts a boolean argument by name, returning None if not found or wrong type.
  #[ must_use ]
  pub fn get_boolean( &self, name : &str ) -> Option< bool >
  {
    self.arguments.get( name ).and_then( | v |
      if let Value::Boolean( b ) = v { Some( *b ) } else { None }
    )
  }

  /// Extracts a required boolean argument, returning an error if not found or wrong type.
  ///
  /// # Errors
  /// Returns `Error::Execution` if argument is missing or has wrong type.
  pub fn require_boolean( &self, name : &str ) -> Result< bool, Error >
  {
    self.get_boolean( name ).ok_or_else( ||
      Error::Execution( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "Argument Error: Expected boolean value for argument '{}'", name ),
      ))
    )
  }

  /// Extracts a path argument by name, returning None if not found or wrong type.
  #[ must_use ]
  pub fn get_path( &self, name : &str ) -> Option< &std::path::Path >
  {
    self.arguments.get( name ).and_then( | v |
      match v
      {
        Value::Path( p ) | Value::File( p ) | Value::Directory( p ) => Some( p.as_path() ),
        _ => None,
      }
    )
  }

  /// Extracts a required path argument, returning an error if not found or wrong type.
  ///
  /// # Errors
  /// Returns `Error::Execution` if argument is missing or has wrong type.
  pub fn require_path( &self, name : &str ) -> Result< &std::path::Path, Error >
  {
    self.get_path( name ).ok_or_else( ||
      Error::Execution( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "Argument Error: Expected path value for argument '{}'", name ),
      ))
    )
  }

  /// Extracts a list argument by name, returning None if not found or wrong type.
  #[ must_use ]
  pub fn get_list( &self, name : &str ) -> Option< &Vec< Value > >
  {
    self.arguments.get( name ).and_then( | v |
      if let Value::List( l ) = v { Some( l ) } else { None }
    )
  }

  /// Extracts a required list argument, returning an error if not found or wrong type.
  ///
  /// # Errors
  /// Returns `Error::Execution` if argument is missing or has wrong type.
  pub fn require_list( &self, name : &str ) -> Result< &Vec< Value >, Error >
  {
    self.get_list( name ).ok_or_else( ||
      Error::Execution( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "Argument Error: Expected list value for argument '{}'", name ),
      ))
    )
  }

  /// Returns true if the argument exists (regardless of type).
  #[ must_use ]
  pub fn has_argument( &self, name : &str ) -> bool
  {
    self.arguments.contains_key( name )
  }

  /// Gets a raw Value reference for an argument, returning None if not found.
  #[ must_use ]
  pub fn get_value( &self, name : &str ) -> Option< &Value >
  {
    self.arguments.get( name )
  }
}

///
/// The semantic analyzer, responsible for validating the parsed program.
///
/// The analyzer checks the program against the command registry to ensure
/// that commands exist, arguments are correct, and types match.
#[ derive() ] // Removed Debug
#[ allow( missing_debug_implementations ) ]
pub struct SemanticAnalyzer< 'a >
{
  pub( in super ) instructions : & 'a [ GenericInstruction ],
  pub( in super ) registry : & 'a CommandRegistry,
  /// Resolves only commands exposed on this surface, when set.
  pub( in super ) surface : Option< & 'a str >,
}

impl< 'a > SemanticAnalyzer< 'a >
{
  ///
  /// Creates a new `SemanticAnalyzer`.
  ///
  #[ must_use ]
  pub fn new( instructions : & 'a [ GenericInstruction ], registry : & 'a CommandRegistry ) -> Self
  {
    Self { instructions, registry, surface : None }
  }

  ///
  /// Resolves only the commands exposed on `surface` (`CommandDefinition::is_exposed_on`):
  /// any other command is reported as not found and left out of help listings.
  ///
  #[ must_use ]
  pub fn with_surface( mut self, surface : & 'a str ) -> Self
  {
    self.surface = Some( surface );
    self
  }

  ///
  /// Analyzes the program and returns a list of verified commands or an error.
  ///
  /// This is the main entry point for semantic analysis, processing each
  /// statement in the program.
  ///
  /// # Errors
  ///
  /// Returns an error if any command is not found, if arguments are invalid,
  /// or if any other semantic rule is violated.
  pub fn analyze( &self ) -> Result< Vec< VerifiedCommand >, Error >
  {
    // Catch panics and convert them to user-friendly errors
    let result = std::panic::catch_unwind( core::panic::AssertUnwindSafe( || {
      self.analyze_internal()
    }));

    match result
    {
      Ok( analysis_result ) => analysis_result,
      Err( _panic_info ) => Err( Error::Execution( ErrorData::new(
        ErrorCode::InternalError,
        "Internal Error: An unexpected system error occurred during command analysis. This may indicate a bug in the framework.".to_string(),
      )))
    }
  }

  ///
  /// Internal analysis implementation that can panic.
  ///
  pub( in super ) fn analyze_internal( &self ) -> Result< Vec< VerifiedCommand >, Error >
  {
    let mut verified_commands : Vec< VerifiedCommand > = Vec::new();

    for instruction in self.instructions
    {
      // Fix(issue-003): Reject empty command path with attached named/positional arguments instead of silently falling back to the help listing
      // Root cause: analyze_internal returned the help listing unconditionally whenever command_path_slices was empty, without checking for attached arguments
      // Pitfall: Easy to reintroduce by "simplifying" this branch back to an unconditional help listing — the bare "." → help case looks like the whole story
      // Handle special case: single dot "." (no path, no arguments) should show help.
      // An empty path with attached named/positional arguments is NOT a help request —
      // it means the parser excluded a `name::value` token (or bare token) from the path
      // because it's actually an argument. If the registry has an opt-in `default_command`
      // configured (FR-REG-10), the argument routes to that command instead; otherwise it
      // is unconditionally unknown (no command was resolved to validate it against) and is
      // rejected per FR-ARG-8, not silently routed to the help listing.
      let default_slices_storage : Vec< String >;
      let effective_path_slices : &[ String ] = if instruction.command_path_slices.is_empty()
      {
        if instruction.named_arguments.is_empty() && instruction.positional_arguments.is_empty()
        {
          return self.generate_help_listing();
        }

        if let Some( default_name ) = self.registry.default_command()
        {
          default_slices_storage = default_name.trim_start_matches( '.' ).split( '.' ).map( std::string::String::from ).collect();
          &default_slices_storage
        }
        else
        {
          // No command to describe: a help request lists every command, and `help::0`
          // is dropped as it is everywhere else (FR-HELP-13).
          let asks_about_help = instruction.named_arguments.get( HELP_PARAMETER )
            .is_some_and( | values | values.iter().any( is_parameter_help_token ) );
          if asks_about_help || Self::help_requested( instruction )?
          {
            return self.generate_help_listing();
          }
          let remaining = Self::without_help_parameter( instruction );
          if remaining.named_arguments.is_empty() && remaining.positional_arguments.is_empty()
          {
            return self.generate_help_listing();
          }
          return Err( Error::Execution( Self::unknown_parameter_error_for_empty_path( &remaining ) ) );
        }
      }
      else
      {
        &instruction.command_path_slices
      };

      // Bare `?` or `??` mirrors bare `.`: global command listing. Only the exact,
      // argument-free form qualifies — with arguments it falls through to the
      // ordinary lookup (and fails as an unknown command) so arguments are never
      // silently discarded.
      if instruction.command_path_slices.len() == 1
        && matches!( instruction.command_path_slices[ 0 ].as_str(), "?" | "??" )
        && instruction.named_arguments.is_empty()
        && instruction.positional_arguments.is_empty()
      {
        return self.generate_help_listing();
      }

      let command_path_refs : Vec< &str > = effective_path_slices.iter().map( std::string::String::as_str ).collect();
      let command_name = crate::interner::intern_command_name( &command_path_refs );

      let command_def = self.resolve( command_name )?;

      // Help is answered before binding, so a broken or missing sibling argument never
      // masks it and routines never observe it: a named `param::??` first (that
      // parameter's page, `help::??` included), then a true `help` value or an unquoted
      // positional `?`/`??` (the command's page). Quoted `"?"`/`"??"` stay literal values
      // (FR-HELP-3, FR-HELP-5, FR-HELP-13).
      if let Some( param_name ) = Self::first_help_requested_parameter( instruction, &command_def )
      {
        let help_generator = crate::help::HelpGenerator::from_env( self.registry );
        let help_content = help_generator.parameter( command_name, param_name )
          .unwrap_or_else( || format!( "No help available for command '{command_name}'" ) );

        return Err( Error::Execution( ErrorData::new(
          ErrorCode::HelpRequested,
          help_content,
        )));
      }

      if Self::help_requested( instruction )?
      {
        // Generate help for this specific command (respects UNILANG_HELP_VERBOSITY env var)
        let help_generator = crate::help::HelpGenerator::from_env( self.registry );
        let help_content = help_generator.command( command_name )
          .unwrap_or_else( || format!( "No help available for command '{command_name}'" ) );

        return Err( Error::Execution( ErrorData::new(
          ErrorCode::HelpRequested,
          help_content,
        )));
      }

      let arguments = Self::bind_arguments( &Self::without_help_parameter( instruction ), &command_def )?;
      verified_commands.push( VerifiedCommand
      {
        definition : command_def,
        arguments,
      });
    }
    Ok( verified_commands )
  }

  ///
  /// The command registered as `command_name`, if it is exposed on the analyzer's surface —
  /// a hidden command is reported exactly like a missing one.
  ///
  pub( in super ) fn resolve( &self, command_name : &str ) -> Result< CommandDefinition, ErrorData >
  {
    self.registry.command( command_name )
      .filter( | definition | self.surface.map_or( true, | surface | definition.is_exposed_on( surface ) ) )
      .ok_or_else( || ErrorData::new(
        ErrorCode::CommandNotFound,
        format!( "Command Error: The command '{command_name}' was not found. Use '.' to see all available commands or check for typos." ),
      ))
  }

  ///
  /// Builds an `UnknownParameter` error for an instruction whose command path is empty
  /// but which carries at least one named or positional argument.
  ///
  /// No command was resolved in this case (the path is empty), so there is no
  /// `CommandDefinition` to validate against — the argument(s) are unconditionally
  /// unknown. This mirrors the error format used by `check_unknown_named_arguments()`
  /// in `validation.rs`, but is self-contained since it has no valid-parameter set to
  /// compare against.
  ///
  fn unknown_parameter_error_for_empty_path( instruction : &GenericInstruction ) -> ErrorData
  {
    let mut unknown_names : Vec< &str > = instruction.named_arguments.keys().map( std::string::String::as_str ).collect();

    let message = if unknown_names.is_empty()
    {
      // Only positional arguments are present; no command path means they cannot be bound.
      let values : Vec< &str > = instruction.positional_arguments.iter().map( | arg | arg.value.as_str() ).collect();
      format!(
        "Argument Error: Unknown parameter(s) provided without a command path: {}. Use '.' to see all available commands.",
        values.iter().map( | v | format!( "'{v}'" ) ).collect::< Vec< _ > >().join( ", " )
      )
    }
    else if unknown_names.len() == 1
    {
      format!(
        "Argument Error: Unknown parameter '{}'. No command was specified to validate it against. Use '.' to see all available commands.",
        unknown_names.remove( 0 )
      )
    }
    else
    {
      let params_list = unknown_names.iter().map( | p | format!( "'{p}'" ) ).collect::< Vec< _ > >().join( ", " );
      format!(
        "Argument Error: Unknown parameters: {params_list}. No command was specified to validate them against. Use '.' to see all available commands."
      )
    };

    ErrorData::new( ErrorCode::UnknownParameter, message )
  }

  ///
  /// Returns the target parameter name of the first named help request — any
  /// named argument carrying an unquoted `??` value.
  ///
  /// When several named arguments carry `??`, the winner is the first one in the
  /// command definition's argument order (matched by name or alias), keeping the
  /// result deterministic despite the named-argument map's arbitrary iteration
  /// order. The framework's `help` parameter comes after the command's own. A `??`
  /// on a name unknown to the definition is picked last (smallest lexicographically)
  /// and yields the parameter-not-found listing downstream.
  ///
  fn first_help_requested_parameter< 'i >
  (
    instruction : & 'i GenericInstruction,
    command_def : &crate::data::CommandDefinition,
  )
  ->
  Option< & 'i str >
  {
    let mut requested : Vec< & 'i str > = instruction.named_arguments.iter()
      .filter( |( _, args )| args.iter().any( is_parameter_help_token ) )
      .map( |( name, _ )| name.as_str() )
      .collect();

    if requested.is_empty()
    {
      return None;
    }

    for arg_def in command_def.arguments()
    {
      let matched = requested.iter()
        .find( | name | **name == arg_def.name || arg_def.aliases.iter().any( | alias | alias == *name ) );
      if let Some( found ) = matched
      {
        return Some( found );
      }
    }

    if let Some( help ) = requested.iter().find( | name | **name == HELP_PARAMETER )
    {
      return Some( help );
    }

    requested.sort_unstable();
    Some( requested[ 0 ] )
  }

  ///
  /// Whether the instruction asks for its command's page: a true `help` value, or an
  /// unquoted positional `?` or `??` (FR-HELP-5, FR-HELP-13).
  ///
  /// Every `help` value is coerced as a `Boolean` before any is acted on, so
  /// `help::1 help::maybe` is a coercion error rather than a page. `param::??`, the one
  /// request that outranks this, is answered before it's called.
  ///
  fn help_requested( instruction : &GenericInstruction ) -> Result< bool, Error >
  {
    let mut requested = instruction.positional_arguments.iter().any( is_help_token );
    for value in instruction.named_arguments.get( HELP_PARAMETER ).into_iter().flatten()
    {
      let coerced = coerce_arg_value( &value.value, crate::help::help_parameter_definition() )?;
      requested |= matches!( coerced, Value::Boolean( true ) );
    }
    Ok( requested )
  }

  ///
  /// The instruction without its `help` values, which belong to the framework and never
  /// reach argument binding or a routine (FR-HELP-13). Borrows when there are none.
  ///
  fn without_help_parameter( instruction : &GenericInstruction ) -> Cow< '_, GenericInstruction >
  {
    if instruction.named_arguments.contains_key( HELP_PARAMETER )
    {
      let mut stripped = instruction.clone();
      stripped.named_arguments.remove( HELP_PARAMETER );
      Cow::Owned( stripped )
    }
    else
    {
      Cow::Borrowed( instruction )
    }
  }

  ///
  /// Generates a help listing showing all available commands with descriptions.
  /// This is called when a user enters just "." as a command.
  ///
  pub( in super ) fn generate_help_listing( &self ) -> Result< Vec< VerifiedCommand >, Error >
  {
    // Use the new HelpGenerator for categorized, filtered output
    let mut help_gen = crate::help::HelpGenerator::new( self.registry );
    if let Some( surface ) = self.surface
    {
      help_gen = help_gen.with_surface( surface );
    }
    let help_content = help_gen.list_commands_filtered( None );

    // Return a special error that can be handled by the CLI to display help
    Err( Error::Execution( ErrorData::new(
      ErrorCode::HelpRequested,
      help_content,
    )))
  }
}

/// An unquoted `?` or `??` positional value: the command page (FR-HELP-5).
fn is_help_token( argument : &Argument ) -> bool
{
  !argument.was_quoted && matches!( argument.value.as_str(), "?" | "??" )
}

/// An unquoted `??` named value: that parameter's page (FR-HELP-3). A named `?` isn't
/// one; it's an ordinary value, and a failed coercion suggests `??` (FR-HELP-12).
fn is_parameter_help_token( argument : &Argument ) -> bool
{
  !argument.was_quoted && argument.value == "??"
}
