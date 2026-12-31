#[ derive( unilang_meta::CommandOutput ) ]
struct Session
{
  #[ output( secret ) ]
  token : String,
}

fn main() {}
