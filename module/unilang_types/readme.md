# unilang_types

The description types [unilang](https://crates.io/crates/unilang) commands are declared with — `Kind`, `OutputSchema`, `ValidationRule`, `ErrorCode`, `ErrorSchema`, `Effect` — with the reader of a command manifest's entries and the rules a definition must pass, shared by the runtime and the build-time code generator.

## Why a separate crate

A command manifest is read twice: by `unilang_build` when a build script generates the static registry, and by `unilang` when an application loads commands at run time. Both must accept exactly the same manifests and make the same commands of them, or a manifest that builds fails to load, or the reverse. This crate is the one copy both sides depend on: both read every entry through `CommandManifest`, and check it with the same definition rules. It needs nothing but `serde`, so a build script stays light.

Applications use these types through `unilang::data`, which re-exports every one of them. Depend on this crate directly only when reading manifests without the runtime.

## Components

| Item | Gives |
|------|-------|
| `Kind` / `FieldDefinition` | The recursive description language for arguments, outputs and error details, with a text form that round-trips |
| `OutputSchema` | The shape of a command's successful result |
| `ValidationRule` | A constraint on an argument's value, such as `minlength:3` |
| `ErrorCode` / `CustomCode` / `ErrorSchema` / `ErrorDefinition` | The failures a command reports, and the ones it declares |
| `Effect`, `SURFACE_*`, `check_exposure` | What running a command does, and the surfaces it's exposed on |
| `HELP_PARAMETER` / `is_reserved_parameter` / `reserved_parameter_problem` | The parameter name every command shares |
| `SchemaFingerprint` / `SchemaEncoding` | A stable identity of a schema's shape |
| `TextFormError` | Why a `Kind` or `ValidationRule` text didn't parse |
| `CommandManifest` / `ArgumentManifest` / `ArgumentAttributes` | A manifest entry as read: required fields, defaults, the name normalized, checked |
| `CommandStatus` / `construct_full_command_name` | A command's lifecycle status, and the full name its namespace and name make |
| `validate_command_name_core` and the other `validate_*_core` | The name, namespace and version rules |
| `storage_problem` / `argument_kind_problem` / `output_schema_problem` / `enum_default_problem` | Registration's definition rules, in its words |

## Example

```rust
use unilang_types::{ Kind, OutputSchema, ValidationRule };

let kind : Kind = "List(Record(name:String,stars?:Integer))".parse().unwrap();
assert_eq!( kind.to_string(), "List(Record(name:String,stars?:Integer))" );
assert!( OutputSchema::new( kind ).kind.output_kind_error().is_none() );

let rule : ValidationRule = "minlength:3".parse().unwrap();
assert_eq!( rule, ValidationRule::MinLength( 3 ) );
assert!( "min_length:3".parse::< ValidationRule >().is_err() );
```

The rules these types enforce are specified in unilang's documentation: the kind language in `docs/invariant/007_kind_description_language.md`, the mandatory output schema in `docs/invariant/008_mandatory_output_schema.md`, error codes in `docs/api/002_error_codes.md`.
