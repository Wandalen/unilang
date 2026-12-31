//! T24: A return type that doesn't implement `CommandOutput` produces a compile error.
//!
//! The generated code reads the schema from `< Plain as CommandOutput >`, so a
//! type without the impl can't be registered with a made-up schema.

struct Plain;

#[ unilang_meta::command( name = ".plain" ) ]
fn plain() -> Plain
{
  Plain
}

fn main() {}
