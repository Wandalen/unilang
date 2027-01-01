# Feature: Pipeline

### Scope

- **Purpose:** Define behavioral requirements for command execution pipeline orchestration
- **Responsibility:** FR-PIPE-1 through FR-PIPE-7: parse→semantic→execute flow, batch, sequence, argv, execution context, async routines, JSON calls
- **In Scope:** Pipeline orchestration requirements, batch vs sequence semantics, argv integration, what a command runs with, async and structured entry points
- **Out of Scope:** Parser implementation, interpreter internals, performance characteristics

### Design

The pipeline is a stateless orchestrator that composes three independent stages in a fixed order: Parse → Semantic Analyze → Execute. Each stage is a separate actor with a single responsibility. The parser converts raw string input into a structured `GenericInstruction` with no knowledge of command definitions. The semantic analyzer validates the instruction against the registry and produces a `VerifiedCommand` with fully typed, bound argument values. The interpreter dispatches the `VerifiedCommand` to its registered routine.

Error propagation is short-circuit: each stage produces either a success value passed to the next stage or an error returned immediately to the caller, with no partial execution. This guarantees that routines only run when the input has been fully validated.

The pipeline exposes two execution modes beyond single-command invocation. Batch mode executes all commands in a list independently, collecting all results regardless of individual failures. Sequence mode executes commands in order and stops immediately on the first failure. Both modes reuse the same stateless pipeline components, making REPL-style repeated invocation efficient with no state accumulation between calls.

Help request interception is transparent: when the semantic analyzer detects a help request (`help::1`, which every command accepts, or an unquoted `?` or `??` token, bare, positional, or `name::??`), it returns a `HelpRequested` signal that the pipeline converts to a successful `OutputData` containing formatted help text before returning to the caller. Integrators do not need to handle this case separately; a value that must reach a routine as `?` or `??` is quoted.

The argv-based API accepts a `&[String]` array directly from the operating system, intelligently recombining consecutive elements to preserve argument boundaries before passing to the parser. This eliminates the information loss that occurs when shell-provided argument arrays are naively joined into a single string.

Every entry point takes an `ExecutionContext`, which is what a surface tells a command about the call: who traced it, how long it may take, whether the caller gave up, which surface it came through, typed extensions such as a resolved caller, and where to stream partial output. The framework enforces only what it can enforce without preempting a routine — no command starts once the call is cancelled or late — and leaves the rest cooperative.

Two more entry points serve surfaces that aren't text. Async routines run on whatever executor the host has, because the framework depends on none, and the sync entry points block on them, so one registration serves a CLI and a server alike. JSON calls skip the parser: an adapter receiving a structured call (an MCP `tools/call`, an HTTP request) hands over a command name and a JSON object of arguments, and gets command text's checks applied to it, so no surface ever builds command text, and no quoting bug can sit between a structured call and its command.

### FR-PIPE-1 (Pipeline Orchestration)

The `Pipeline` API **must** correctly orchestrate the full sequence: Parsing → Semantic Analysis → Interpretation.

**Implementation status:** ✅ Implemented as `Pipeline::process_command()`. Orchestrates full Parse → SemanticAnalysis → Interpretation sequence. Comprehensive test coverage in the pipeline test suite.

### FR-PIPE-2 (Batch Processing)

The `Pipeline::process_batch` method **must** execute a list of commands independently, collecting results for each and not stopping on individual failures.

**Implementation status:** ✅ Implemented as `Pipeline::process_batch()`. Executes commands independently, collects all results, continues on individual failures. Returns `BatchResult`.

### FR-PIPE-3 (Sequence Processing)

The `Pipeline::process_sequence` method **must** execute a list of commands in order and **must** terminate immediately upon the first command failure.

**Implementation status:** ✅ Implemented as `Pipeline::process_sequence()`. Executes commands in order, terminates immediately on first failure. Returns `BatchResult`.

### FR-PIPE-4 (Argv-Based Command Execution)

The framework **must** provide argv-based parsing and execution APIs (`Pipeline::process_command_from_argv`, `Pipeline::process_command_from_argv_simple`) that accept command-line arguments as `&[String]` arrays. These methods **must** intelligently combine consecutive argv elements to preserve argument boundaries: elements containing `::` start named arguments, following elements without `::` or `.` prefix are combined into parameter values with proper quoting. This eliminates information loss when CLI applications receive OS-provided argv arrays, enabling natural shell syntax without special quoting requirements. The argv API **must** integrate with the full semantic analysis and execution pipeline, providing identical functionality to string-based APIs while preserving type-safe argv boundaries.

