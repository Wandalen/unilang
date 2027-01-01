//!
//! # Build / Runtime Parity Tests
//!
//! ## What This Tests
//!
//! One corpus of manifests — every way the build and the runtime loader used to read them
//! differently — goes through both paths: `unilang_build`, which a crate's build script runs,
//! and load plus registration (`CommandRegistry::builder().load_from_yaml_str`). Each manifest
//! must get the verdict listed for it on both, and where both accept, every generated command —
//! compiled in a scratch crate and converted back — must equal the loader's reading, field for
//! field.
//!
//! ## Why This Matters
//!
//! A manifest is compiled in or loaded at run time depending on how a crate is set up, and
//! may be both (a static registry plus a runtime reload). When the readings differ, the same
//! file is valid on one path and not the other, or yields a different command on each.
//!
//! ## Failure Interpretation
//!
//! - A case listed with both verdicts: a rule applies on one path only — the build's
//!   `check_manifests()` and registration's `validate_command_for_registration()` should call
//!   the same rule from `unilang_types`, and both read through `CommandManifest`.
//! - A case whose verdicts agree but differ from the listed one: the shared reading changed
//!   what it accepts.
//! - A line mismatch: a field is read, defaulted or generated differently — each line starts
//!   with the case's index in `MANIFESTS` and shows the command's `Debug` form.

use std::path::Path;
use super::codegen_harness::build;
use super::consumer_crate::{ self, describe_all };

/// Manifests whose two readings used to differ: what each exercises, whether it's accepted,
/// and its text.
const MANIFESTS : &[ ( &str, bool, &str ) ] =
&[
  ( "no version, idempotent or http_method_hint", true, "- { name: .greet, description: d, output_schema: { kind: String } }" ),
  ( "attributes without multiple", true, "- { name: .greet, description: d, output_schema: { kind: String }, arguments: [ { name: who, kind: String, attributes: { optional: true } } ] }" ),
  ( "argument without attributes", true, "- { name: .greet, description: d, output_schema: { kind: String }, arguments: [ { name: who, kind: String } ] }" ),
  ( "namespace without a leading dot", false, "- { name: status, namespace: session, description: d, output_schema: { kind: String } }" ),
  ( "validation rule as a map", false, "- { name: .age, description: d, output_schema: { kind: String }, arguments: [ { name: n, kind: Integer, validation_rules: [ { Min: 0 } ] } ] }" ),
  ( "validation rule as text", true, "- { name: .age, description: d, output_schema: { kind: String }, arguments: [ { name: n, kind: Integer, validation_rules: [ 'min:0' ] } ] }" ),
  ( "unquoted numeric version", true, "- { name: .greet, description: d, version: 1.10, output_schema: { kind: String } }" ),
  ( "default YAML types as a number", true, "- { name: .count, description: d, output_schema: { kind: String }, arguments: [ { name: n, kind: Integer, attributes: { optional: true, default: 5 } } ] }" ),
  ( "compact name", true, "- { name: .session.list, description: d, output_schema: { kind: String } }" ),
  ( "bare name with a namespace", true, "- { name: list, namespace: .session, description: d, output_schema: { kind: String } }" ),
  ( "empty name with a namespace", false, "- { name: '', namespace: .session, description: d, output_schema: { kind: String } }" ),
  ( "several values without List storage", false, "- { name: .tag, description: d, output_schema: { kind: String }, arguments: [ { name: tag, kind: String, attributes: { multiple: true } } ] }" ),
  ( "Enum default outside its choices", false, "- { name: .level, description: d, output_schema: { kind: String }, arguments: [ { name: level, kind: 'Enum(low,high)', attributes: { optional: true, default: mid } } ] }" ),
  ( "argument named help", false, "- { name: .greet, description: d, output_schema: { kind: String }, arguments: [ { name: help, kind: String } ] }" ),
  ( "unknown command field", false, "- { name: .greet, description: d, output_schema: { kind: String }, idempotant: false }" ),
  ( "no output_schema", false, "- { name: .greet, description: d }" ),
  ( "the same name twice", false, "- { name: .greet, description: d, output_schema: { kind: String } }\n- { name: .greet, description: e, output_schema: { kind: String } }" ),
];

