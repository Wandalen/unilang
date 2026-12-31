//! T23: A command function without a return type produces a compile error.
//!
//! The output schema comes from the return type's `CommandOutput` impl, so a
//! function that returns nothing has no schema to declare.

#[ unilang_meta::command( name = ".noop" ) ]
fn noop()
{
}

fn main() {}
