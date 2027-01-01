//! Build Domain Tests
//!
//! All tests related to build-time code generation: YAML extraction,
//! PHF generation, and compile-time static registry construction. The generator is
//! `unilang_build`, a dev-dependency, called directly or from a scratch crate's build script.

mod build {
  mod helpers_hint_generator;
  mod helpers_type_analyzer;
  mod validation;
  mod phf_codegen_no_leaked_dep;
  mod dependency_standards;
  mod build_runtime_separation;
  mod compile_fail_tests;
  mod codegen_harness;
  mod output_schema_build_time;
  mod help_parameter_build_time;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod consumer_crate;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod generated_source_round_trip;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod build_runtime_parity;
  #[ cfg( all( feature = "static_registry", feature = "yaml_parser" ) ) ]
  mod downstream_static_registry;
}
