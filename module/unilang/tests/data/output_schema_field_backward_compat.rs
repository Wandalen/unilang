//!
//! # `output_schema` Field Backward Compatibility Tests - CRITICAL
//!
//! ## What This Tests
//!
//! That adding the `output_schema` field does not break any existing command definition
//! that doesn't know about it: YAML with no `output_schema:` key, and builder-DSL code with
//! no `.output_schema(...)` call, must both keep working exactly as before.
//!
//! ## Why This Matters
//!
//! `output_schema` is `Option<OutputSchema>`, defaulted `None` everywhere it's constructed
//! (`CommandDefinition::new()`, the builder's `new()`, `StaticCommandDefinition::new()`, and
//! the `unwrap_or( None )` default in `serde_impl.rs`'s `Deserialize`). Every existing project
//! using unilang predates this field; none of their YAML or builder code mentions it. These
//! tests prevent:
//! - Breaking deserialization of YAML manifests written before this field existed
//! - Forcing every builder-DSL call site to be updated just to keep compiling
//! - Surprising behavior changes for commands that never declare a result shape
//!
//! ## Failure Interpretation
//!
//! - `yaml_without_output_schema_key_deserializes` fails: **the additive-compatibility
//!   contract is broken** — `serde_impl.rs`'s absent-key default path regressed.
//! - `builder_without_output_schema_call_defaults_to_none` fails: a builder construction
//!   path's default changed from `None`.

use unilang::data::CommandDefinition;

#[ test ]
fn yaml_without_output_schema_key_deserializes()
{
  let yaml = r#"
name: ".legacy"
namespace: ""
description: "A command from before output_schema existed"
hint: ""
arguments: []
routine_link: null
status: "stable"
version: "1.0.0"
tags: []
aliases: []
permissions: []
idempotent: true
deprecation_message: ""
http_method_hint: ""
examples: []
"#;

  let cmd : CommandDefinition = serde_yaml_ng::from_str( yaml ).expect( "YAML with no output_schema key must still deserialize" );

  assert_eq!( cmd.name().as_str(), ".legacy" );
  assert!( cmd.output_schema().is_none(), "absent output_schema: key must default to None" );
}

#[ test ]
fn builder_without_output_schema_call_defaults_to_none()
{
  let cmd = CommandDefinition::former()
    .name( ".no_schema_builder" )
    .description( "Built without ever calling .output_schema(...)" )
    .end();

  assert!( cmd.output_schema().is_none(), "builder construction without .output_schema(...) must default to None" );
}

#[ test ]
fn builder_with_output_schema_still_builds_normally()
{
  use unilang::data::{ Kind, OutputSchema };

  let cmd = CommandDefinition::former()
    .name( ".with_schema_builder" )
    .description( "Built with an explicit output_schema" )
    .end()
    .with_output_schema( OutputSchema::new( Kind::Boolean ) );

  let schema = cmd.output_schema().expect( "explicitly-set schema should be Some" );
  assert!( matches!( schema.kind, Kind::Boolean ) );
}
