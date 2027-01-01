//! `SchemaEncoding`: the public primitives a fingerprint is built from.
//!
//! `Kind`, `OutputSchema` and `ErrorSchema` fingerprint themselves through `SchemaEncoding`, and
//! unilang's `CommandDefinition::schema_fingerprint` appends its arguments with the same
//! primitives. These tests pin that agreement and the primitives' own guarantees; the
//! fingerprint values themselves are pinned in unilang's `tests/data/schema_fingerprint.rs`.
//!
//! ## If a test here fails
//!
//! - An agreement test: a `fingerprint()` in `src/schema_fingerprint.rs` stopped starting its
//!   encoding with its type's name, or stopped using the matching `SchemaEncoding` method, so
//!   a schema built from parts no longer fingerprints like the part on its own.
//! - `set_ignores_order` or `text_is_length_prefixed`: the encoding lost a property every
//!   fingerprint relies on to tell different schemas apart.

use unilang_types::{ ErrorCode, ErrorDefinition, ErrorSchema, Kind, OutputSchema, SchemaEncoding };

fn record() -> Kind
{
  "Record(id:Integer,name?:String)".parse().unwrap()
}

/// `Kind::fingerprint` is the `"Kind"` encoding of the kind.
#[ test ]
fn kind_fingerprint_is_its_encoding()
{
  let mut encoding = SchemaEncoding::new( "Kind" );
  encoding.kind( &record() );
  assert_eq!( encoding.fingerprint(), record().fingerprint() );
}

/// `OutputSchema::fingerprint` is the `"OutputSchema"` encoding of the schema.
#[ test ]
fn output_schema_fingerprint_is_its_encoding()
{
  let schema = OutputSchema::new( record() ).with_sensitive( true );
  let mut encoding = SchemaEncoding::new( "OutputSchema" );
  encoding.output_schema( &schema );
  assert_eq!( encoding.fingerprint(), schema.fingerprint() );
}

/// `ErrorSchema::fingerprint` is the `"ErrorSchema"` encoding of the schema.
#[ test ]
fn error_schema_fingerprint_is_its_encoding()
{
  let code = ErrorCode::custom( "queue.BUSY" ).unwrap();
  let schema = ErrorSchema::new( vec![ ErrorDefinition::new( code, "" ).with_details( Kind::Integer ) ] ).unwrap();
  let mut encoding = SchemaEncoding::new( "ErrorSchema" );
  encoding.error_schema( &schema );
  assert_eq!( encoding.fingerprint(), schema.fingerprint() );
}

/// The domain name separates encodings of the same content.
#[ test ]
fn domain_separates_fingerprints()
{
  let encode = | domain : &str |
  {
    let mut encoding = SchemaEncoding::new( domain );
    encoding.kind( &Kind::String );
    encoding.fingerprint()
  };
  assert_ne!( encode( "Kind" ), encode( "OutputSchema" ) );
  assert_eq!( encode( "Kind" ), Kind::String.fingerprint() );
}

/// `set` encodes its parts so their order doesn't count, but their number and content do.
#[ test ]
fn set_ignores_order()
{
  let encode = | parts : &[ &str ] |
  {
    let mut encoding = SchemaEncoding::new( "Set" );
    encoding.set( parts.iter(), | encoding, part | encoding.text( part ) );
    encoding.fingerprint()
  };
  assert_eq!( encode( &[ "a", "b", "c" ] ), encode( &[ "c", "a", "b" ] ) );
  assert_ne!( encode( &[ "a", "b" ] ), encode( &[ "a", "b", "b" ] ) );
  assert_ne!( encode( &[ "a", "b" ] ), encode( &[ "a", "c" ] ) );
}

/// `text` is length-prefixed, so moving a boundary between two texts changes the encoding.
#[ test ]
fn text_is_length_prefixed()
{
  let encode = | first : &str, second : &str |
  {
    let mut encoding = SchemaEncoding::new( "Text" );
    encoding.text( first );
    encoding.text( second );
    encoding.fingerprint()
  };
  assert_ne!( encode( "ab", "c" ), encode( "a", "bc" ) );
  assert_eq!( encode( "ab", "c" ), encode( "ab", "c" ) );
}

/// `count` and `flag` are part of the encoding: changing either changes the fingerprint.
#[ test ]
fn count_and_flag_are_encoded()
{
  let encode = | count : usize, flag : bool |
  {
    let mut encoding = SchemaEncoding::new( "Parts" );
    encoding.count( count );
    encoding.flag( flag );
    encoding.fingerprint()
  };
  assert_ne!( encode( 1, true ), encode( 2, true ) );
  assert_ne!( encode( 1, true ), encode( 1, false ) );
}
