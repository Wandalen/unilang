// T60: Type-state builder enforces .output_schema() at compile time.
// Building a CommandDefinition with a name and description but no output schema
// must not compile, because end() requires the schema typestate to be Set.
fn main()
{
  let _ = unilang::data::CommandDefinition::former()
  .name( ".test" )
  .description( String::from( "test description" ) )
  .end();
}
