//! T29: `#[derive( CommandOutput )]` on a struct with no fields produces a compile error.
//!
//! A record kind needs at least one field (FR-SCHEMA-5).

#[ derive( unilang_meta::CommandOutput ) ]
struct Nothing {}

fn main() {}
