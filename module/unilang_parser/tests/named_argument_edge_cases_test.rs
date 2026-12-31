//! Tests for coordinate and named argument parsing edge cases
//!
//! Includes values that themselves contain parser-significant characters — `::`, a bare
//! `:`, `/`, brackets, commas, `=`, inner quotes. None of these may split a value, because
//! only whitespace ends value context (`merge_value_context_tokens`) and `name::value`
//! splits at the *first* `::` only. Each case is exercised through both entry points,
//! `parse_from_argv` (shell-split tokens) and `parse_repl_input` (one raw string), since
//! they reach the shared value-merging logic by different tokenization routes.

use unilang_parser::*;

/// Returns the single argument bound to `name`, failing loudly if it is absent or repeated.
fn single_named< 'a >( instruction : &'a GenericInstruction, name : &str ) -> &'a Argument
{
  let values = instruction
  .named_arguments
  .get( name )
  .unwrap_or_else( || panic!( "named argument `{name}` missing; got: {:?}", instruction.named_arguments ) );
  assert_eq!( values.len(), 1, "expected exactly one value for `{name}`, got: {values:?}" );
  &values[ 0 ]
}

fn parse_argv( tokens : &[ &str ] ) -> GenericInstruction
{
  let argv : Vec< String > = tokens.iter().map( | t | ( *t ).to_string() ).collect();
  Parser::new( UnilangParserOptions::default() )
  .parse_from_argv( &argv )
  .unwrap_or_else( | e | panic!( "argv {tokens:?} must parse, got: {e:?}" ) )
}

fn parse_repl( input : &str ) -> GenericInstruction
{
  Parser::new( UnilangParserOptions::default() )
  .parse_repl_input( input )
  .unwrap_or_else( | e | panic!( "REPL input {input:?} must parse, got: {e:?}" ) )
}

#[ test ]
fn test_coordinate_with_comma_parsing()
{
  let parser = Parser::new( UnilangParserOptions::default() );
  let input = ".region.buy_castle coord::1,1";
  let result = parser.parse_repl_input( input );

  assert!( result.is_ok(), "Failed to parse coordinate input: {:?}", result.err() );
  let instruction = result.unwrap();

  assert_eq!( instruction.command_path_slices, vec![ "region", "buy_castle" ] );
  assert_eq!( instruction.named_arguments.len(), 1 );
  assert!( instruction.named_arguments.contains_key( "coord" ) );
  assert_eq!( instruction.named_arguments[ "coord" ][ 0 ].value, "1,1" );
}

#[ test ]
fn test_named_arg_with_and_without_spaces()
{
  let parser = Parser::new( UnilangParserOptions::default() );

  // Test with spaces around operator
  let input_with_spaces = "cmd coord :: value";
  let result = parser.parse_repl_input( input_with_spaces );
  assert!( result.is_ok(), "Failed to parse spaced named arg: {:?}", result.err() );
  let instruction = result.unwrap();
  assert_eq!( instruction.command_path_slices, vec![ "cmd" ] );
  assert_eq!( instruction.named_arguments[ "coord" ][ 0 ].value, "value" );

  // Test without spaces around operator
  let input_no_spaces = "cmd a::b";
  let result = parser.parse_repl_input( input_no_spaces );
  assert!( result.is_ok(), "Failed to parse unspaced named arg: {:?}", result.err() );
  let instruction = result.unwrap();
  assert_eq!( instruction.command_path_slices, vec![ "cmd" ] );
  assert_eq!( instruction.named_arguments[ "a" ][ 0 ].value, "b" );
}

/// A URI value keeps its scheme separator and path slashes intact — `://` is not `::`,
/// and `/` is not a delimiter, so nothing after `target::` may be split off.
#[ test ]
fn test_uri_value_with_scheme_and_slashes_argv()
{
  let instruction = parse_argv( &[ ".cmd", "target::cht://rm/mch/ws-01/tasks" ] );
  let target = single_named( &instruction, "target" );
  assert_eq!( target.value, "cht://rm/mch/ws-01/tasks" );
  assert!( !target.was_quoted );
}

#[ test ]
fn test_uri_value_with_scheme_and_slashes_repl()
{
  let instruction = parse_repl( ".cmd target::cht://rm/mch/ws-01/tasks" );
  let target = single_named( &instruction, "target" );
  assert_eq!( target.value, "cht://rm/mch/ws-01/tasks" );
  assert!( !target.was_quoted );
}

/// A value containing its own `::` needs no quoting: the name/value split happens at the
/// first `::` only, and once in value context a second `::` is plain text.
#[ test ]
fn test_value_with_internal_double_colon_unquoted_argv()
{
  let instruction = parse_argv( &[ ".cmd", "expr::foo::bar" ] );
  let expr = single_named( &instruction, "expr" );
  assert_eq!( expr.value, "foo::bar" );
  assert!( !expr.was_quoted );
  assert!( !instruction.named_arguments.contains_key( "foo" ), "`foo` must not become an argument name" );
}

#[ test ]
fn test_value_with_internal_double_colon_unquoted_repl()
{
  let instruction = parse_repl( ".cmd expr::foo::bar" );
  let expr = single_named( &instruction, "expr" );
  assert_eq!( expr.value, "foo::bar" );
  assert!( !expr.was_quoted );
  assert!( !instruction.named_arguments.contains_key( "foo" ), "`foo` must not become an argument name" );
}

/// Quoting the same value is equivalent apart from `was_quoted`.
#[ test ]
fn test_value_with_internal_double_colon_quoted_repl()
{
  let instruction = parse_repl( r#".cmd expr::"foo::bar""# );
  let expr = single_named( &instruction, "expr" );
  assert_eq!( expr.value, "foo::bar" );
  assert!( expr.was_quoted );
}

/// A bracketed, JSON-like array value survives byte-for-byte: `[ ] , =` and the inner
/// quotes are not delimiters, so the whole expression stays one value.
#[ test ]
fn test_bracketed_array_value_argv()
{
  let instruction = parse_argv( &[ ".cmd", r#"tags::["project=hub","env=prod"]"# ] );
  let tags = single_named( &instruction, "tags" );
  assert_eq!( tags.value, r#"["project=hub","env=prod"]"# );
  assert!( !tags.was_quoted );
}

#[ test ]
fn test_bracketed_array_value_repl()
{
  let instruction = parse_repl( r#".cmd tags::["project=hub","env=prod"]"# );
  let tags = single_named( &instruction, "tags" );
  assert_eq!( tags.value, r#"["project=hub","env=prod"]"# );
  assert!( !tags.was_quoted );
}

/// A drive-letter colon is harmless: a lone `:` is never a configured delimiter, so
/// `path::C:/...` is not mistaken for a second name/value split. The backslash form via
/// argv is covered by `argv_multiword_bug_test.rs::test_argv_windows_path`.
#[ test ]
fn test_windows_forward_slash_path_argv()
{
  let instruction = parse_argv( &[ ".cmd", "path::C:/Users/kos/file.yml" ] );
  assert_eq!( single_named( &instruction, "path" ).value, "C:/Users/kos/file.yml" );
}

#[ test ]
fn test_windows_forward_slash_path_repl()
{
  let instruction = parse_repl( ".cmd path::C:/Users/kos/file.yml" );
  assert_eq!( single_named( &instruction, "path" ).value, "C:/Users/kos/file.yml" );
}

#[ test ]
fn test_windows_backslash_path_repl()
{
  let instruction = parse_repl( r".cmd path::C:\Users\kos\file.yml" );
  assert_eq!( single_named( &instruction, "path" ).value, r"C:\Users\kos\file.yml" );
}