//!
//! `#[derive( CommandOutput )]` tests.
//!
//! Verifies the record schema the derive produces (field names, kinds, order,
//! optionality, doc comments as descriptions) and the JSON it writes, including
//! escaping, `null` for absent optional fields, nested records and lists, and
//! lists of derived records.
//!

use unilang::data::{ CommandOutput, Kind, OutputFieldDefinition, OutputSchema };

/// A file in a listing.
#[ derive( unilang_meta::CommandOutput ) ]
struct Entry
{
  /// Path relative to the root.
  path : String,
  /// Size in bytes, unknown for special files.
  size : Option< u64 >,
  r#type : &'static str,
}

/// A directory with its entries.
#[ derive( unilang_meta::CommandOutput ) ]
struct Listing
{
  root : String,
  /// The entries, in walk order.
  entries : Vec< Entry >,
  newest : Entry,
  ratio : f64,
  complete : bool,
}

#[ test ]
fn derived_record_schema_lists_fields_in_order_with_docs_and_optionality()
{
  let expected = OutputSchema::new( Kind::Object )
    .with_description( "A file in a listing." )
    .with_fields( vec!
    [
      OutputFieldDefinition::new( "path", Kind::String ).with_description( "Path relative to the root." ),
      OutputFieldDefinition::new( "size", Kind::Integer ).with_description( "Size in bytes, unknown for special files." ).with_optional( true ),
      OutputFieldDefinition::new( "type", Kind::String ),
    ]);
  assert_eq!( < Entry as CommandOutput >::output_schema(), expected );
}

#[ test ]
fn nested_records_and_lists_are_described_one_level_deep()
{
  let schema = < Listing as CommandOutput >::output_schema();
  let fields : Vec< ( &str, String, bool ) > = schema.fields.iter()
    .map( | field | ( field.name.as_str(), field.kind.to_string(), field.optional ) )
    .collect();
  assert_eq!( fields, vec!
  [
    ( "root", "String".to_string(), false ),
    ( "entries", "List(Object)".to_string(), false ),
    ( "newest", "Object".to_string(), false ),
    ( "ratio", "Float".to_string(), false ),
    ( "complete", "Boolean".to_string(), false ),
  ]);
  assert_eq!( schema.fields[ 1 ].description, "The entries, in walk order." );
}

#[ test ]
fn derived_record_writes_escaped_json_with_null_for_absent_fields()
{
  let entry = Entry { path : "dir/\"odd\" name\n".to_string(), size : None, r#type : "file" };
  let output = entry.into_output();
  assert_eq!( output.format, "json" );
  assert_eq!( output.content, r#"{"path":"dir/\"odd\" name\n","size":null,"type":"file"}"# );
  assert_eq!( < Entry as CommandOutput >::output_schema().check_output( &output ), Ok( () ) );
}

#[ test ]
fn nested_record_output_matches_its_schema()
{
  let listing = Listing
  {
    root : "/srv".to_string(),
    entries : vec!
    [
      Entry { path : "a".to_string(), size : Some( 1 ), r#type : "file" },
      Entry { path : "b".to_string(), size : None, r#type : "dir" },
    ],
    newest : Entry { path : "a".to_string(), size : Some( 1 ), r#type : "file" },
    ratio : 0.5,
    complete : true,
  };
  let output = listing.into_output();
  assert_eq!
  (
    output.content,
    r#"{"root":"/srv","entries":[{"path":"a","size":1,"type":"file"},{"path":"b","size":null,"type":"dir"}],"newest":{"path":"a","size":1,"type":"file"},"ratio":0.5,"complete":true}"#
  );
  assert_eq!( < Listing as CommandOutput >::output_schema().check_output( &output ), Ok( () ) );
}

#[ test ]
fn list_of_derived_records_is_a_record_list()
{
  let schema = < Vec< Entry > as CommandOutput >::output_schema();
  assert_eq!( schema.kind, Kind::List( Box::new( Kind::Object ), None ) );
  assert_eq!( schema.fields, < Entry as CommandOutput >::output_schema().fields );

  let output = vec![ Entry { path : "a".to_string(), size : Some( 2 ), r#type : "file" } ].into_output();
  assert_eq!( ( output.content.as_str(), output.format.as_str() ), ( r#"[{"path":"a","size":2,"type":"file"}]"#, "json" ) );
  assert_eq!( schema.check_output( &output ), Ok( () ) );
}
