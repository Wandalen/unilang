//! T31: A parameter named `help` produces a compile error on that parameter.
//!
//! Every command already accepts `help::1` (unilang invariant 009), so `unilang` reserves
//! the name and the macro rejects it (FR-HELP-14) rather than generating a command that
//! registration would refuse at startup.

#[ unilang_meta::command( name = ".show" ) ]
fn show( help : bool ) -> String
{
  help.to_string()
}

fn main() {}
