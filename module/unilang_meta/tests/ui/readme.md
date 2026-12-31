# unilang_meta — Trybuild UI Test Fixtures

Each `.rs` file is a mini-program compiled by `trybuild` to verify the
`#[unilang_meta::command]` and `#[derive( CommandOutput )]` proc-macro behaviour.  `.stderr` files are
auto-generated snapshots of expected compiler error output.

## Responsibility Table

| File | Type | What is tested |
|------|------|----------------|
| 01_basic_command_compiles.rs | pass | Basic attribute parsing, zero-param function |
| 02_argument_inference_compiles.rs | pass | String/bool/Option<i64> type mapping |
| 03_wrapper_generation_compiles.rs | pass | Wrapper fn signature and missing-arg error path |
| 04_generates_full_definition.rs | pass | Full pipeline: namespace, description, arguments |
| 05_missing_name_fails.rs | compile_fail | Missing required `name` attribute |
| 05_missing_name_fails.stderr | snapshot | Expected error for T05 |
| 06_unsupported_type_fails.rs | compile_fail | `Vec<String>` param rejects with error |
| 06_unsupported_type_fails.stderr | snapshot | Expected error for T06 |
| 07_integer_and_path_types.rs | pass | i32/u64/u32/usize/isize → Kind::Integer; PathBuf → Kind::Path |
| 08_optional_type_variants.rs | pass | Option<String/bool/PathBuf>: optional=true, runtime extraction |
| 09_defaults_and_namespace.rs | pass | description defaults to name; namespace defaults to "" |
| 10_multiple_commands.rs | pass | Two macros in same file; non-colliding identifiers |
| 11_wrong_value_type_returns_err.rs | pass | Wrong Value variant → Err (not panic) for required arg |
| 12_unknown_attribute_fails.rs | compile_fail | Unknown attribute key `bogus` produces error |
| 12_unknown_attribute_fails.stderr | snapshot | Expected error for T12 |
| 13_applied_to_struct_fails.rs | compile_fail | Macro applied to struct produces error |
| 13_applied_to_struct_fails.stderr | snapshot | Expected error for T13 |
| 14_option_unsupported_inner_fails.rs | compile_fail | Option<Vec<String>> unsupported inner type |
| 14_option_unsupported_inner_fails.stderr | snapshot | Expected error for T14 |
| 15_reference_param_fails.rs | compile_fail | `&str` reference param produces error |
| 15_reference_param_fails.stderr | snapshot | Expected error for T15 |
| 16_hint_value_stored.rs | pass | hint attr value accessible via def.hint() |
| 17_optional_wrong_type_is_none.rs | pass | Optional + wrong Value type → None, Ok (not Err) |
| 18_integer_bool_pathbuf_runtime.rs | pass | Runtime extraction: i32/usize/bool/PathBuf via wrapper |
| 19_f64_param_fails.rs | compile_fail | f64 param produces error |
| 19_f64_param_fails.stderr | snapshot | Expected error for T19 |
| 20_i8_param_fails.rs | compile_fail | i8 param produces error |
| 20_i8_param_fails.stderr | snapshot | Expected error for T20 |
| 21_tuple_param_fails.rs | compile_fail | Tuple param produces error |
| 21_tuple_param_fails.stderr | snapshot | Expected error for T21 |
| 22_register_fn_idempotent.rs | pass | Register fn returns same pointer on repeated calls |
| 23_no_return_type_fails.rs | compile_fail | Command without a return type produces error |
| 23_no_return_type_fails.stderr | snapshot | Expected error for T23 |
| 24_return_type_without_command_output_fails.rs | compile_fail | Return type without a `CommandOutput` impl produces error |
| 24_return_type_without_command_output_fails.stderr | snapshot | Expected error for T24 |
| 25_impl_trait_return_fails.rs | compile_fail | `impl Trait` return type produces error |
| 25_impl_trait_return_fails.stderr | snapshot | Expected error for T25 |
| 26_derive_on_enum_fails.rs | compile_fail | `#[derive( CommandOutput )]` on an enum produces error |
| 26_derive_on_enum_fails.stderr | snapshot | Expected error for T26 |
| 27_derive_on_tuple_struct_fails.rs | compile_fail | `#[derive( CommandOutput )]` on a tuple struct produces error |
| 27_derive_on_tuple_struct_fails.stderr | snapshot | Expected error for T27 |
| 28_derive_on_generic_struct_fails.rs | compile_fail | `#[derive( CommandOutput )]` on a generic struct produces error |
| 28_derive_on_generic_struct_fails.stderr | snapshot | Expected error for T28 |
| 29_derive_on_empty_struct_fails.rs | compile_fail | `#[derive( CommandOutput )]` on a fieldless struct produces error |
| 29_derive_on_empty_struct_fails.stderr | snapshot | Expected error for T29 |
| 30_derive_field_without_output_value_fails.rs | compile_fail | Field type without an `OutputValue` impl produces error |
| 30_derive_field_without_output_value_fails.stderr | snapshot | Expected error for T30 |
| 31_help_param_fails.rs | compile_fail | Parameter named `help` produces error |
| 31_help_param_fails.stderr | snapshot | Expected error for T31 |
| 32_derive_unknown_output_option_fails.rs | compile_fail | Unknown `#[ output( ... ) ]` option produces error |
| 32_derive_unknown_output_option_fails.stderr | snapshot | Expected error for T32 |
