//!
//! # Build-Time Output Schema Tests (FR-SCHEMA-1, FR-SCHEMA-5)
//!
//! ## What This Tests
//!
//! `unilang_build` — the generator every crate's build script calls — run on manifests from
//! `tests/test_data/build_time/`. A command with no `output_schema`, an unparseable kind, an
//! unparseable field kind, or a record kind without fields fails the build naming the file and
//! the command. A valid `List(Object)` schema with an `Enum` field is generated as exactly
//! those kinds.
//!
//! ## Why This Matters
//!
//! Output kinds used to go through the lenient mapping argument kinds still use, where any
//! unknown or composite kind becomes `StaticKind::String`: a typo, a `List(Object)` or an
//! `Enum` shipped as a wrong schema without a word. Running the real generator, not a copy of
//! its rules, is what makes these tests break when the build does.
//!
//! ## Failure Interpretation
//!
//! - `malformed_output_schemas_fail_the_build` reports a manifest that built: the manifest
//!   reader (`unilang_types::CommandManifest`, `OutputSchema`'s deserializer) stopped rejecting
//!   that case, or `unilang_build`'s `check_manifests()` stopped applying
//!   `output_schema_problem()`.
//! - It reports a message lacking the file, the command or the problem: the error text of the
//!   reader, of `output_schema_problem()` or of `Kind`'s parser changed.
//! - `composite_output_kinds_are_generated_exactly` fails: `Kind::static_expr()` in
//!   `unilang_types` (which `unilang_build`'s codegen calls) lost a composite kind or fell back
//!   to `StaticKind::String`.

use super::codegen_harness::{ build_failure, fixture, generated_source };

/// FT-4: each malformed manifest fails the build with a message naming the file, the command
/// and the problem.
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
    let file = format!( "In file '{}'", fixture( relative ).display() );
    assert!( message.starts_with( &file ), "{relative}: message must name the file, got: {message}" );
    assert!( message.contains( &format!( "'{command}'" ) ), "{relative}: message must name {command}, got: {message}" );
    assert!( message.contains( problem ), "{relative}: message must say '{problem}', got: {message}" );
  }
}

/// FT-4: a `List(Object)` schema with an `Enum` field is generated as exactly those kinds.
// test_kind: ft_spec(FT-4)  [feature/06_web_api_modality]
#[ test ]
fn composite_output_kinds_are_generated_exactly()
{
  let source = generated_source( "valid/record_list_output.yaml" );

  let expected = "  kind: ::unilang::static_data::StaticKind::List( &::unilang::static_data::StaticKind::Record( &[ \
    ::unilang::static_data::StaticFieldDefinition { name : \"path\", kind : ::unilang::static_data::StaticKind::Path, description : \"Where the record lives\", optional : false, sensitive : false }, \
    ::unilang::static_data::StaticFieldDefinition { name : \"level\", kind : ::unilang::static_data::StaticKind::Enum( &[ \"low\", \"high\" ] ), description : \"\", optional : true, sensitive : false } ] ), None ),\n  \
    description: \"One entry per record\",\n  sensitive: false,";
  assert!( source.contains( expected ), "generated source must contain `{expected}`:\n{source}" );
  assert!( !source.contains( "StaticKind::String" ), "nothing in this manifest is a String, so no StaticKind::String may be generated:\n{source}" );
}
