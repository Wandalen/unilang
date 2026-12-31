//! Tests for the command loader module.
//!
//! This module contains tests for loading command definitions from external
//! files (YAML/JSON) and resolving routine links.
use unilang::
{
  data::{Kind, ValidationRule},
  registry::CommandRegistry,
};
// use unilang_parser::SourceLocation; // Temporarily commented out

// Test Matrix for Command Loader
// This matrix covers successful loading of command definitions from valid YAML/JSON strings,
// error handling for invalid YAML/JSON, and basic testing of `routine_link` resolution.

// T1.1: Load a simple command from YAML
// T1.1: Load a simple command from YAML
// T1.2: Load a command with all scalar argument types from YAML
// T1.3: Load a command with collection argument types (List, Map) from YAML
// T1.4: Load a command with complex argument types (JsonString, Object) from YAML
// T1.5: Load a command with `multiple` and `validation_rules` attributes from YAML
// T1.6: Load multiple commands from YAML
// T1.7: Load a command with `routine_link` from YAML (placeholder routine)

// T2.1: Load a simple command from JSON
// T2.2: Load a command with all scalar argument types from JSON
// T2.3: Load a command with collection argument types (List, Map) from JSON
// T2.4: Load a command with complex argument types (JsonString, Object) from JSON
// T2.5: Load a command with `multiple` and `validation_rules` attributes from JSON
// T2.6: Load multiple commands from JSON
// T2.7: Load a command with `routine_link` from JSON (placeholder routine)

// T3.1: Error handling for invalid YAML (syntax error)
// T3.2: Error handling for invalid JSON (syntax error)
// T3.3: Error handling for invalid Kind in YAML
// T3.4: Error handling for invalid Kind in JSON
// T3.5: Error handling for invalid List format in YAML
// T3.6: Error handling for invalid Map format in YAML
// T3.7: Error handling for invalid Enum format in YAML

/// FT-8: Declarative YAML loading produces valid CommandDefinition.
// test_kind: ft_spec(FT-8)  [feature/01_command_registry]
#[ test ]
fn test_load_from_yaml_str_simple_command()
{
  // Test Matrix Row: T1.1
  let yaml_str = r#"
  - name: .hello
    description: Says hello
    output_schema:
      kind: String
    arguments: []
    routine_link: dummy_hello_routine
    namespace: .system
    hint: Says hello
    status: stable
    version: 1.0.0
    tags: [ "greeting" ]
    aliases: [ "hi" ]
    permissions: [ "public" ]
    idempotent: true
    deprecation_message: ""
    examples: []
    http_method_hint: ""
    auto_help_enabled: false
  "#;

  let registry = CommandRegistry::builder().load_from_yaml_str( yaml_str ).unwrap().build();

  assert!( registry.commands().contains_key( ".system.hello" ) );
  let command = registry.command(".system.hello").unwrap();
  assert_eq!( command.name().as_str(), ".hello" );
  assert_eq!( command.description(), "Says hello" );
  assert!( command.arguments().is_empty() );
  assert_eq!( command.routine_link(), Some( &"dummy_hello_routine".to_string() ) );
  assert_eq!( command.namespace(), ".system".to_string() );
  assert_eq!( command.hint(), "Says hello" );
  assert!(matches!( command.status(), unilang::data::CommandStatus::Active ));
  assert_eq!( command.version().as_str(), "1.0.0" );
  assert_eq!( command.tags(), &vec![ "greeting".to_string() ] );
  assert_eq!( command.aliases(), &vec![ "hi".to_string() ] );
  assert_eq!( command.permissions(), &vec![ "public".to_string() ] );
  assert!( command.idempotent() );
  assert!( registry.routine( ".system.hello" ).is_some() );
}

