//!
//! `#[derive( CommandOutput )]` tests.
//!
//! Verifies the record schema the derive produces (field names, kinds, order,
//! optionality, `#[ output( sensitive ) ]`, doc comments as descriptions, nested records
//! described all the way down, self-containing records cut off at `Object`) and the JSON
//! it writes, including escaping, `null` for absent optional fields, nested records and
//! lists, and lists of derived records.
//!

use unilang::data::{ CommandOutput, FieldDefinition, Kind, OutputConformance, OutputSchema };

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

/// A login, with a secret.
#[ derive( unilang_meta::CommandOutput ) ]
struct Session
{
  user : String,
  /// Bearer token for the session.
  #[ output( sensitive ) ]
  token : String,
}

/// A directory tree: it contains itself.
#[ derive( unilang_meta::CommandOutput ) ]
struct Tree
{
  name : String,
  children : Vec< Tree >,
}

#[ test ]
fn derived_record_schema_lists_fields_in_order_with_docs_and_optionality()
{
  let expected = OutputSchema::new( Kind::Record( vec!
  [
    FieldDefinition::new( "path", Kind::String ).with_description( "Path relative to the root." ),
    FieldDefinition::new( "size", Kind::Integer ).with_description( "Size in bytes, unknown for special files." ).with_optional( true ),
    FieldDefinition::new( "type", Kind::String ),
  ]))
    .with_description( "A file in a listing." );
  assert_eq!( < Entry as CommandOutput >::output_schema(), expected );
}

#[ test ]
fn nested_records_and_lists_are_described_all_the_way_down()
{
  let schema = < Listing as CommandOutput >::output_schema();
  let entry = "Record(path:String,size?:Integer,type:String)";
  assert_eq!
  (
    schema.kind.to_string(),
    format!( "Record(root:String,entries:List({entry}),newest:{entry},ratio:Float,complete:Boolean)" ),
  );
  let Kind::Record( fields ) = &schema.kind else { unreachable!() };
  assert_eq!( fields[ 1 ].description, "The entries, in walk order." );
  let Kind::List( item, None ) = &fields[ 1 ].kind else { panic!( "entries must be a list" ) };
  let Kind::Record( entry_fields ) = item.as_ref() else { panic!( "entries must hold records" ) };
  assert_eq!( entry_fields[ 0 ].description, "Path relative to the root.", "a nested record keeps its field docs" );
}

#[ test ]
fn sensitive_attribute_marks_the_field()
{
  let schema = < Session as CommandOutput >::output_schema();
  let Kind::Record( fields ) = &schema.kind else { panic!( "expected a record, got {}", schema.kind ) };
  assert!( !fields[ 0 ].sensitive );
  assert!( fields[ 1 ].sensitive );
  assert_eq!( fields[ 1 ].description, "Bearer token for the session." );
}

#[ test ]
fn a_self_containing_record_is_cut_off_at_object()
{
  let schema = < Tree as CommandOutput >::output_schema();
  assert_eq!( schema.kind.to_string(), "Record(name:String,children:List(Object))" );
  assert!( schema.kind.output_kind_error().is_none(), "the top level names its fields, so the schema is well formed" );

  let tree = Tree { name : "root".to_string(), children : vec![ Tree { name : "leaf".to_string(), children : vec![] } ] };
  let output = tree.into_output();
  assert_eq!( output.content, r#"{"name":"root","children":[{"name":"leaf","children":[]}]}"# );
  assert_eq!( schema.check_output( &output ), Ok( () ) );
  assert_eq!( < Tree as CommandOutput >::output_schema(), schema, "describing a tree leaves no state behind" );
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
  assert_eq!( schema.kind, Kind::List( Box::new( < Entry as CommandOutput >::output_schema().kind ), None ) );

  let output = vec![ Entry { path : "a".to_string(), size : Some( 2 ), r#type : "file" } ].into_output();
  assert_eq!( ( output.content.as_str(), output.format.as_str() ), ( r#"[{"path":"a","size":2,"type":"file"}]"#, "json" ) );
  assert_eq!( schema.check_output( &output ), Ok( () ) );
}