**Implementation status:** ✅ Implemented in the parser engine (`parse_from_argv`) and pipeline (`process_command_from_argv`, `process_command_from_argv_simple`). Comprehensive test coverage in the argv API test suite. Resolves Task 080 CLI integration issues.

### FR-PIPE-5 (Execution Context)

Every entry point **must** take an `ExecutionContext` and hand it to the routine: an optional trace id, deadline, `CancellationToken`, surface, typed extensions, and an `OutputSink`.

- **Interruption:** no command **must** start once the context is cancelled (`Cancelled`) or past its deadline (`DeadlineExceeded`). A running sync routine checks for itself between steps (`check_interrupted()`); clones of a token share one signal, so the caller's cancellation reaches the routine's copy.
- **Surface:** with a surface set, a command not exposed on it **must** resolve as not found, in command text and JSON calls alike, and **must not** appear in `.help` listings.
- **Streaming:** a routine **may** emit chunks while it runs (`emit()`); each surface decides what a chunk becomes, and without a sink `emit` returns `false`, so the routine can return everything at the end instead.

**Implementation status:** ✅ Implemented in `src/interpreter/` (`ExecutionContext`, `CancellationToken`, `OutputSink`) and `Interpreter::run`. Covered by `tests/interpreter/execution_context.rs`.

### FR-PIPE-6 (Async Routines)

With feature `async`, a command **may** be registered with an async routine (`register_async`), and the framework **must not** depend on any async runtime for it:

- `Pipeline::process_command_async` **must** await the routine on the caller's executor, and the sync entry points **must** block on it on the calling thread, so one registration serves both.
- Cancelling **must** interrupt a waiting routine at once, dropping its future, and the deadline **must** do so once it passes.
- A panic in the routine, or in any poll of its future, **must** become the command's failure rather than unwinding into the caller, as a sync routine's does.

**Implementation status:** ✅ Implemented in `src/interpreter/async_execution.rs`, `CommandRegistry::register_async` and `Pipeline::process_command_async`. Covered by `tests/interpreter/async_routines.rs`, which drives everything with a hand-rolled executor.

### FR-PIPE-7 (JSON Calls)

With feature `json_parser`, `Pipeline::process_json_command( name, &arguments, context )` (and `process_json_command_async` with `async`) **must** run a command from a JSON object of arguments, applying command text's checks:

- the command **must** exist on the context's surface;
- each argument **must** convert to its kind (`json_to_value`) and pass its validation rules; an argument **must** be named canonically, never by alias, and an unknown name **must** fail;
- a missing optional argument, or `null` for one whose kind isn't `Nullable`, **must** take its default; a missing required one **must** fail with `ArgumentMissing` — an interactive one too, since a JSON call has no one to prompt (FR-WEBAPI-6, FR-MCP-4);
- a `multiple` argument **must** take an array of its kind's values and bind them as repeating it in command text does.

**Implementation status:** ✅ Implemented as `SemanticAnalyzer::verify_json_call` (`src/semantic/json_call.rs`) and the two pipeline methods. Covered by `tests/pipeline/json_command.rs`; `unilang_mcp` and `unilang_http` run every call through it.

### APIs

| File | Relationship |
|------|--------------|
| [001_public_types.md](../api/001_public_types.md) | Types used in pipeline operations |

### Features

| File | Relationship |
|------|--------------|
| [001_command_registry.md](001_command_registry.md) | Command registry queried by pipeline |
| [002_argument_system.md](002_argument_system.md) | Argument binding performed by pipeline |
| [004_help_system.md](004_help_system.md) | Help commands processed by pipeline |
| [005_repl_interactive.md](005_repl_interactive.md) | REPL that reuses this pipeline |

### Sources

| File | Relationship |
|------|--------------|
| `src/pipeline/` | Pipeline module: core, batch, argv, async and JSON entry points |
| `src/interpreter.rs` | Command execution interpreter |
| `src/interpreter/` | FR-PIPE-5/6: execution context, cancellation, async execution |
| `src/semantic/json_call.rs` | FR-PIPE-7: JSON call verification |

### Tests

| File | Relationship |
|------|--------------|
| `tests/pipeline/pipeline_core.rs` | FR-PIPE-1..4: process, batch, sequence, argv spec cases |
| `tests/pipeline/json_command.rs` | FR-PIPE-7: JSON calls |
| `tests/interpreter/execution_context.rs` | FR-PIPE-5: interruption, surfaces, extensions, streaming |
| `tests/interpreter/async_routines.rs` | FR-PIPE-6: async routines on both entry paths |
| `tests/cli/` | CLI integration tests |
| `tests/interpreter/` | Interpreter execution tests |