#[ test ]
#[allow(clippy::too_many_lines)]
fn test_load_from_yaml_str_all_scalar_types()
{
  // Test Matrix Row: T1.2
  let yaml_str = r#"
  - name: .scalar_command
    description: Command with scalar arguments
    output_schema:
      kind: String
    arguments:
      - name: arg_string
        description: A string argument
        kind: String
        attributes:
          optional: false
          multiple: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: String hint
        aliases: []
        tags: []
      - name: arg_integer
        description: An integer argument
        kind: Integer
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: Integer hint
        aliases: []
        tags: []
      - name: arg_float
        description: A float argument
        kind: Float
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: Float hint
        aliases: []
        tags: []
      - name: arg_boolean
        description: A boolean argument
        kind: Boolean
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: Boolean hint
        aliases: []
        tags: []
      - name: arg_path
        description: A path argument
        kind: Path
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: Path hint
        aliases: []
        tags: []
      - name: arg_file
        description: A file argument
        kind: File
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: File hint
        aliases: []
        tags: []
      - name: arg_directory
        description: A directory argument
        kind: Directory
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: Directory hint
        aliases: []
        tags: []
      - name: arg_enum
        description: An enum argument
        kind: Enum(one,two,three)
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: Enum hint
        aliases: []
        tags: []
      - name: arg_url
        description: A URL argument
        kind: Url
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: Url hint
        aliases: []
        tags: []
      - name: arg_datetime
        description: A DateTime argument
        kind: DateTime
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: DateTime hint
        aliases: []
        tags: []
      - name: arg_pattern
        description: A Pattern argument
        kind: Pattern
        attributes:
          optional: false
          multiple: false
          is_default_arg: false
          interactive: false
          sensitive: false
        validation_rules: []
        hint: Pattern hint
        aliases: []
        tags: []
    namespace: .test
    hint: Scalar command hint
    status: experimental
    version: 0.1.0
    tags: [ "test", "scalar" ]
    aliases: [ "s_cmd" ]
    permissions: [ "dev" ]
    idempotent: false
    deprecation_message: ""
    examples: []
    http_method_hint: ""
    auto_help_enabled: false
  "#;

  let registry = CommandRegistry::builder().load_from_yaml_str( yaml_str ).unwrap().build();

  assert!( registry.commands().contains_key( ".test.scalar_command" ) );
  let command = registry.command(".test.scalar_command").unwrap();
  assert_eq!( command.arguments().len(), 11 );
  assert_eq!( command.arguments()[ 0 ].kind, Kind::String );
  assert_eq!( command.arguments()[ 1 ].kind, Kind::Integer );
  assert_eq!( command.arguments()[ 2 ].kind, Kind::Float );
  assert_eq!( command.arguments()[ 3 ].kind, Kind::Boolean );
  assert_eq!( command.arguments()[ 4 ].kind, Kind::Path );
  assert_eq!( command.arguments()[ 5 ].kind, Kind::File );
  assert_eq!( command.arguments()[ 6 ].kind, Kind::Directory );
  assert_eq!(
  command.arguments()[ 7 ].kind,
  Kind::Enum( vec![ "one".to_string(), "two".to_string(), "three".to_string() ])
  );
  assert_eq!( command.arguments()[ 8 ].kind, Kind::Url );
  assert_eq!( command.arguments()[ 9 ].kind, Kind::DateTime );
  assert_eq!( command.arguments()[ 10 ].kind, Kind::Pattern );

  assert_eq!( command.namespace(), ".test".to_string() );
  assert_eq!( command.hint(), "Scalar command hint" );
  assert!(matches!( command.status(), unilang::data::CommandStatus::Experimental ));
  assert_eq!( command.version().as_str(), "0.1.0" );
  assert_eq!( command.tags(), &vec![ "test".to_string(), "scalar".to_string() ] );
  assert_eq!( command.aliases(), &vec![ "s_cmd".to_string() ] );
  assert_eq!( command.permissions(), &vec![ "dev".to_string() ] );
  assert!( !command.idempotent() );

  assert_eq!( command.arguments()[ 0 ].hint, "String hint" );
  // is_default_arg field no longer exists
  assert_eq!( command.arguments()[ 0 ].attributes.default, None );
  assert_eq!( command.arguments()[ 0 ].aliases, Vec::< String >::new() );
  assert_eq!( command.arguments()[ 0 ].tags, Vec::< String >::new() );
  assert!( !command.arguments()[ 0 ].attributes.interactive );
  assert!( !command.arguments()[ 0 ].attributes.sensitive );
}

