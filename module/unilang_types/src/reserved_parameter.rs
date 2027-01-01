//! The parameter name every command shares (invariant 009).
//!
//! Every command accepts `help` without declaring it: `help::1` shows the command's help
//! page instead of running it. So no command may declare an argument, or an alias, by that
//! name (FR-HELP-14). `unilang_build`, registration, and `StaticArgumentDefinition`'s
//! constructors all use this file, so they reserve the same name.

/// The parameter every command accepts without declaring it: `help::1` shows the command's
/// help page instead of running it, and `?` is shorthand for it (FR-HELP-13).
pub const HELP_PARAMETER : &str = "help";

/// Whether no argument or alias may be named `name`, because the framework supplies a
/// parameter by that name to every command.
///
/// A `const fn`, so `StaticArgumentDefinition`'s constructors can check during constant
/// evaluation. Only the exact name is reserved: `helper` is an ordinary name.
///
/// # Examples
///
/// ```rust
/// use unilang_types::is_reserved_parameter;
///
/// assert!( is_reserved_parameter( "help" ) );
/// assert!( !is_reserved_parameter( "helper" ) );
/// ```
#[ must_use ]
pub const fn is_reserved_parameter( name : &str ) -> bool
{
  let name = name.as_bytes();
  let reserved = HELP_PARAMETER.as_bytes();
  if name.len() != reserved.len()
  {
    return false;
  }
  let mut index = 0;
  while index < name.len()
  {
    if name[ index ] != reserved[ index ]
    {
      return false;
    }
    index += 1;
  }
  true
}

/// Why an argument named `argument` with these `aliases` can't be declared, or `None` when
/// neither its name nor any alias is reserved.
///
/// The text continues "Command '<full name>' ", which each caller supplies, so registration
/// and the build report the problem in the same words.
///
/// # Examples
///
/// ```rust
/// use unilang_types::reserved_parameter_problem;
///
/// assert!( reserved_parameter_problem( "helper", [ "h" ] ).is_none() );
/// let problem = reserved_parameter_problem( "query", [ "help" ] ).unwrap();
/// assert!( problem.starts_with( "declares argument 'query' with the alias 'help'" ) );
/// ```
#[ must_use ]
pub fn reserved_parameter_problem< 'a >( argument : &str, aliases : impl IntoIterator< Item = &'a str > ) -> Option< String >
{
  let declared = if is_reserved_parameter( argument )
  {
    format!( "declares an argument named '{argument}'" )
  }
  else
  {
    let alias = aliases.into_iter().find( | alias | is_reserved_parameter( alias ) )?;
    format!( "declares argument '{argument}' with the alias '{alias}'" )
  };
  Some( format!(
    "{declared}, but '{HELP_PARAMETER}' is reserved: every command already accepts \
    {HELP_PARAMETER}::1, which shows its help page instead of running it. Rename the argument."
  ))
}
