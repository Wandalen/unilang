//! Regression Domain Tests
//!
//! All tests related to bug prevention: critical bug reproduction tests,
//! regression prevention, and historical issue coverage.

mod regression {
  mod command_registration;
  mod dot_command_panic;
  mod example_yaml_discovery_bug;
  mod parameter_collection;
  mod command_namespace_format_validation;
  mod duplicate_command_registration;
  mod empty_args_handling;
  mod repeated_parameter_handling;
  mod namespace_split_and_help_qualification;
  mod dynamic_module_double_help_registration;
  mod declared_rust_version;
  mod doc_source_paths;
}