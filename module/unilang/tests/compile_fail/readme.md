# Compile-Fail Fixtures

Fixture files for trybuild compile-fail tests. Each file is a minimal Rust
program that must fail to compile. The trybuild test runner in
`../build/compile_fail_tests.rs` verifies each fixture fails with the expected
compiler error.

## Responsibility Table

| File | Responsibility |
|------|----------------|
| `t40_builder_missing_name.rs` | T40: builder without `.name()` call must not compile |
| `t50_private_field_name.rs` | T50: direct access to private `name` field must not compile |
| `t50b_private_field_description.rs` | T50b: direct access to private `description` field must not compile |
| `t60_builder_missing_output_schema.rs` | T60: builder without `.output_schema()` must not compile |
| `t61_static_literal_missing_output_schema.rs` | T61: static literal without `output_schema` must not compile |
| `t62_static_argument_named_help.rs` | T62: `const` argument named `help` must not compile |
| `t63_static_argument_alias_help.rs` | T63: `const` argument aliased `help` must not compile |
| `t64_routine_output_without_command_output.rs` | T64: typed routine returning no command output must not compile |
| `t65_error_code_match_without_wildcard.rs` | T65: `ErrorCode` match without a wildcard arm must not compile |
