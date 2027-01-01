# unilang_schema

JSON Schema (draft 2020-12) for [unilang](https://crates.io/crates/unilang) commands — the inputs, outputs and errors that MCP tools and OpenAPI operations describe — written from a `CommandDefinition` and read back without loss.

## Why a separate crate

A command's contract is what a caller outside the process sees. MCP servers, HTTP gateways and code generators all need it as JSON Schema; the framework itself doesn't. Keeping the projection here leaves `unilang` free of it while every adapter shares one mapping.

## Components

| Function | Gives |
|----------|-------|
| `kind_schema` / `kind_from_schema` | One `Kind` as a schema, and back |
| `input_schema` / `input_from_schema` | A command's arguments as the schema of a JSON call's arguments object |
| `output_schema` / `output_from_schema` | A command's `OutputSchema` |
| `error_schema` / `error_from_schema` | A command's declared errors, as the `{ code, message, details }` envelope |
| `strip_extensions` | A schema without its `x-unilang-*` keywords, for consumers that read standard JSON Schema only |
| `CommandContract` | One command's name, version, semantics and the three schemas, as a serde descriptor for JSON or YAML |

Standard keywords describe each value for any JSON Schema consumer; `x-unilang-*` keywords carry what JSON Schema has no word for — a kind's exact text, aliases, tags, the declaration order of arguments — so each reader returns exactly what its writer was given.

## Example

```rust
use unilang::data::{ ArgumentDefinition, CommandDefinition, Effect, Kind, ValidationRule };
use unilang_schema::CommandContract;

let definition = CommandDefinition::former()
  .name( ".resize" )
  .description( "Resizes an image" )
  .arguments( vec![ ArgumentDefinition::former()
    .name( "width" )
    .kind( Kind::Integer )
    .validation_rules( vec![ ValidationRule::Min( 1.0 ) ] )
    .end() ] )
  .output_schema( Kind::String )
  .effect( Effect::Mutating )
  .end();

let contract = CommandContract::of( &definition );
assert_eq!( contract.input[ "properties" ][ "width" ][ "minimum" ], 1 );
assert_eq!( contract.input[ "required" ], serde_json::json!( [ "width" ] ) );

// Lossless: the schemas give back what they were made from.
let arguments = contract.arguments().unwrap();
assert_eq!( arguments[ 0 ].validation_rules, vec![ ValidationRule::Min( 1.0 ) ] );
```

## Mapping notes

- A schema describes the JSON `unilang` converts (`unilang::types::json_to_value`). Checks JSON Schema leaves to `format` annotations — a URL's syntax, a file's existence — happen when the command runs.
- Optional arguments and record fields aren't `required`; the `null` that unilang also reads as "not given" isn't advertised.
- JSON Schema counts string lengths in characters, unilang in UTF-8 bytes: text outside ASCII can fit `maxLength` yet fail the rule.
