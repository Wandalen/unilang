use super::dynamic::CommandRegistry;
use super::static_reg::StaticCommandRegistry;

/// Conversion from `StaticCommandRegistry` to `CommandRegistry`, the one
/// `Pipeline::from_static()` performs.
///
/// Every command is registered again under `CommandRegistry`'s rules, with its routine when it
/// has one, so a command those rules refuse fails the conversion, named, instead of going
/// missing from the pipeline. One kind is left out: a help command the new registry already
/// has — the global `.help`, or the `.x.help` companion it generated for `.x` — when no routine
/// is bound to it, since the registry's own takes its place. A help command with a routine is
/// registered like any other, so it fails the conversion rather than lose the routine.
///
/// # Design Rationale
///
/// Pipeline requires `CommandRegistry` but static definitions produce
/// `StaticCommandRegistry`. This bridge converts one into the other.
///
/// # Errors
///
/// `Error::Registration` naming the first command, in name order, that
/// `CommandRegistry::register()` or `register_with_routine()` refuses, followed by their error.
///
/// # Examples
///
/// ```text
/// use unilang::registry::{StaticCommandRegistry, CommandRegistry};
/// use unilang::pipeline::Pipeline;
///
/// // Create static registry from compile-time commands
/// let static_registry = StaticCommandRegistry::from_commands(&STATIC_COMMANDS);
///
/// // Convert to CommandRegistry for Pipeline
/// let command_registry = CommandRegistry::try_from(static_registry)?;
/// let pipeline = Pipeline::new(command_registry);
/// ```
//
// Fix(BUG-136): The conversion is fallible and returns the error of the first command it can't register.
// Root cause: As a `From` impl it couldn't return the errors its per-command registrations produced, so it logged each one and dropped the command and its routine, and `Pipeline::from_static` served a registry without them.
// Pitfall: An infallible conversion wrapping fallible steps can only swallow their errors; make it `TryFrom` so the caller sees them.
impl TryFrom< StaticCommandRegistry > for CommandRegistry
{
  type Error = crate::error::Error;

  fn try_from( static_reg : StaticCommandRegistry ) -> Result< Self, Self::Error >
  {
    let mut registry = CommandRegistry::new();

    // Collect commands first (into_routines consumes static_reg), in name order so the
    // command an error names doesn't depend on hash order
    let mut all_cmds : Vec< _ > = static_reg.commands().into_iter().collect();
    all_cmds.sort_by( | ( left, _ ), ( right, _ ) | left.cmp( right ) );
    let mut routines = static_reg.into_routines();

    for ( name, cmd ) in all_cmds
    {
      let routine = routines.remove( &name );
      // The registry's own help commands take the place of declared ones without a routine:
      // the global `.help` it starts with, and the companion it generated for the command
      // before this one (`.x` sorts before `.x.help`)
      if routine.is_none() && crate::command_validation::is_help_command( &name ) && registry.command( &name ).is_some()
      {
        continue;
      }
      let registered = match routine
      {
        Some( routine ) => registry.register_with_routine( &cmd, routine ),
        None => registry.register( cmd ),
      };
      registered.map_err( | error | crate::error::Error::Registration( format!( "static command '{name}': {error}" ) ) )?;
    }

    Ok( registry )
  }
}
