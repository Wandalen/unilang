//! Cargo.toml template generator

/// Generate Cargo.toml content for unilang project
pub fn cargo_toml( project_name : &str, author : Option< &str >, license : Option< &str > ) -> String
{
  let author_line = author
    .map( |a| format!( "authors = [ \"{}\" ]\n", a ) )
    .unwrap_or_default();

  let license_name = license.unwrap_or( "MIT" );

  // Fix(BUG-133): Pins unilang and unilang_build to the versions this tool is built against.
  // Root cause: The pin was a literal — 0.33, then 0.46 — that no release updated, so new projects
  // asked for an API the templates weren't written for; the build-dependency that generates the
  // registry wasn't declared at all.
  // Pitfall: A scaffold's pins must come from the crates it's built against, and only building
  // the scaffolded project proves them (`tests/scaffold_builds.rs`), not strings in its templates.
  format!(
r#"[package]
name = "{project_name}"
version = "0.1.0"
edition = "2021"
{author_line}license = "{license_name}"

[dependencies]
unilang = "{unilang_version}"

[build-dependencies]
# build.rs compiles unilang.commands.yaml into the static command registry src/main.rs includes
unilang_build = "{unilang_build_version}"

# ⚠️  IMPORTANT: Do NOT add these - unilang and unilang_build already provide them:
# ❌ serde_yaml_ng (unilang_build reads the manifests)
# ❌ walkdir (unilang_build finds them)
# ❌ phf (the generated registry uses unilang's re-export)
"#,
    project_name = project_name,
    author_line = author_line,
    license_name = license_name,
    unilang_version = unilang::VERSION,
    unilang_build_version = unilang_build::VERSION,
  )
}
