# Valid Build-Time Fixtures

Well-formed YAML fixture files used to verify that the build-time code generator produces correct static registry output.

## Files

| File | Responsibility |
|------|----------------|
| `complete_command.yaml` | Command with all fields populated; validates full-field generation |
| `every_argument_shape.yaml` | Every argument kind shape, rule form and typed default; round-trip fixture |
| `every_command_field.yaml` | Every optional command field set off its default; parity fixture |
| `help_like_names.yaml` | Arguments `helper`, `help_text`, alias `help_by`; only exact `help` is reserved |
| `record_list_output.yaml` | `List(Object)` output with an `Enum` field; validates exact kind generation |
| `with_aliases.yaml` | Command with alias definitions; validates alias array generation |
