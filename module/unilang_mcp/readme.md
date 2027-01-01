# unilang_mcp

An [MCP](https://modelcontextprotocol.io) server for any [unilang](https://crates.io/crates/unilang) command registry. Every command becomes a tool whose input schema, output schema and annotations are generated from its definition, and calls run through the unilang pipeline in an `ExecutionContext` your code builds. It speaks MCP over stdio, or over Streamable HTTP with the `http` feature.

## Why a separate crate

A model calling tools is one more surface beside the CLI and the REPL. Nothing about it belongs in the framework: the protocol, its transports and their dependencies stay here, while the definitions it reads are the same ones every other surface uses, so a tool can't drift from its command.

## Example

```rust
use unilang::data::{ CommandDefinition, Effect, Kind };
use unilang::registry::CommandRegistry;
use unilang_mcp::McpServer;

let mut registry = CommandRegistry::new();
let count = CommandDefinition::former()
  .name( ".files.count" )
  .description( "Counts files" )
  .effect( Effect::ReadOnly )
  .output_schema( Kind::Integer )
  .end();
registry.register_typed( &count, | _, _ | Ok( 3_i64 ) ).unwrap();

let server = McpServer::new( registry );
let call = serde_json::json!( { "jsonrpc" : "2.0", "id" : 1, "method" : "tools/call", "params" : { "name" : "files.count" } } );
assert_eq!( server.handle( &call ).unwrap()[ "result" ][ "structuredContent" ], serde_json::json!( { "result" : 3 } ) );

// For an MCP client that starts this process: server.serve_stdio()
// Over HTTP (feature `http`): axum::serve( listener, server.router( "/mcp" ) )
```

`examples/text_tools.rs` serves a tool both ways; its header shows the commands to try it.

## From command to tool

| Command | Tool |
|---------|------|
| full name `.files.count` | name `files.count`: the leading dot dropped |
| description | description |
| arguments | `inputSchema`: `unilang_schema`'s input schema, standard keywords only — aliases aren't JSON names |
| output schema | `outputSchema`; a kind other than a record, map or object is wrapped as `{ "result" : … }`, since MCP's structured content is an object |
| effect, idempotent | annotations: `read_only` gives `readOnlyHint`; `mutating` and `destructive` give `readOnlyHint: false`, `destructiveHint` and `idempotentHint`; with no effect declared, only an `idempotentHint: true`, leaving MCP's cautious defaults |
| surfaces, hidden | a tool only when exposed on `mcp` (no surfaces declared means all) and not hidden from listings, so help companions aren't tools |

## Calls

- Success: the command's output text as `content`, and its value as `structuredContent`, matching `outputSchema`. The text is the command's own, not the JSON re-serialized, so a client without structured content shows what the CLI would.
- A failed command — bad arguments included — is a tool result with `isError: true` and the error envelope `{ "code", "message", "details" }` as its text, so a model can read why and retry.
- A name that isn't a tool, or malformed `tools/call` params, is a JSON-RPC error (-32602).
- `with_context` builds each call's `ExecutionContext` from `CallInfo` (the command, its arguments, and over HTTP the request headers): the place to resolve the caller, set a deadline, attach extensions. The server sets the `mcp` surface.

## Transports

| Transport | Call | Behavior |
|-----------|------|----------|
| stdio | `serve_stdio()`, or `serve( reader, writer )` | One message per line each way. Each call runs on its own thread; `notifications/cancelled` cancels that call's context and drops its reply. At end of input, running calls finish and reply. |
| Streamable HTTP | `router( path )` (feature `http`) | Stateless: each POST carries one message and gets JSON back, or 202 for a notification. GET and DELETE get 405. A foreign `Origin` gets 403 (`with_allowed_origins` adds allowed ones), an unspoken `MCP-Protocol-Version` 400. Async routines run as tokio tasks, sync ones on the blocking pool; a call finishes even if its client hangs up, as MCP asks. Calls run, and origins are checked, by `unilang_http`'s `run_json_call` and `origin_allowed`, as its REST API does. |

Protocol versions spoken: 2025-11-25 (offered by default), 2025-06-18, 2025-03-26, 2024-11-05. Only tools are served; batches, sessions and server-sent streams aren't.

## Features

| Feature | Gives |
|---------|-------|
| `enabled` (default) | `McpServer`, stdio — std only |
| `http` | `router`, `with_allowed_origins`, `CallInfo::headers`; axum and `unilang_http` |

Either needs Rust 1.88 or newer: the workspace's `rust-version`, which unilang's own dependencies set.
