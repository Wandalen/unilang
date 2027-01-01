//! The command name, namespace and version rules, defined in `unilang_types` so the runtime
//! loader, registration and the build-time generator apply the same ones, and re-exported
//! here.

/// Internal namespace.
mod private
{
  pub use unilang_types::
  {
    validate_command_name_core,
    validate_namespace_core,
    validate_version_core,
    validate_full_name_core,
    compute_full_name_core,
    validate_command_definition_core,
  };
}

mod_interface::mod_interface!
{
  exposed use private::validate_command_name_core;
  exposed use private::validate_namespace_core;
  exposed use private::validate_version_core;
  exposed use private::validate_full_name_core;
  exposed use private::compute_full_name_core;
  exposed use private::validate_command_definition_core;

  prelude use private::validate_command_name_core;
  prelude use private::validate_namespace_core;
  prelude use private::validate_version_core;
  prelude use private::validate_full_name_core;
  prelude use private::compute_full_name_core;
  prelude use private::validate_command_definition_core;
}
