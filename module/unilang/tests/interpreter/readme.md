# Interpreter Tests

Tests for command execution, context management, and output production.

## Files

| File | Responsibility |
|------|----------------|
| `command_execution.rs` | Command dispatch, routine invocation, and result handling |
| `execution_context.rs` | `ExecutionContext` and `CancellationToken`: interruption, surfaces, extensions, streaming |
| `async_routines.rs` | Async routines on any executor and from sync calls: interruption, panics, streaming |
