//! T26: `#[derive( CommandOutput )]` on an enum produces a compile error.

#[ derive( unilang_meta::CommandOutput ) ]
enum Outcome
{
  Done,
  Failed,
}

fn main() {}
