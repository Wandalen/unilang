# Pipeline Tests

Tests for the high-level pipeline API: command processing, batch execution,
validation, and convenience functions.

## Files

| File | Responsibility |
|------|----------------|
| `pipeline_core.rs` | Core pipeline processing: `process_command`, `process_batch`, validation, and convenience functions |
| `json_command.rs` | JSON calls: kinds, defaults, unknown and missing arguments, surfaces |
