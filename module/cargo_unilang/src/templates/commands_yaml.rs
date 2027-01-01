//! commands.yaml template generator

/// Generate commands.yaml content for unilang project
pub fn commands_yaml_minimal() -> &'static str
{
r#"# The commands of this CLI. build.rs compiles them into a static registry (unilang_build),
# and src/main.rs gives each one its routine. `.help` is built in.

- name: ".greet"
  namespace: ""
  description: "Greet someone"
  output_schema:
    kind: String
  hint: "Says hello to a person"
  status: "stable"
  version: "1.0.0"
  idempotent: true
  arguments:
    - name: "name"
      kind: "String"
      description: "Name of the person to greet"
      hint: "Your name"
      attributes:
        optional: true
        default: "World"
      validation_rules: []
      aliases: [ "n" ]
      tags: []
"#
}

/// Generate commands.yaml content for full project
pub fn commands_yaml_full() -> &'static str
{
r#"# The commands of this CLI. build.rs compiles them into a static registry (unilang_build),
# and src/main.rs gives each one its routine. `.help` is built in.
#
# A validation rule is text: "minlength:1", "max:100", "pattern:^[a-z]+$". An Enum names its
# choices, and its default must be one of them.

- name: ".greet"
  namespace: ""
  description: "Greet someone with customization"
  output_schema:
    kind: String
  hint: "Says hello with options"
  status: "stable"
  version: "1.0.0"
  idempotent: true
  arguments:
    - name: "name"
      kind: "String"
      description: "Name of the person to greet"
      hint: "Your name"
      attributes:
        optional: false
      validation_rules:
        - "minlength:1"
      aliases: [ "n" ]
      tags: []

    - name: "style"
      kind: "Enum(formal,casual)"
      description: "Greeting style: formal or casual"
      hint: "How to greet"
      attributes:
        optional: true
        default: "casual"
      validation_rules: []
      aliases: [ "s" ]
      tags: []

- name: ".echo"
  namespace: ""
  description: "Echo a message"
  output_schema:
    kind: String
  hint: "Repeat what you say"
  status: "stable"
  version: "1.0.0"
  idempotent: true
  arguments:
    - name: "message"
      kind: "String"
      description: "Message to echo"
      hint: "Your message"
      attributes:
        optional: false
      validation_rules: []
      aliases: [ "m" ]
      tags: []
"#
}

