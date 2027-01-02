//! Compile-fail test runner for type-state and private-field enforcement.
//!
//! ## Scope
//! Verifies that the type-state builder and private field constraints are
//! enforced at compile time by the Rust compiler. Each fixture in
//! `tests/compile_fail/` must fail to compile.
//!
//! ## Coverage
//! - T40: Builder without `.name()` does not compile (type-state enforcement) — also satisfies AP-1 and IN-2
//! - T50: Direct `name` field access does not compile (private field) — also satisfies AP-5
//! - T50b: Direct `description` field access does not compile (private field)
//! - T60: Builder without `.output_schema()` does not compile — FT-3 of `feature/06_web_api_modality`
//! - T61: `StaticCommandDefinition` literal without `output_schema` does not compile — FT-3
//! - T62: `StaticArgumentDefinition::new( "help", … )` in a `const` does not compile — FT-31 of `feature/04_help_system`
//! - T63: `.with_aliases( &[ "help" ] )` in a `const` does not compile — FT-31
//! - T64: `register_typed` with a routine returning `OutputData`, or a `Vec` of a type without
//!   `OutputValue`, does not compile, and the error lists what a routine can return — FR-SCHEMA-6
//! - T65: a match on `ErrorCode` naming every variant but no wildcard does not compile, since
//!   `ErrorCode` is `#[non_exhaustive]` — AP-16 of `api/02_error_codes`
//!
//! ## Related
//! - Fixture files: `tests/compile_fail/t40_*.rs`, `t50_*.rs`, `t50b_*.rs`, `t60_*.rs`, `t61_*.rs`, `t62_*.rs`, `t63_*.rs`, `t64_*.rs`, `t65_*.rs`
//! - Builder source: `src/data/command_definition/builder.rs`
//! - Core source: `src/data/command_definition/core.rs`
//! - Static source: `src/static_data/mod.rs`, `src/static_data/private/argument_types.rs`

// BUG-156 task/unilang/bug/156_spec_mirrors_describe_nonexistent_api.md — the module doc and the type-state test's doc don't name everything the runner runs
/// T40/T50/T60/T61: Type-state builder, private field, and mandatory output schema
/// compile-fail verification.
///
/// Runs each fixture through trybuild to confirm it is rejected by rustc.
// test_kind: tc_spec(T40), tc_spec(T50), ap_spec(AP-1), ap_spec(AP-5), in_spec(IN-2), ft_spec(FT-3)  [feature/06_web_api_modality]
#[ test ]
fn test_tc_compile_fail_type_state_and_private_fields()
{
  let t = trybuild::TestCases::new();
  t.compile_fail( "tests/compile_fail/t40_builder_missing_name.rs" );
  t.compile_fail( "tests/compile_fail/t50_private_field_name.rs" );
  t.compile_fail( "tests/compile_fail/t50b_private_field_description.rs" );
  t.compile_fail( "tests/compile_fail/t60_builder_missing_output_schema.rs" );
  t.compile_fail( "tests/compile_fail/t61_static_literal_missing_output_schema.rs" );
}

/// T62/T63: `StaticArgumentDefinition`'s `const` constructors refuse the reserved name `help`.
///
/// Runs each fixture through trybuild to confirm constant evaluation rejects it.
// test_kind: tc_spec(T62), tc_spec(T63), ft_spec(FT-31)  [feature/04_help_system]
#[ test ]
fn test_tc_compile_fail_reserved_help_parameter()
{
  let t = trybuild::TestCases::new();
  t.compile_fail( "tests/compile_fail/t62_static_argument_named_help.rs" );
  t.compile_fail( "tests/compile_fail/t63_static_argument_alias_help.rs" );
}

/// T64: a typed routine's return type must be a command output, and the compiler says what one is.
///
/// Runs the fixture through trybuild: the expected error is `CommandOutput`'s and `OutputValue`'s
/// own `#[diagnostic::on_unimplemented]` message, not rustc's generic unsatisfied bound.
// test_kind: tc_spec(T64)  [feature/006_web_api_modality FR-SCHEMA-6]
#[ test ]
fn test_tc_compile_fail_routine_output_without_command_output()
{
  let t = trybuild::TestCases::new();
  t.compile_fail( "tests/compile_fail/t64_routine_output_without_command_output.rs" );
}

/// T65: a match on `ErrorCode` outside `unilang_types` needs a wildcard arm.
///
/// Runs the fixture through trybuild: naming every variant, `Custom` included, doesn't make the
/// match exhaustive, because `#[non_exhaustive]` keeps room for built-in codes added later. The
/// expected error is E0004 on that match alone, so the fixture fails only for the missing
/// wildcard; without the attribute it would compile.
// test_kind: tc_spec(T65), ap_spec(AP-16)  [api/02_error_codes]
#[ test ]
fn test_tc_compile_fail_error_code_match_without_wildcard()
{
  let t = trybuild::TestCases::new();
  t.compile_fail( "tests/compile_fail/t65_error_code_match_without_wildcard.rs" );
}
