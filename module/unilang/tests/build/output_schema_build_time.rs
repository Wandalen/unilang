//!
//! # Build-Time Output Schema Tests (FR-SCHEMA-1, FR-SCHEMA-5)
//!
//! ## What This Tests
//!
//! The build script's own `generate_static_commands()`, which `tests/build.rs` compiles in from
//! `build/codegen.rs`, run on manifests from `tests/test_data/build_time/`. A command with no
//! `output_schema`, an unparseable kind, an unparseable field kind, or a record kind without
//! fields fails the build naming the command. A valid `List(Object)` schema with an `Enum`
//! field is generated as exactly those kinds.
//!
//! ## Why This Matters
//!
//! Output kinds used to go through the lenient mapping argument kinds still use, where any
//! unknown or composite kind becomes `StaticKind::String`: a typo, a `List(Object)` or an
//! `Enum` shipped as a wrong schema without a word. Running the real codegen, not a copy of
//! its rules, is what makes these tests break when the build script does.
//!
//! ## Failure Interpretation
//!
//! - `malformed_output_schemas_fail_the_build` reports a manifest that built: `parse_output_schema()`
//!   in `build/validation.rs` stopped rejecting that case, or `generate_static_commands()`
//!   stopped calling it.
//! - It reports a message lacking the command or the problem: the error text in
//!   `parse_output_schema()` or in `Kind`'s parser changed.
//! - `composite_output_kinds_are_generated_exactly` fails: `Kind::static_expr()` in
//!   `src/data/kind.rs` (which `build/codegen.rs` calls) lost a composite kind or fell back
//!   to `StaticKind::String`.

use super::codegen_harness::{ build_failure, destination, manifest };

/// FT-4: each malformed manifest fails the build with a message naming the command and the
/// problem.
// test_kind: ft_spec(FT-4)  [feature/06_web_api_modality]
#[ test ]
fn malformed_output_schemas_fail_the_build()
{
  let cases =
  [
    ( "invalid/missing_output_schema.yaml", ".test.no_schema", "has no output_schema" ),
    ( "invalid/unknown_output_kind.yaml", ".test.kind_typo", "Unknown kind: Strng" ),
    ( "invalid/unknown_output_field_kind.yaml", ".test.field_kind_typo", "Unknown kind: Strng" ),
    ( "invalid/record_without_fields.yaml", ".test.empty_record", "kind 'Object' describes records, so it needs at least one field" ),
  ];
  for ( relative, command, problem ) in cases
  {
    let message = build_failure( relative );
    assert!( message.contains( "BUILD ERROR: Invalid output schema" ), "{relative}: failed for another reason: {message}" );
    assert!( message.contains( &format!( "'{command}'" ) ), "{relative}: message must name {command}, got: {message}" );
    assert!( message.contains( problem ), "{relative}: message must say '{problem}', got: {message}" );
  }
}

/// FT-4: a `List(Object)` schema with an `Enum` field is generated as exactly those kinds.
// test_kind: ft_spec(FT-4)  [feature/06_web_api_modality]
#[ test ]
fn composite_output_kinds_are_generated_exactly()
{
  let relative = "valid/record_list_output.yaml";
  let dest = destination( relative );
  crate::codegen::generate_static_commands( &dest, &manifest( relative ) );
  let source = std::fs::read_to_string( &dest ).unwrap_or_else( | error | panic!( "can't read {}: {error}", dest.display() ) );

  let expected = "  kind: ::unilang::static_data::StaticKind::List( &::unilang::static_data::StaticKind::Record( &[ \
    ::unilang::static_data::StaticFieldDefinition { name : \"path\", kind : ::unilang::static_data::StaticKind::Path, description : \"Where the record lives\", optional : false, sensitive : false }, \
    ::unilang::static_data::StaticFieldDefinition { name : \"level\", kind : ::unilang::static_data::StaticKind::Enum( &[ \"low\", \"high\" ] ), description : \"\", optional : true, sensitive : false } ] ), None ),\n  \
    description: \"One entry per record\",\n  sensitive: false,";
  assert!( source.contains( expected ), "generated source must contain `{expected}`:\n{source}" );
  assert!( !source.contains( "StaticKind::String" ), "nothing in this manifest is a String, so no StaticKind::String may be generated:\n{source}" );
}
