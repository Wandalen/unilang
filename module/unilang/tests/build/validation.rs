//! Tests for the build's validation of command definitions.
//!
//! ## Test Matrix
//!
//! | Test | Input | Expected | Status |
//! |------|-------|----------|--------|
//! | `test_ft9_in3_build_time_dot_prefix_rejected` | `invalid/missing_dot_prefix.yaml` | Build fails naming the name | Pass |
//! | `test_fixture_empty_version_rejected` | `invalid/empty_version.yaml` | Build fails | Pass |
//! | `test_fixture_empty_name_rejected` | `invalid/empty_name.yaml` | Build fails | Pass |
//! | `test_fixture_valid_yaml_accepted` | `valid/complete_command.yaml` | Registry generated | Pass |
//! | `test_fixture_with_aliases_accepted` | `valid/with_aliases.yaml` | Aliases generated | Pass |
//! | `test_error_includes_file_path` | `invalid/missing_dot_prefix.yaml` | Message names the file | Pass |
//!
//! ## Design Rationale
//!
//! These tests verify that the build validates all command definitions at compile
//! time using the shared `validation_core` rules, which the manifest reader
//! (`unilang_types::CommandManifest`) applies on both paths. They run the real build —
//! `unilang_build`, through `codegen_harness.rs` — on the fixtures in
//! `tests/test_data/build_time/`. This ensures:
//!
//! 1. Invalid YAML causes `cargo build` to fail with clear error messages
//! 2. The From<StaticCommandDefinition> conversion cannot panic at runtime
//! 3. Build.rs uses the same validation rules as runtime registration
//!
//! ## Related Hypotheses
//!
//! - H27: build.rs does NOT validate command names
//! - H28: build.rs uses `unwrap()` extensively - silent failures
//! - H31: From conversion uses `expect()` - RUNTIME PANIC on invalid names
//! - H37: build.rs does NOT use `validate_namespace` or `validate_command` functions
//!
//! ## Root Cause
//!
//! build.rs was implemented without validation, allowing invalid YAML to
//! generate code that panics at runtime during From conversion.
//!
//! ## Why Not Caught
//!
//! No tests existed for build.rs validation - only YAML parsing was tested.
//!
//! ## Fix Applied
//!
//! The build reads every entry through `unilang_types::CommandManifest`, which applies the
//! shared `validation_core` rules, and fails on the first entry they reject.
//!
//! ## Prevention
//!
//! All build.rs code paths must validate input before generating code.
//!
//! ## Pitfall
//!
//! Build scripts can silently generate bad code if validation is skipped.
//!
//! The unit tests for `validation_core` are in `tests/validation/core.rs`.

use super::codegen_harness::{ build_failure, fixture, generated_source };
use unilang::validation_core::validate_command_name_core;

// ============================================================================
// The build on the fixtures
// ============================================================================

/// FT-9: Build-time validation rejects YAML with invalid command names.
/// IN-3: validation_core shared logic produces identical results in both contexts.
// test_kind: ft_spec(FT-9)  [feature/01_command_registry], in_spec(IN-3)  [invariant/05_command_naming]
#[test]
fn test_ft9_in3_build_time_dot_prefix_rejected()
{
  let message = build_failure( "invalid/missing_dot_prefix.yaml" );
  assert!(
    message.contains( "dot prefix" ) && message.contains( "'invalid_no_dot'" ),
    "Error message should name the command and the dot prefix requirement: {message}"
  );
}

/// The build rejects a command whose version is empty.
#[test]
fn test_fixture_empty_version_rejected()
{
  let message = build_failure( "invalid/empty_version.yaml" );
  assert!(
    message.contains( "'.test.empty_version'" ) && message.contains( "cannot be empty" ),
    "Error message should name the command and the empty version: {message}"
  );
}

/// The build rejects an empty command name, even where a namespace could prefix it.
#[test]
fn test_fixture_empty_name_rejected()
{
  let message = build_failure( "invalid/empty_name.yaml" );
  assert!(
    message.contains( "Command name cannot be empty" ),
    "Error message should mention the empty name: {message}"
  );
}

/// A command with every field set is generated.
#[test]
fn test_fixture_valid_yaml_accepted()
{
  let source = generated_source( "valid/complete_command.yaml" );
  assert!(
    source.contains( "\".test.complete\" => &CMD_0" ),
    "The command should be in the registry:\n{source}"
  );
}

/// A command's aliases are generated.
#[test]
fn test_fixture_with_aliases_accepted()
{
  let source = generated_source( "valid/with_aliases.yaml" );
  for alias in [ "\"ta\"", "\"aliased\"", "\"alias_test\"" ]
  {
    assert!( source.contains( alias ), "The command's alias {alias} should be generated:\n{source}" );
  }
}

// ============================================================================
// Test error message quality (STATC compliant)
// ============================================================================

/// Error messages must include file path for actionability
#[test]
fn test_error_includes_file_path()
{
  let relative = "invalid/missing_dot_prefix.yaml";
  let message = build_failure( relative );
  assert!(
    message.starts_with( &format!( "In file '{}'", fixture( relative ).display() ) ),
    "Error should name the manifest for actionability: {message}"
  );
}

/// Error messages must include the invalid value for context
#[test]
fn test_error_includes_invalid_value()
{
  let result = validate_command_name_core( "bad_name" );
  assert!( result.is_err(), "Expected validation error for name missing dot prefix: \"bad_name\"" );

  let err = result.unwrap_err();
  assert!(
    err.contains( "bad_name" ),
    "Error should include the invalid value: {err}"
  );
}

/// Error messages must explain how to fix the issue
#[test]
fn test_error_includes_fix_guidance()
{
  let result = validate_command_name_core( "missing_dot" );
  assert!( result.is_err(), "Expected validation error for name missing dot prefix: \"missing_dot\"" );

  let err = result.unwrap_err();
  assert!(
    err.contains( ".chat" ) || err.contains( "e.g." ),
    "Error should include example of correct format: {err}"
  );
}

/// IN-4: Build-time validation rejects manifest entry without dot prefix.
///
/// The command naming invariant requires every command name to start with a dot.
/// The `validate_command_name_core` function enforces this rule in both build.rs
/// and runtime contexts. A manifest entry like `build` (no dot) must be rejected
/// with an actionable error that includes the invalid name and fix guidance.
// test_kind: in_spec(IN-4)  [invariant/05_command_naming]
#[test]
fn test_in4_build_time_validation_rejects_missing_dot_prefix()
{
  let invalid_names = vec![ "build", "deploy", "test_command", "video.convert" ];

  for name in invalid_names
  {
    let result = validate_command_name_core( name );
    assert!(
      result.is_err(),
      "IN-4: manifest entry {:?} without dot prefix must be rejected at build time",
      name
    );

    let err = result.unwrap_err();
    assert!(
      err.contains( "dot prefix" ) || err.contains( "start with" ),
      "IN-4: error must mention dot prefix requirement for {:?}: {}",
      name, err
    );
    assert!(
      err.contains( name ),
      "IN-4: error must include the invalid name {:?}: {}",
      name, err
    );
  }
}