#[ test ]
fn test_load_from_yaml_str_collection_types()
{
  // Test Matrix Row: T1.3
  let yaml_str = r#"
  - name: .collection_command
    description: Command with collection arguments
    output_schema:
      kind: String
    arguments:
    - name: arg_list_string
      description: A list of strings
      kind: List(String)
      attributes:
        optional: false
        multiple: false
        is_default_arg: false
        interactive: false
        sensitive: false
      validation_rules: []
      hint: List string hint
      aliases: []
      tags: []
    - name: arg_list_integer_custom_delimiter
      description: A list of integers with custom delimiter
      kind: List(Integer,;)
      attributes:
        optional: false
        multiple: false
        is_default_arg: false
        interactive: false
        sensitive: false
      validation_rules: []
      hint: List integer hint
      aliases: []
      tags: []
    - name: arg_map_string_integer
      description: A map of string to integer
      kind: Map(String,Integer)
      attributes:
        optional: false
        multiple: false
        is_default_arg: false
        interactive: false
        sensitive: false
      validation_rules: []
      hint: Map string integer hint
      aliases: []
      tags: []
    - name: arg_map_string_string_custom_delimiters
      description: A map of string to string with custom delimiters
      kind: Map(String,String,;,=)
      attributes:
        optional: false
        multiple: false
        is_default_arg: false
        interactive: false
        sensitive: false
      validation_rules: []
      hint: Map string string hint
      aliases: []
      tags: []
    namespace: .test
    hint: Collection command hint
    status: stable
    version: 1.0.0
    tags: [ "test", "collection" ]
    aliases: [ "c_cmd" ]
    permissions: [ "public" ]
    idempotent: true
    deprecation_message: ""
    examples: []
    http_method_hint: ""
    auto_help_enabled: false
  "#;

  let registry = CommandRegistry::builder().load_from_yaml_str( yaml_str ).unwrap().build();

  assert!( registry.commands().contains_key( ".test.collection_command" ) );
  let command = registry.command(".test.collection_command").unwrap();
  assert_eq!( command.arguments().len(), 4 );
  assert_eq!( command.arguments()[ 0 ].kind, Kind::List( Box::new( Kind::String ), None ) );
  assert_eq!( command.arguments()[ 1 ].kind, Kind::List( Box::new( Kind::Integer ), Some( ';' ) ) );
  assert_eq!(
  command.arguments()[ 2 ].kind,
  Kind::Map( Box::new( Kind::String ), Box::new( Kind::Integer ), None, None )
  );
  assert_eq!(
  command.arguments()[ 3 ].kind,
  Kind::Map( Box::new( Kind::String ), Box::new( Kind::String ), Some( ';' ), Some( '=' ) )
  );

  assert_eq!( command.namespace(), ".test".to_string() );
  assert_eq!( command.hint(), "Collection command hint" );
  assert!(matches!( command.status(), unilang::data::CommandStatus::Active ));
  assert_eq!( command.version().as_str(), "1.0.0" );
  assert_eq!( command.tags(), &vec![ "test".to_string(), "collection".to_string() ] );
  assert_eq!( command.aliases(), &vec![ "c_cmd".to_string() ] );
  assert_eq!( command.permissions(), &vec![ "public".to_string() ] );
  assert!( command.idempotent() );

  assert_eq!( command.arguments()[ 0 ].hint, "List string hint" );
  // is_default_arg field no longer exists
  assert_eq!( command.arguments()[ 0 ].attributes.default, None );
  assert_eq!( command.arguments()[ 0 ].aliases, Vec::< String >::new() );
  assert_eq!( command.arguments()[ 0 ].tags, Vec::< String >::new() );
  assert!( !command.arguments()[ 0 ].attributes.interactive );
  assert!( !command.arguments()[ 0 ].attributes.sensitive );
}

