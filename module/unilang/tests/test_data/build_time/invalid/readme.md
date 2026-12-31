# Invalid Build-Time Fixtures

YAML test fixture files with intentionally invalid command definitions, used to verify that the build-time validator correctly rejects malformed input.

## Files

| File | Responsibility |
|------|----------------|
| `empty_name.yaml` | Command with empty name; must fail validation |
| `empty_version.yaml` | Command with empty version; must fail validation |
| `help_alias.yaml` | Argument aliased `help`; must fail the build |
| `help_parameter.yaml` | Argument named `help`; must fail the build |
| `missing_dot_prefix.yaml` | Command name missing leading dot; must fail validation |
| `missing_output_schema.yaml` | Command without `output_schema`; must fail the build |
| `record_without_fields.yaml` | `Object` output schema without fields; must fail the build |
| `unknown_output_field_kind.yaml` | Output field kind `Strng`; must fail the build |
| `unknown_output_kind.yaml` | Output kind `Strng`; must fail the build |
