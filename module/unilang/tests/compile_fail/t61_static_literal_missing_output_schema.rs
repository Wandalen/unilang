// T61: StaticCommandDefinition's output_schema is a required field.
// A struct literal that sets every other field but leaves it out must not compile.
fn main()
{
  let _ = unilang::static_data::StaticCommandDefinition
  {
    name : ".test",
    namespace : "",
    description : "test description",
    hint : "",
    arguments : &[],
    routine_link : None,
    status : "stable",
    version : "1.0.0",
    tags : &[],
    aliases : &[],
    permissions : &[],
    idempotent : true,
    deprecation_message : "",
    http_method_hint : "",
    examples : &[],
    auto_help_enabled : true,
    category : "",
    short_desc : "",
    hidden_from_list : false,
    priority : 0,
    group : "",
    show_version_in_help : true,
    error_schema : &[],
    effect : None,
    surfaces : &[],
    annotations : &[],
  };
}
