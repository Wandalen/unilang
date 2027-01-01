# Interpreter Module

Child modules of `interpreter.rs`, which runs verified commands: what a command runs with, and how async routines run.

## Files

| File | Responsibility |
|------|----------------|
| `execution_context.rs` | `ExecutionContext` and the `OutputSink` streaming trait |
| `cancellation.rs` | `CancellationToken` and its `Cancelled` future |
| `async_execution.rs` | Supervising async routines and blocking on them from sync code |