/// The build's verdict on `yaml`: the generated source, or the build error's message.
fn build_verdict( index : usize, yaml : &str ) -> Result< String, String >
{
  let dir = Path::new( env!( "CARGO_TARGET_TMPDIR" ) ).join( "build_runtime_parity_manifests" );
  std::fs::create_dir_all( &dir ).unwrap_or_else( | error | panic!( "can't create {}: {error}", dir.display() ) );
  let path = dir.join( format!( "case_{index}.commands.yaml" ) );
  std::fs::write( &path, yaml ).unwrap_or_else( | error | panic!( "can't write {}: {error}", path.display() ) );
  build( &path ).map_err( | error | error.message().to_string() )
}

/// Every manifest gets one verdict, and the same commands, whether it's compiled in or loaded.
///
/// ## Root Cause
///
/// The manifest format had two parsers: the build script walked an untyped
/// `serde_yaml_ng::Value` with a per-field `unwrap_or` default, the runtime deserialized typed
/// definitions, and nothing tied their required fields, defaults or normalizations together.
/// Partial `attributes` compiled but didn't load, `idempotent` defaulted to `false` at build
/// time and `true` at run time, an unquoted `version: 1.10` loaded but failed the build, and a
/// dotless namespace compiled under a key no lookup reached.
///
/// ## Why Not Caught
///
/// No test ran one manifest through both paths. The build-time fixtures spelled out every
/// field, so the build's defaults never met the runtime's required fields.
///
/// ## Fix Applied
///
/// One reader: `unilang_types::CommandManifest` and `ArgumentManifest` read every entry, for
/// the runtime's `CommandDefinition` deserializer and for `unilang_build`, and registration's
/// definition rules (`storage_problem`, `reserved_parameter_problem`, `argument_kind_problem`,
/// `output_schema_problem`, `enum_default_problem`) live in `unilang_types`, applied by both.
///
/// ## Prevention
///
/// This test runs every way the two readings used to differ through both paths, pins each
/// verdict, and compiles the accepted ones to compare every generated command with the
/// loader's reading, field for field.
///
/// ## Pitfall
///
/// Two parsers of one format drift the moment either gains a field — share the parser itself,
/// never a comment claiming it's shared.
// test_kind: bug_reproducer(BUG-122)
#[ test ]
fn build_and_runtime_agree_on_every_manifest()
{
  let mut wrong = Vec::new();
  let mut generated = String::new();
  let mut main_body = String::new();
  let mut expected = Vec::new();
  for ( index, &( label, accepted, yaml ) ) in MANIFESTS.iter().enumerate()
  {
    let runtime = unilang::registry::CommandRegistry::builder().load_from_yaml_str( yaml ).map( | _ | () ).map_err( | error | error.to_string() );
    let build = build_verdict( index, yaml );
    if runtime.is_ok() != accepted || build.is_ok() != accepted
    {
      wrong.push( format!( "{index} ({label}), listed {}: runtime {runtime:?}, build {:?}", if accepted { "accepted" } else { "rejected" }, build.as_ref().map( | _ | "accepted" ) ) );
      continue;
    }
    if let Ok( source ) = build
    {
      generated.push_str( &format!( "mod case_{index}\n{{\n{source}}}\n" ) );
      main_body.push_str( &format!(
        "  for command in case_{index}::STATIC_COMMANDS.values()\n  {{\n  let definition = ::unilang::data::CommandDefinition::from( *command );\n  println!( \"{index}\\t{{definition:?}}\" );\n  }}\n"
      ));
      let definitions = unilang::loader::load_command_definitions_from_yaml_str( yaml ).expect( "accepted at runtime, so it loads" );
      expected.extend( definitions.iter().map( | definition | format!( "{index}\t{}", describe_all( definition ) ) ) );
    }
  }
  assert!( wrong.is_empty(), "each manifest must get its listed verdict on both paths:\n{}", wrong.join( "\n" ) );

  let output = consumer_crate::run( "build_runtime_parity", &generated, &main_body );
  let mut lines : Vec< String > = output.lines().map( String::from ).collect();
  lines.sort();
  expected.sort();
  assert_eq!( lines, expected, "every compiled command must equal the loader's reading of the same manifest" );
}
