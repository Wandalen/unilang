//! T28: `#[derive( CommandOutput )]` on a generic struct produces a compile error.
//!
//! A command's output schema must be one fixed record.

#[ derive( unilang_meta::CommandOutput ) ]
struct Wrapper< T >
{
  value : T,
}

fn main() {}
