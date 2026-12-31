# Feature: `#[unilang::command]` Attribute Macro

### Scope

- **Purpose:** Define the behavioral contract for the attribute macro that reduces command registration boilerplate
- **Responsibility:** Macro inference rules, generated code contract, bridging signature specification
- **In Scope:** Parameter name/type inference, the reserved `help` parameter name, output schema from the return type, CommandDefinition generation, wrapper function signature
- **Out of Scope:** Tokenization internals, macro_tools usage strategy, build-time vs runtime registration

The `unilang_meta` crate must provide a `#[unilang::command]` procedural attribute macro that inspects an annotated Rust function, infers argument metadata from parameter names and types, and generates a `static CommandDefinition` plus a wrapper function bridging the interpreter's `fn(VerifiedCommand, ExecutionContext) -> Result<OutputData, ErrorData>` signature to the user's simpler parameter-by-name signature.

The command's output schema comes from the function's return type, which must implement `unilang::data::CommandOutput` (`unilang` FR-SCHEMA-6). The generated definition declares `< Ret as CommandOutput >::output_schema()`, and the wrapper converts the function's result with `CommandOutput::into_output()`, so the declaration and the output come from one impl and can't disagree. A function with no return type, a return type without a `CommandOutput` impl, or an `impl Trait` return type fails to compile. `#[derive( CommandOutput )]` ([002](002_command_output_derive.md)) implements the trait for record structs.

A function parameter named `help` fails to compile, with the error on that parameter. Every command already accepts `help::1`, which shows its help page, so `unilang` reserves the name (`unilang` invariant 009, FR-HELP-14), and the macro asks `unilang::data::is_reserved_parameter()` rather than spelling the name out itself.

### Cross-References

| Type | File | Responsibility |
|------|------|----------------|
| doc  | [invariant/001_macro_mandate.md](../invariant/001_macro_mandate.md) | macro_tools dependency constraint governing macro implementation |
| doc  | [feature/002_command_output_derive.md](002_command_output_derive.md) | Derive implementing `CommandOutput` for record return types |
| doc  | [unilang feature/006_web_api_modality.md](../../../unilang/docs/feature/006_web_api_modality.md) | FR-SCHEMA-6: the `CommandOutput` contract the return type must satisfy |
| doc  | [unilang invariant/009_universal_help_parameter.md](../../../unilang/docs/invariant/009_universal_help_parameter.md) | The reserved `help` parameter name the macro refuses |
