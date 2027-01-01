//! Domain-neutral behavioral metadata on a command: its `Effect`, the surfaces it's exposed
//! on, and its open annotations — what a CLI, an MCP server or an HTTP projection needs to
//! know about a command without knowing anything about its domain.
//!
//! The build script compiles this file too (`#[path]` module in `build/main.rs`), so a
//! manifest's `effect`, `surfaces` and `annotations` are checked by exactly these rules. Keep
//! its dependencies to `std` and `serde`.

  /// The command-line surface.
  pub const SURFACE_CLI : &str = "cli";
  /// The interactive REPL surface.
  pub const SURFACE_REPL : &str = "repl";
  /// The Model Context Protocol surface (`unilang_mcp`).
  pub const SURFACE_MCP : &str = "mcp";
  /// The HTTP surface (`unilang_http`).
  pub const SURFACE_HTTP : &str = "http";

  ///
  /// What running a command does to the state it touches.
  ///
  /// Surfaces act on it — an MCP client deciding whether to confirm before calling a tool, an
  /// HTTP projection choosing a method. A command that declares no effect claims nothing, and
  /// surfaces must then assume the worst.
  ///
  /// Its text form, in manifests and `FromStr`, is `read_only`, `mutating` or `destructive`.
  #[ derive( Debug, Clone, Copy, PartialEq, Eq, Hash ) ]
  pub enum Effect
  {
    /// Only reads; running it changes nothing.
    ReadOnly,
    /// Changes state additively or reversibly.
    Mutating,
    /// May delete or overwrite state irreversibly.
    Destructive,
  }

  impl Effect
  {
    /// The text form: `read_only`, `mutating`, `destructive`.
    #[ must_use ]
    pub fn as_str( self ) -> &'static str
    {
      match self
      {
        Self::ReadOnly => "read_only",
        Self::Mutating => "mutating",
        Self::Destructive => "destructive",
      }
    }

    /// This effect as a constant expression for generated code, with an absolute path.
    #[ must_use ]
    pub fn static_expr( self ) -> String
    {
      let variant = match self
      {
        Self::ReadOnly => "ReadOnly",
        Self::Mutating => "Mutating",
        Self::Destructive => "Destructive",
      };
      format!( "::unilang::data::Effect::{variant}" )
    }
  }

  impl core::fmt::Display for Effect
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.write_str( self.as_str() )
    }
  }

  impl core::str::FromStr for Effect
  {
    type Err = String;

    fn from_str( s : &str ) -> Result< Self, Self::Err >
    {
      match s
      {
        "read_only" => Ok( Self::ReadOnly ),
        "mutating" => Ok( Self::Mutating ),
        "destructive" => Ok( Self::Destructive ),
        other => Err( format!( "unknown effect '{other}': expected read_only, mutating or destructive" ) ),
      }
    }
  }

  impl serde::Serialize for Effect
  {
    fn serialize< S >( &self, serializer : S ) -> Result< S::Ok, S::Error >
    where
      S : serde::Serializer,
    {
      serializer.serialize_str( self.as_str() )
    }
  }

  impl< 'de > serde::Deserialize< 'de > for Effect
  {
    fn deserialize< D >( deserializer : D ) -> Result< Self, D::Error >
    where
      D : serde::Deserializer< 'de >,
    {
      let text = String::deserialize( deserializer )?;
      text.parse().map_err( serde::de::Error::custom )
    }
  }

  /// `true` for a lowercase identifier: a lowercase letter, then lowercase letters, digits,
  /// `_` or `-`.
  fn is_lowercase_identifier( text : &str ) -> bool
  {
    let mut chars = text.chars();
    chars.next().is_some_and( | c | c.is_ascii_lowercase() )
      && chars.all( | c | c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-' )
  }

  /// `None` when `surface` is a valid surface name (`cli`, `mcp`, `http`, `my-gui`), otherwise
  /// what's wrong with it.
  #[ must_use ]
  pub fn surface_problem( surface : &str ) -> Option< String >
  {
    if is_lowercase_identifier( surface )
    {
      None
    }
    else
    {
      Some( format!(
        "surface '{surface}' must start with a lowercase letter and hold only lowercase letters, digits, '_' and '-'"
      ))
    }
  }

  /// `None` when `key` is a valid annotation key — lowercase identifiers joined by `.`, such
  /// as `docs.url` or `audit` — otherwise what's wrong with it.
  #[ must_use ]
  pub fn annotation_key_problem( key : &str ) -> Option< String >
  {
    if key.split( '.' ).all( is_lowercase_identifier )
    {
      None
    }
    else
    {
      Some( format!(
        "annotation key '{key}' must be lowercase identifiers joined by '.', e.g. 'docs.url'"
      ))
    }
  }

  /// Checks a command's surfaces and annotation keys together, naming the first problem.
  ///
  /// # Errors
  ///
  /// The first invalid or repeated surface, or the first invalid annotation key.
  pub fn check_exposure< 'a >
  (
    surfaces : impl IntoIterator< Item = &'a str >,
    annotation_keys : impl IntoIterator< Item = &'a str >,
  )
  -> Result< (), String >
  {
    let mut seen = Vec::new();
    for surface in surfaces
    {
      if let Some( problem ) = surface_problem( surface )
      {
        return Err( problem );
      }
      if seen.contains( &surface )
      {
        return Err( format!( "surface '{surface}' is listed more than once" ) );
      }
      seen.push( surface );
    }
    for key in annotation_keys
    {
      if let Some( problem ) = annotation_key_problem( key )
      {
        return Err( problem );
      }
    }
    Ok( () )
  }
