//! build.rs template generator

/// Generate build.rs content for unilang project: the same for every template, since what it
/// compiles is whatever `unilang.commands.yaml` declares.
pub fn build_rs() -> &'static str
{
r#"//! Compiles `unilang.commands.yaml` into the static command registry `src/main.rs` includes.
//! Reruns when a manifest changes; a manifest unilang would refuse fails the build, naming it.

fn main()
{
  unilang_build::generate_static_registry().unwrap();
}
"#
}
