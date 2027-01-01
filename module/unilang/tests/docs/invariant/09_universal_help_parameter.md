# Invariant Spec: Universal Help Parameter

### Scope

- **Purpose:** Verify the property defined in `docs/invariant/009_universal_help_parameter.md`: every command accepts `help::1`, no routine ever receives `help`, and no command the semantic analyzer can resolve declares `help`
- **Responsibility:** Test cases confirming the parameter exists on commands from every origin, stays out of routines, and can't be declared through any route into a `CommandRegistry`
- **In Scope:** Builder-made, static-converted, and framework-made commands; routine isolation; the static registry routes that skip the definition-site check; the exact reserved set
- **Out of Scope:** Value handling, precedence, and the `?`/`??` shorthands (covered by `feature/04_help_system.md` FT-25..FT-29); rejection messages per authoring path (FT-30, FT-31)

### IN-1: Commands from every origin answer `help::1`

- **Given:** Registries holding a builder-made `.greet` with auto help (so `.greet.help` is generated), the global `.help` that `CommandRegistry::new()` registers, and, with `static_registry` enabled, a `.convert` converted from a `StaticCommandDefinition` with `CommandDefinition::from`; the routines of `.greet` and `.convert` record that they ran
- **When:** `help::1` is sent to each of `.greet`, `.convert`, `.greet.help`, and `.help`
- **Then:** `.greet` and `.convert` render the page their `.help` companion renders; `.greet.help` and `.help` render the page about themselves that `HelpGenerator::command()` gives for their own name, which differs from their routines' output; neither recording routine runs

### IN-2: Routines never observe `help`

- **Given:** `.greet` with an optional String parameter `name`, whose routine records the argument names it receives
- **When:** `.greet name::x`, `.greet name::x help::0`, and `.greet name::x help::false` are run
- **Then:** All three runs record exactly `[ "name" ]`; `help` never appears in a routine's arguments

### IN-3: Static registry routes are checked before the analyzer sees them

- **Given:** `.bad`, declaring an argument named `help`, and `.good`, declaring nothing reserved; and `.smuggled`, a static command whose `help` argument is a `StaticArgumentDefinition` struct literal, which nothing checked
- **When:** `.bad` and `.good` are registered with `StaticCommandRegistry::register()` and that registry is converted with `CommandRegistry::try_from`; a static registry holding `.smuggled` is passed to `Pipeline::from_static()`, which performs the same conversion
- **Then:** `register()` refuses `.bad`, saying `help` is reserved, and the converted registry resolves `.good` and doesn't contain `.bad`; `Pipeline::from_static()` fails, naming `.smuggled` and saying `help` is reserved. So the semantic analyzer can't resolve a command that declares `help`

### IN-4: The reserved set is exactly `help`

- **Given:** Command definitions whose single argument is named `help`, `helper`, `help_text`, or `topic` with alias `help`
- **When:** Each is checked by `validate_command_for_registration()` through `CommandRegistry::register_with_routine()`, and the same names are run through the build script's validation
- **Then:** Exactly the definitions using `help` as a name or alias are rejected, on both paths, with the same message; `helper` and `help_text` pass
