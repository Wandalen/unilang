//! Pipeline Domain Tests
//!
//! Tests for the high-level pipeline API: command processing, batch execution,
//! validation, and convenience functions.

mod pipeline
{
  mod pipeline_core;
  #[ cfg( feature = "json_parser" ) ]
  mod json_command;
}
