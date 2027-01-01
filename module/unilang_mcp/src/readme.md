# src

| File | Responsibility |
|------|----------------|
| `lib.rs` | Crate root: feature gates and public exports |
| `server.rs` | `McpServer`: initialization, tool listing, tool calls, context hook |
| `tool.rs` | A command as a tool: name, schemas, annotations, structured content |
| `jsonrpc.rs` | JSON-RPC 2.0 error codes and reply builders |
| `stdio.rs` | Line-delimited transport over a reader and a writer |
| `http.rs` | Streamable HTTP transport as an axum router |
