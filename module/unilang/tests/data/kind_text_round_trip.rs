//!
//! # `Kind` Text Round-Trip Tests
//!
//! ## What This Tests
//!
//! That `Kind`'s text form round-trips: every composite form, nested, with explicit, skipped
//! and escaped slots, is written by `Display` as exactly the text `FromStr` reads it from;
//! `Serialize` writes that same text, so a kind serialized to JSON or YAML deserializes back
//! unchanged; and text outside the grammar fails naming the problem
//! (`docs/invariant/007_kind_description_language.md`).
//!
//! ## Why This Matters
//!
//! Manifests, help output, generated code and schema export all carry kinds as text. When the
//! reader and the writer disagree, a valid kind turns into a different kind, or into an
//! error, the moment it's written out and read back.
//!
//! ## Failure Interpretation
//!
//! - `nested_composites_and_delimiter_slots_round_trip` fails: the reader (`KindReader` in
//!   `src/data/kind.rs`) and `Display` disagree on a form; the message shows the kind and
//!   both texts.
//! - `json_carries_the_text_form` or `yaml_carries_the_text_form` fails: `Kind`'s
//!   `Serialize` no longer writes `Display`'s text, or `Deserialize` no longer reads it.
//! - `malformed_text_is_rejected_naming_the_problem` fails: the reader started accepting text
//!   outside the grammar, or its message changed.

use core::str::FromStr;
use unilang::data::Kind;

/// Texts in the form `Display` writes: every composite, nested, with explicit, skipped and
/// escaped slots.
const CANONICAL : &[ &str ] =
&[
  "Map(String,Integer,,:)",
  "Map(String,Integer,;,:)",
  "Map(String,Integer,;)",
  "List(Enum(a,b))",
  "List(Integer,;)",
  "List(Integer,\\,)",
  "List(List(String,|),;)",
  "Map(String,List(Integer,;),|,:)",
  "Enum(a\\,b,c\\(d\\),e\\\\f)",
  "Enum(\\ padded\\ )",
  "Nullable(Union(Integer,Record(id:String)))",
  "Union(Integer,String,Nullable(Bytes))",
  "Record(host:String,port?:Integer,tags?:List(Enum(a,b)),meta:Map(String,JsonString))",
  "Record(a\\:b:String,c\\?:Integer)",
  "List(Record(id:Integer,owner?:Nullable(Record(login:String))),;)",
];

/// Reads `text`, panicking with the reader's message when it can't.
fn read( text : &str ) -> Kind
{
  Kind::from_str( text ).unwrap_or_else( | error | panic!( "'{text}' must parse: {error}" ) )
}

/// Every form `Display` writes parses back to the kind it came from.
///
/// ## Root Cause
///
/// The reader split the parenthesized text on every comma and dropped empty pieces, so
/// `List(Enum(a,b))` was cut inside the `Enum` and `Map(String,Integer,,:)` lost its empty
/// entry-delimiter slot; and `Map`'s `Display` wrote its delimiters after the closing
/// parenthesis.
///
/// ## Why Not Caught
///
/// The one `Display` → `FromStr` test round-tripped a single-level `Enum`; no test fed back a
/// nested composite, an explicit map delimiter or a skipped slot.
///
/// ## Fix Applied
///
/// `KindReader` in `src/data/kind.rs` reads the text by recursive descent, keeping slot
/// positions and taking `\` escapes; `Display` writes every slot inside the parentheses and
/// escapes whatever the reader would otherwise take as syntax.
///
/// ## Prevention
///
/// This test writes back every composite form, nested, with explicit, skipped and escaped
/// slots, and requires the exact text it was read from.
///
/// ## Pitfall
///
/// A reader and its writer are one contract: test them as a pair on composite input, never
/// each against hand-written single-level strings.
// test_kind: bug_reproducer(BUG-139)
#[ test ]
fn nested_composites_and_delimiter_slots_round_trip()
{
  // The report's three cases, read as what they mean and written back inside the parentheses
  assert_eq!( read( "Map(String,Integer,,:)" ), Kind::Map( Box::new( Kind::String ), Box::new( Kind::Integer ), None, Some( ':' ) ) );
  assert_eq!( read( "List(Enum(a,b))" ), Kind::List( Box::new( Kind::Enum( vec![ "a".into(), "b".into() ] ) ), None ) );
  assert_eq!( Kind::Map( Box::new( Kind::String ), Box::new( Kind::Integer ), Some( ';' ), Some( ':' ) ).to_string(), "Map(String,Integer,;,:)" );

  for text in CANONICAL
  {
    let kind = read( text );
    assert_eq!( kind.to_string(), *text, "{kind:?} must be written as the text it was read from" );
  }
}

/// Whitespace around slots is ignored; an escaped space is part of its slot.
#[ test ]
fn whitespace_around_slots_is_ignored()
{
  assert_eq!( read( " List( Integer , ; ) " ), read( "List(Integer,;)" ) );
  assert_eq!( read( "Record( id : String , note ? : Integer )" ), read( "Record(id:String,note?:Integer)" ) );
  assert_eq!( read( "Enum( a , b )" ), Kind::Enum( vec![ "a".into(), "b".into() ] ) );
  assert_eq!( read( "Enum(\\ padded\\ )" ), Kind::Enum( vec![ " padded ".into() ] ) );
}

/// `Serialize` writes the text form, so a kind serialized to JSON reads back unchanged.
#[ cfg( feature = "json_parser" ) ]
#[ test ]
fn json_carries_the_text_form()
{
  for text in CANONICAL
  {
    let kind = read( text );
    assert_eq!( serde_json::to_value( &kind ).unwrap(), serde_json::Value::String( ( *text ).to_string() ) );
    let json = serde_json::to_string( &kind ).unwrap();
    assert_eq!( serde_json::from_str::< Kind >( &json ).unwrap(), kind, "'{text}' must survive JSON as {json}" );
  }
}

/// The same through YAML, whose quoting differs from JSON's.
#[ cfg( feature = "yaml_parser" ) ]
#[ test ]
fn yaml_carries_the_text_form()
{
  for text in CANONICAL
  {
    let kind = read( text );
    let yaml = serde_yaml_ng::to_string( &kind ).unwrap();
    assert_eq!( serde_yaml_ng::from_str::< Kind >( &yaml ).unwrap(), kind, "'{text}' must survive YAML as {yaml}" );
  }
}

/// Text outside the grammar fails with a message naming the problem and the text.
#[ test ]
fn malformed_text_is_rejected_naming_the_problem()
{
  let cases =
  [
    ( "Strng", "Unknown kind: Strng" ),
    ( "Enum", "Enum needs parameters: Enum(...)" ),
    ( "List(Integer", "expected ')', found the end of the text" ),
    ( "List(Integer))", "unexpected ')' after the kind" ),
    ( "Map(String)", "expected ',', found ')'" ),
    ( "Map(String,Integer,;,:,x)", "expected ')', found ','" ),
    ( "List(Integer,;;)", "a delimiter is one character, found ';;'" ),
    ( "Union(Integer)", "a Union needs at least two kinds" ),
    ( "Enum(a,,b)", "an Enum choice is empty" ),
    ( "Enum(a(b))", "an unescaped '(' can't appear in a name or a choice" ),
    ( "Record(:String)", "a Record field needs a name" ),
  ];
  for ( text, problem ) in cases
  {
    let message = Kind::from_str( text ).expect_err( &format!( "'{text}' must not parse" ) ).to_string();
    assert!( message.contains( problem ) && message.contains( text ), "'{text}': expected '{problem}', got: {message}" );
  }
}
