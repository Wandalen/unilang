//! T25: An `impl Trait` return type produces a compile error.
//!
//! The schema is read from the named return type, which `impl Trait` hides.

#[ unilang_meta::command( name = ".opaque" ) ]
fn opaque() -> impl std::fmt::Display
{
  42
}

fn main() {}
