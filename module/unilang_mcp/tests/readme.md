# unilang_mcp Test Suite

Integration tests through the public API, against one registry of commands covering every effect, output shape and exposure (`inc/`). Tool schemas are checked against the draft 2020-12 meta-schema, and results against the schemas their tools advertise.

## File Responsibility Table

| File | Responsibility |
|------|---------------|
| `inc/` | Shared command registry and JSON-RPC message builders |
| `tools_test.rs` | `tools/list`: which commands are tools, their schemas and annotations |
| `calls_test.rs` | `tools/call`: results, tool errors, protocol errors, the context hook |
| `protocol_test.rs` | Initialization, ping, notifications, malformed and unknown requests |
| `stdio_test.rs` | stdio transport: lines, concurrent calls, cancellation, end of input |
| `http_test.rs` | Streamable HTTP transport: statuses, origin and version checks, calls, hang-ups |
