# Changelog
* [Unreleased | 2026-12-31] fix(parser)!: `parse_from_argv`'s multiword absorption also stops at a standalone `?` argv element, which becomes its own unquoted positional, as `??` does. unilang reads it as shorthand for `help::1`, so `app .cmd a::1 ?` renders help instead of binding `a` to `"1 ?"`. A shell-quoted `'"?"'` still absorbs, and an element that only contains `?` is untouched.
* [0.40.0 | 2026-08-20] fix(parser): `parse_from_argv`'s multiword absorption never swallows a standalone `??` argv element — it always breaks absorption and becomes its own unquoted positional (the help token), matching the string path (`app .cmd a::1 ??` now renders help instead of failing coercion). `?` fragments and `??x` near-misses still absorb.
* [0.40.0 | 2026-08-20] feat(parser)!: Replace the `?` help operator with the `??` help token. `?` and `??` now classify as ordinary value-capable tokens; `GenericInstruction.help_requested` is removed and each `Argument` gains `was_quoted` (for merged values: true when any merged part was quoted). Bare `??` lands in the command path slot (`["??"]`); argv reconstruction never re-quotes `?`/`??`. Semantic layers detect help via an unquoted `??` argument; a quoted `"??"` stays a literal value.
* [2025-07-26] fix(parser): Reject unrecognized tokens (e.g., `!`) in argument lists.
* [2025-07-26] feat(parser): Add support for kebab-case in argument names as per spec.

* [Increment 1 | 2025-07-05 10:34 UTC] Added failing test for incorrect command path parsing.
* [Increment 2 | 2025-07-05 10:58 UTC] Correctly parse command paths instead of treating them as arguments.
*   Investigated and documented the correct usage of `strs_tools::string::split::SplitOptionsFormer` with dynamic delimiters to resolve lifetime issues.
* [Increment 1 | 2025-07-06 06:42 UTC] Investigated `strs_tools` API issues and proposed switching to `regex` for string splitting.
- **Increment 1:** Refactored the parser engine to use official, unified data structures, establishing a consistent foundation.
* [2025-07-20 13:54 UTC] Refactor: Parser now uses `strs_tools` for robust tokenization and unescaping.
* [2025-07-20 13:55 UTC] Chore: Analyzed test coverage and created a detailed Test Matrix for spec adherence.
* [2025-07-20 13:58 UTC] Test: Implemented comprehensive spec adherence test suite and fixed uncovered bugs.
*   [2025-07-20 14:46 UTC] Reverted `parser_engine.rs` to a monolithic function and fixed the "Empty instruction" error for input ".".
* [Increment 1.2 | 2025-07-26 05:57:37 UTC] Fixed `unilang_parser::tests::path_parsing_test::test_parse_path_with_dots` by removing `.` from the delimiters in `strs_tools::split` configuration in `module/move/unilang_parser/src/parser_engine.rs`.
* [Increment 2 | 2025-07-26 05:58:17 UTC] Correctly parsed paths with dots by modifying `strs_tools::split` configuration in `module/move/unilang_parser/src/parser_engine.rs`. Confirmed fix with `unilang_parser` and `unilang` integration tests.