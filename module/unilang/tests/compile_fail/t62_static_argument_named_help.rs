// T62: `StaticArgumentDefinition::new` refuses the name `help` during constant evaluation.
// Every command already accepts help::1, so the name is reserved (FR-HELP-14).
use unilang::static_data::{ StaticArgumentDefinition, StaticKind };

const ARGUMENT : StaticArgumentDefinition =
  StaticArgumentDefinition::new( "help", StaticKind::Boolean, "Shadows the framework's help" );

fn main()
{
  let _ = ARGUMENT.name;
}
