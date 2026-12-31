// T40: Type-state builder enforces .name() at compile time.
// Building a CommandDefinition with .description() and .output_schema() but no
// .name() must not compile, because end() requires Name=Set.
fn main()
{
  let _ = unilang::data::CommandDefinition::former()
  .description( String::from( "test description" ) )
  .output_schema( unilang::data::Kind::String )
  .end();
}
