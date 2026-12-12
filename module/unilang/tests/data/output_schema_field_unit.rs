//!
//! # `OutputSchema` / `OutputFieldDefinition` Unit Tests
//!
//! ## What This Tests
//!
//! Construction and builder-method behavior of `OutputSchema` and `OutputFieldDefinition`
//! in isolation, independent of `CommandDefinition` plumbing or static/dynamic conversion.
//!
//! ## Why This Matters
//!
//! `OutputSchema` is the one new authoring surface this feature introduces (a command's
//! declared result shape). These tests pin its builder API so later plumbing work can rely
//! on exact semantics: a bare scalar schema has empty `fields`/`description`, and each
//! `with_*` method sets exactly one thing without disturbing the rest.
//!
//! ## Failure Interpretation
//!
//! - Any failure here means the `OutputSchema`/`OutputFieldDefinition` builder API itself
//!   regressed — check `src/data/output_schema.rs` before looking anywhere else.

use unilang::data::{ Kind, OutputSchema, OutputFieldDefinition };

#[ test ]
fn new_schema_is_bare_scalar_by_default()
{
  let schema = OutputSchema::new( Kind::Integer );

  assert!( matches!( schema.kind, Kind::Integer ) );
  assert!( schema.fields.is_empty() );
  assert_eq!( schema.description, "" );
}

#[ test ]
fn with_description_sets_description_only()
{
  let schema = OutputSchema::new( Kind::String ).with_description( "the greeting text" );

  assert_eq!( schema.description, "the greeting text" );
  assert!( schema.fields.is_empty() );
}

#[ test ]
fn with_fields_makes_a_record_shaped_schema()
{
  let field = OutputFieldDefinition::new( "count", Kind::Integer );
  let schema = OutputSchema::new( Kind::Object ).with_fields( vec![ field ] );

  assert_eq!( schema.fields.len(), 1 );
  assert_eq!( schema.fields[ 0 ].name, "count" );
  assert!( matches!( schema.fields[ 0 ].kind, Kind::Integer ) );
}

#[ test ]
fn new_field_is_required_with_no_description_by_default()
{
  let field = OutputFieldDefinition::new( "id", Kind::String );

  assert_eq!( field.name, "id" );
  assert!( matches!( field.kind, Kind::String ) );
  assert_eq!( field.description, "" );
  assert!( !field.optional );
}

#[ test ]
fn field_with_optional_sets_optional_only()
{
  let field = OutputFieldDefinition::new( "nickname", Kind::String )
    .with_description( "an optional display name" )
    .with_optional( true );

  assert_eq!( field.description, "an optional display name" );
  assert!( field.optional );
}

#[ test ]
fn list_of_object_kind_with_fields_describes_each_items_shape()
{
  let fields = vec!
  [
    OutputFieldDefinition::new( "display_path", Kind::String ),
    OutputFieldDefinition::new( "conversations", Kind::Integer ),
  ];
  let schema = OutputSchema::new( Kind::List( Box::new( Kind::Object ), None ) ).with_fields( fields );

  assert!( matches!( schema.kind, Kind::List( ref item, None ) if **item == Kind::Object ) );
  assert_eq!( schema.fields.len(), 2 );
  assert_eq!( schema.fields[ 0 ].name, "display_path" );
  assert_eq!( schema.fields[ 1 ].name, "conversations" );
}

#[ test ]
fn schema_and_field_derive_clone_eq_debug()
{
  let schema_a = OutputSchema::new( Kind::Boolean ).with_description( "ok flag" );
  let schema_b = schema_a.clone();

  assert_eq!( schema_a, schema_b );
  assert!( format!( "{schema_a:?}" ).contains( "OutputSchema" ) );
}
