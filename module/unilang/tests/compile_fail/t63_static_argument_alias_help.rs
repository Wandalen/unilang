// T63: `StaticArgumentDefinition::with_aliases` refuses the alias `help` during constant
// evaluation. An alias shadows help::1 as surely as a name does (FR-HELP-14).
use unilang::static_data::{ StaticArgumentDefinition, StaticKind };

const ARGUMENT : StaticArgumentDefinition = StaticArgumentDefinition::new( "topic", StaticKind::String, "Topic to describe" )
  .with_aliases( &[ "t", "help" ] );

fn main()
{
  let _ = ARGUMENT.name;
}
