//! T27: `#[derive( CommandOutput )]` on a tuple struct produces a compile error.
//!
//! A record's fields need names to become the schema's field names.

#[ derive( unilang_meta::CommandOutput ) ]
struct Pair( String, i64 );

fn main() {}
