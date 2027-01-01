//! Build Domain Tests
//!
//! All tests related to build-time code generation: YAML extraction,
//! PHF generation, and compile-time static registry construction.

mod build {
  mod helpers_hint_generator;
  mod helpers_type_analyzer;
  mod validation;
  mod phf_codegen_no_leaked_dep;
  mod dependency_standards;
  mod build_runtime_separation;
  mod compile_fail_tests;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod codegen_harness;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod output_schema_build_time;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod help_parameter_build_time;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod consumer_crate;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod generated_source_round_trip;
}

// The build script's codegen and the modules it reaches through `crate::`, compiled in
// unchanged and at the same paths as `build/main.rs` declares them, so the build-time
// tests (through `build/codegen_harness.rs`) run the real codegen rather than a copy.
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code, clippy::useless_format ) ]
#[ path = "../build/codegen.rs" ]
mod codegen;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../build/validation.rs" ]
mod validation;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../build/error.rs" ]
mod error;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../src/data/kind.rs" ]
mod kind;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../src/data/output_schema.rs" ]
mod output_schema;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../src/data/reserved_parameter.rs" ]
mod reserved_parameter;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../src/data/validation_rule.rs" ]
mod validation_rule;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../src/data/error_code.rs" ]
mod error_code;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../src/data/error_schema.rs" ]
mod error_schema;
#[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
#[ allow( dead_code ) ]
#[ path = "../src/data/command_semantics.rs" ]
mod command_semantics;
