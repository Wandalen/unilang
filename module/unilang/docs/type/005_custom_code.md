# Type: Custom Code

### Scope

- **Purpose:** Let integrators report domain-specific error codes that can never be mistaken for a built-in code
- **Responsibility:** Documents the CustomCode validated newtype, its namespaced form, and why its code space is disjoint from the built-in one
- **In Scope:** Validation rules (namespace, name, reserved namespace), construction API, text form, serde
- **Out of Scope:** The built-in code catalog and when each is produced (see api/002), declaring a command's errors (see api/002 § Error Handling)

### Definition

`CustomCode` is a newtype wrapper around `String` holding a namespaced code: `namespace.NAME`, for example `billing.CARD_DECLINED` or `storage.v2.EtagMismatch`. `ErrorCode::Custom( CustomCode )` carries it.

The namespace is everything before the last `.`; the name is everything after it. No built-in code contains a `.`, so a custom code can never be spelled like one, and printing any code then parsing the text gives back the code it came from.

### Validation

| Rule | Check | Error reason |
|------|-------|--------------|
| Has a namespace | the code contains a `.` | `a custom code needs a namespace, e.g. 'myapp.CODE'` |
| Namespace isn't reserved | the first segment isn't `unilang` | `the 'unilang' namespace is reserved for the framework's own codes` |
| Namespace segments | each `.`-separated segment matches `[a-z][a-z0-9_]*` | `namespace segment '…' must start with a lowercase letter …` |
| Name | matches `[A-Za-z][A-Za-z0-9_]*` | `name '…' must start with a letter …` |

A failed check returns `CustomCodeError { code, reason }`, whose `Display` is `invalid error code '<code>': <reason>`.

### Construction

- `CustomCode::new( impl Into< String > ) -> Result< Self, CustomCodeError >` — fallible constructor
- `ErrorCode::custom( impl Into< String > ) -> Result< ErrorCode, CustomCodeError >` — the same check, wrapped in `ErrorCode::Custom`
- `"text".parse::< ErrorCode >()` — a built-in code's text gives that variant; any other text must be a valid custom code
- Serde — `ErrorCode` serializes as its text and validates on deserialization, so a manifest's `error_schema` can't declare an invalid code

### Accessors

- `as_str()` — the whole code; `namespace()` — the part before the last `.`; `name()` — the part after it

### APIs

| File | Relationship |
|------|--------------|
| [002_error_codes.md](../api/002_error_codes.md) | Built-in code catalog this type's code space is disjoint from |

### Sources

| File | Relationship |
|------|--------------|
| `module/unilang_types/src/error_code.rs` | CustomCode, CustomCodeError and ErrorCode |

### Tests

| File | Relationship |
|------|--------------|
| `tests/api/error_codes.rs` | Round trip of every code, built-in spellings rejected as custom codes, each validation rule |
| `tests/data/error_schema.rs` | Invalid codes rejected in a manifest's `error_schema` |
