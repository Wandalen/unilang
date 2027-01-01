# unilang_http

A REST API for any [unilang](https://crates.io/crates/unilang) command registry, on [axum](https://crates.io/crates/axum). Each command is served at a path made from its name, on a method chosen from its declared effect; its arguments come from the query string or a JSON body, its output is the JSON response body, and each error code is an HTTP status. Calls run through the unilang pipeline in an `ExecutionContext` your code builds.

## Why a separate crate

HTTP is one more surface beside the CLI, the REPL and MCP. Nothing about it belongs in the framework: routing, statuses and their dependencies stay here, while the definitions it reads are the same ones every other surface uses, so a route can't drift from its command.

## Example

```rust
use axum::body::Body;
use axum::http::Request;
use tower::ServiceExt;
use unilang::data::{ ArgumentDefinition, CommandDefinition, Effect, Kind };
use unilang::registry::CommandRegistry;
use unilang_http::HttpApi;

let mut registry = CommandRegistry::new();
let add = CommandDefinition::former()
  .name( ".math.add" )
  .description( "Adds two integers" )
  .arguments( vec!
  [
    ArgumentDefinition::former().name( "a" ).kind( Kind::Integer ).end(),
    ArgumentDefinition::former().name( "b" ).kind( Kind::Integer ).end(),
  ])
  .effect( Effect::ReadOnly )
  .output_schema( Kind::Integer )
  .end();
registry.register_typed( &add, | command, _ | Ok( command.get_integer( "a" ).unwrap_or_default() + command.get_integer( "b" ).unwrap_or_default() ) ).unwrap();
let router = HttpApi::new( registry ).router();

tokio::runtime::Runtime::new().unwrap().block_on( async
{
  // Read-only, so served on GET, its arguments in the query.
  let response = router.oneshot( Request::get( "/math/add?a=2&b=3" ).body( Body::empty() ).unwrap() ).await.unwrap();
  assert_eq!( response.status(), 200 );
  assert_eq!( &axum::body::to_bytes( response.into_body(), usize::MAX ).await.unwrap()[ .. ], b"5" );
});

// To serve it: axum::serve( listener, router ), or nest it with axum::Router::nest( "/api", router ).
```

`examples/notes_api.rs` serves a small note store; its header lists `curl` commands to try each route and refusal.

## From command to route

| Command | Route |
|---------|-------|
| full name `.video.cut` | path `/video/cut`. Each part is percent-decoded on its own; a part that's empty, or holds `.` or `/` once decoded, names nothing, so a command has one path and one spelling of it |
| effect | method: GET for `read_only`, POST for anything else |
| `http_method_hint` | the method instead, when it names GET, POST, PUT, PATCH or DELETE in any case — GET only for a `read_only` command, since browsers send GET across sites without asking and caches and crawlers repeat it |
| surfaces, hidden | served only when exposed on `http` (no surfaces declared means all) and not hidden from listings |

## Requests

- GET and DELETE take arguments from the query string, POST, PUT and PATCH from a JSON object body (an empty one means none). Names are canonical, as in any JSON call: aliases aren't names.
- A query value is read as JSON when it's JSON of its argument's kind (`?count=3`, `?tags=["a","b"]`, `?note=null`) and as text otherwise (`?name=Ann`). A list argument takes an item per repetition (`?tags=a&tags=b`), a `multiple` one a value per repetition.
- `with_context` builds each call's `ExecutionContext` from `CallInfo` (the command, its arguments, the method and the headers): the place to resolve the caller, set a deadline, attach extensions. The API sets the `http` surface.
- A browser request whose `Origin` is neither this machine nor allowed (`with_allowed_origins`) gets 403, so a page from another site can't run commands through a visitor's browser.
- Async routines run as tokio tasks, sync ones on the blocking pool. A call finishes even if its client hangs up, so a half-done command isn't cut short; a deadline set by the hook bounds it instead.

## Responses

| Outcome | Status | Body |
|---------|--------|------|
| success | 200 | the output's JSON value as `application/json`: `3`, `"text"`, a record as its object |
| no command served at the path | 404 | envelope, `UNILANG_COMMAND_NOT_FOUND` |
| a method the command isn't served on | 405 | empty; `Allow` names the method |
| a body that isn't a JSON object | 400 | envelope, `UNILANG_PARSE_ERROR` |
| arguments refused: missing, mistyped, rule broken, unknown | 422 | envelope with the unilang code |
| a command's own error code | 422 | envelope, with the error's `details` |
| not implemented, cancelled, past its deadline | 501, 503, 504 | envelope |
| output contradicting its schema, any other failure | 500 | envelope, `UNILANG_INTERNAL_ERROR`; a sensitive output's content withheld |
| an `Origin` not allowed | 403 | text |

The envelope is the error's `{ "code", "message", "details" }`. `with_status` gives any code another status: a command's `note.CONFLICT` a 409, say.

## For other HTTP adapters

`run_json_call` runs a JSON call on tokio without stalling the runtime and lets it finish when its caller goes away; `origin_allowed` is the `Origin` check above. `unilang_mcp`'s Streamable HTTP transport uses both.

## Features

| Feature | Gives |
|---------|-------|
| `enabled` (default) | everything above; axum and tokio |

It needs Rust 1.88 or newer: the workspace's `rust-version`, which unilang's own dependencies set.
