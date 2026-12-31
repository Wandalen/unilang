//! T30: A field whose type doesn't implement `OutputValue` produces a compile error.

struct Opaque;

#[ derive( unilang_meta::CommandOutput ) ]
struct Holder
{
  label : String,
  opaque : Opaque,
}

fn main() {}