#[ test ]
#[allow(clippy::too_many_lines)]
fn test_load_from_yaml_str_complex_types_and_attributes()
{
  // Test Matrix Row: T1.4, T1.5
  let yaml_str = r#"
  - name: .complex_command
    description: Command with complex types and attributes
    output_schema:
      kind: String
    arguments:
    - name: arg_json_string
      description: A JSON string argument
      kind: JsonString
      attributes:
        optional: false
        multiple: false
        is_default_arg: false
        interactive: false
        sensitive: false
      validation_rules: []
      hint: Json string hint
      aliases: []
      tags: []
    - name: arg_object
      description: An object argument
      kind: Object
      attributes:
        optional: false
        multiple: false
        is_default_arg: false
        interactive: false
        sensitive: false
      validation_rules: []
      hint: Object hint
      aliases: []
      tags: []
    - name: arg_multiple
      description: A multiple string argument
      kind: List(String)
      attributes:
        optional: false
        multiple: true
        is_default_arg: false
        interactive: false
        sensitive: false
      validation_rules: []
      hint: Multiple string hint
      aliases: []
      tags: []
    - name: arg_validated
      description: A validated integer argument
      kind: Integer
      attributes:
        optional: false
        multiple: false
        is_default_arg: false
        interactive: false
        sensitive: false
      validation_rules: ["min:10", "max:100"]
      hint: Validated integer hint
      aliases: []
      tags: []
    - name: arg_default
      description: An argument with a default value
      kind: String
      attributes:
        optional: true
        multiple: false
        interactive: false
        sensitive: false
        default: "default_string"
      validation_rules: []
      hint: Default value hint
      aliases: []
      tags: []
    namespace: .test
    hint: Complex command hint
    status: stable
    version: 1.0.0
    tags: [ "test", "complex" ]
    aliases: [ "comp_cmd" ]
    permissions: [ "public" ]
    idempotent: false
    deprecation_message: ""
    examples: []
    http_method_hint: ""
    auto_help_enabled: false
  "#;

  let registry = CommandRegistry::builder().load_from_yaml_str( yaml_str ).unwrap().build();

  assert!( registry.commands().contains_key( ".test.complex_command" ) );
  let command = registry.command(".test.complex_command").unwrap();
  assert_eq!( command.arguments().len(), 5 );
  assert_eq!( command.arguments()[ 0 ].kind, Kind::JsonString );
  assert_eq!( command.arguments()[ 1 ].kind, Kind::Object );
  assert!( command.arguments()[ 2 ].attributes.multiple );
  assert_eq!(
  command.arguments()[ 3 ].validation_rules,
  vec![ ValidationRule::Min(10.0), ValidationRule::Max(100.0) ]
  );
  // is_default_arg field no longer exists
  assert_eq!( command.arguments()[ 4 ].attributes.default, Some( "default_string".to_string() ) );

  assert_eq!( command.namespace(), ".test".to_string() );
  assert_eq!( command.hint(), "Complex command hint" );
  assert!(matches!( command.status(), unilang::data::CommandStatus::Active ));
  assert_eq!( command.version().as_str(), "1.0.0" );
  assert_eq!( command.tags(), &vec![ "test".to_string(), "complex".to_string() ] );
  assert_eq!( command.aliases(), &vec![ "comp_cmd".to_string() ] );
  assert_eq!( command.permissions(), &vec![ "public".to_string() ] );
  assert!( !command.idempotent() );

  assert_eq!( command.arguments()[ 0 ].hint, "Json string hint" );
  // is_default_arg field no longer exists
  assert_eq!( command.arguments()[ 0 ].attributes.default, None );
  assert_eq!( command.arguments()[ 0 ].aliases, Vec::< String >::new() );
  assert_eq!( command.arguments()[ 0 ].tags, Vec::< String >::new() );
  assert!( !command.arguments()[ 0 ].attributes.interactive );
  assert!( !command.arguments()[ 0 ].attributes.sensitive );
}

