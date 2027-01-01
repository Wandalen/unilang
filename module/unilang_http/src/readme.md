# src

| File | Responsibility |
|------|----------------|
| `lib.rs` | Crate root: feature gates and public exports |
| `api.rs` | `HttpApi`: serving commands, building contexts and responses |
| `route.rs` | A command's path from its name, method from its effect |
| `arguments.rs` | Query string or JSON body as call arguments |
| `status.rs` | Default HTTP status of each error code |
| `runtime.rs` | Running a JSON call on tokio, for any adapter |
| `origin.rs` | `Origin` check for browser requests, for any adapter |