#[ test ]
fn test_load_from_yaml_str_multiple_commands()
{
  // Test Matrix Row: T1.6
  let yaml_str = r#"
  - name: .command1
    description: First command
    output_schema:
      kind: String
    arguments: []
    namespace: .group1
    hint: Command 1 hint
    status: stable
    version: 1.0.0
    tags: []
    aliases: []
    permissions: []
    idempotent: false
    deprecation_message: ""
    examples: []
    http_method_hint: ""
    auto_help_enabled: false
  - name: .command2
    description: Second command
    output_schema:
      kind: String
    arguments: []
    namespace: .group1
    hint: Command 2 hint
    status: stable
    version: 1.0.0
    tags: []
    aliases: []
    permissions: []
    idempotent: false
    deprecation_message: ""
    examples: []
    http_method_hint: ""
    auto_help_enabled: false
  "#;

  let registry = CommandRegistry::builder().load_from_yaml_str( yaml_str ).unwrap().build();

  assert!( registry.commands().contains_key( ".group1.command1" ) );
  assert!( registry.commands().contains_key( ".group1.command2" ) );
  assert_eq!(
  registry.command(".group1.command1").unwrap().namespace,
  ".group1".to_string()
  );
  assert_eq!(
  registry.command(".group1.command2").unwrap().namespace,
  ".group1".to_string()
  );
}

/// FT-15: YAML Format 1 and Format 2 produce identical resulting command name.
///
/// Format 1 (`name: ".session.list"`, `namespace: ""`) and Format 2 (`name: "list"`,
/// `namespace: ".session"`) both describe the same logical command. When loaded via
/// `CommandRegistry::load_from_yaml_str` into separate registries, both must expose the
/// command under the identical full name `.session.list`, with equivalent definitions
/// aside from the source YAML representation.
// test_kind: ft_spec(FT-15)  [feature/01_command_registry]
#[ test ]
fn test_ft15_yaml_format1_and_format2_produce_identical_command_name()
{
  let yaml_format1 = r#"
  - name: .session.list
    description: List active sessions
    output_schema:
      kind: String
    arguments: []
    namespace: ""
    hint: List sessions
    status: stable
    version: 1.0.0
    tags: []
    aliases: []
    permissions: []
    idempotent: true
    deprecation_message: ""
    examples: []
    http_method_hint: ""
    auto_help_enabled: false
  "#;

  let yaml_format2 = r#"
  - name: list
    description: List active sessions
    output_schema:
      kind: String
    arguments: []
    namespace: .session
    hint: List sessions
    status: stable
    version: 1.0.0
    tags: []
    aliases: []
    permissions: []
    idempotent: true
    deprecation_message: ""
    examples: []
    http_method_hint: ""
    auto_help_enabled: false
  "#;

  let registry1 = CommandRegistry::builder().load_from_yaml_str( yaml_format1 ).unwrap().build();
  let registry2 = CommandRegistry::builder().load_from_yaml_str( yaml_format2 ).unwrap().build();

  assert!(
    registry1.commands().contains_key( ".session.list" ),
    "Format 1 registry should expose the command under '.session.list'"
  );
  assert!(
    registry2.commands().contains_key( ".session.list" ),
    "Format 2 registry should expose the command under '.session.list'"
  );

  let command1 = registry1.command( ".session.list" ).unwrap();
  let command2 = registry2.command( ".session.list" ).unwrap();

  // Note: the raw `namespace()` field is intentionally NOT compared here -- it is
  // part of "the source YAML representation" the spec text explicitly sets aside
  // (Format 1 supplies explicit namespace: "", Format 2 supplies namespace: .session;
  // preserving that distinction verbatim is BUG-103's fix, not a regression).
  assert_eq!( command1.full_name(), command2.full_name() );
  assert_eq!( command1.description(), command2.description() );
  assert_eq!( command1.hint(), command2.hint() );
  assert_eq!( command1.version().as_str(), command2.version().as_str() );
  assert_eq!( command1.idempotent(), command2.idempotent() );
}

