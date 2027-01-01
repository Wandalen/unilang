//! Type hints: arguments declared `String` whose default suggests a `Boolean` or `Integer`.
//! Suggestions only — they never fail the build. An argument opts out with
//! `suppress_type_hint: true` in its attributes, and `UNILANG_SUPPRESS_TYPE_HINTS=1` silences
//! them all.
//!
//! The opt-out isn't part of the definition, so hints read the manifest's raw entries rather
//! than the `CommandManifest` the registry is generated from.

use std::path::Path;
use serde_yaml_ng::Value;

  /// The environment variable that silences every hint when set to `1`.
  pub( crate ) const SUPPRESS_TYPE_HINTS : &str = "UNILANG_SUPPRESS_TYPE_HINTS";

  /// The hints for every argument in the manifest `text` read from `path`.
  pub( crate ) fn analyze_manifest( path : &Path, text : &str ) -> Vec< TypeHint >
  {
    let entries : Vec< Value > = match path.extension().and_then( | extension | extension.to_str() )
    {
      Some( "json" ) => serde_json::from_str::< serde_json::Value >( text ).ok().and_then( | json | serde_yaml_ng::to_value( json ).ok() ),
      _ => serde_yaml_ng::from_str( text ).ok(),
    }
    .and_then( | entries : Value | entries.as_sequence().cloned() )
    .unwrap_or_default();

    let analyzer = TypeAnalyzer::new();
    entries.iter()
      .filter_map( | entry | entry[ "arguments" ].as_sequence() )
      .flatten()
      .flat_map( | argument | analyzer.analyze_argument( argument ) )
      .collect()
  }

  /// Analyzes argument definitions for potential type issues
  struct TypeAnalyzer
  {
    suppress_warnings : bool,
  }

  impl TypeAnalyzer
  {
    fn new() -> Self
    {
      Self
      {
        suppress_warnings : std::env::var( SUPPRESS_TYPE_HINTS )
          .map( | v | v == "1" )
          .unwrap_or( false ),
      }
    }

    fn analyze_argument( &self, arg : &Value ) -> Vec< TypeHint >
    {
      let mut hints = Vec::new();

      let name = arg[ "name" ].as_str().unwrap_or( "" );
      let kind = arg[ "kind" ].as_str().unwrap_or( "" );

      let default = arg[ "attributes" ][ "default" ].as_str()
        .or_else( || arg[ "default" ].as_str() );

      let suppress = arg[ "attributes" ][ "suppress_type_hint" ]
        .as_bool()
        .unwrap_or( false );

      if self.suppress_warnings || suppress
      {
        return hints;
      }

      // Check 1: Boolean-like default with String kind
      if kind == "String"
      {
        if let Some( def ) = default
        {
          if ( def == "true" || def == "false" ) && Self::context_suggests_boolean( name, arg )
          {
            hints.push( TypeHint::BooleanAsString
            {
              argument_name : name.to_string(),
              default_value : def.to_string(),
            } );
          }
        }
      }

      // Check 2: Integer-like default with String kind
      if kind == "String"
      {
        if let Some( def ) = default
        {
          if def.parse::< i64 >().is_ok() &&
             !def.starts_with( '0' ) &&
             !def.contains( '.' ) &&
             !def.is_empty() &&
             def.chars().all( | c | c.is_ascii_digit() ) &&
             Self::context_suggests_integer( name )
          {
            hints.push( TypeHint::IntegerAsString
            {
              argument_name : name.to_string(),
              default_value : def.to_string(),
            } );
          }
        }
      }

      hints
    }

    fn context_suggests_boolean( name : &str, arg : &Value ) -> bool
    {
      let name_lower = name.to_lowercase();
      let desc = arg[ "description" ].as_str().unwrap_or( "" );

      let boolean_keywords = [
        "enable", "disable", "flag", "is_", "has_", "can_",
        "should_", "dry_run", "dry-run", "force", "quiet", "verbose",
        "clone", "parallel", "recursive", "skip", "ignore",
      ];

      let name_suggests = boolean_keywords.iter()
        .any( | kw | name_lower.contains( kw ) );

      let desc_suggests = desc.contains( "true/false" ) ||
                         desc.contains( "(true|false)" ) ||
                         desc.contains( "true or false" );

      name_suggests || desc_suggests
    }

    fn context_suggests_integer( name : &str ) -> bool
    {
      let name_lower = name.to_lowercase();

      let integer_keywords = [
        "count", "limit", "max", "min", "size", "length",
        "verbosity", "level", "timeout", "retry", "retries",
        "attempts", "depth", "width", "height", "num",
      ];

      integer_keywords.iter().any( | kw | name_lower.contains( kw ) )
    }
  }

  #[ derive( Debug, Clone ) ]
  pub( crate ) enum TypeHint
  {
    BooleanAsString
    {
      argument_name : String,
      default_value : String,
    },
    IntegerAsString
    {
      argument_name : String,
      default_value : String,
    },
  }

  fn generate_warning( hint : &TypeHint ) -> String
  {
    match hint
    {
      TypeHint::BooleanAsString { argument_name, default_value } =>
      {
        format!(
          "💡 Type Hint: Argument '{argument_name}' might be better as Boolean kind\n\
           \n\
           Current:\n\
           - name: \"{argument_name}\"\n\
             kind: \"String\"\n\
             attributes:\n\
               default: \"{default_value}\"  # String literal\n\
           \n\
           Suggestion:\n\
           - name: \"{argument_name}\"\n\
             kind: \"Boolean\"\n\
             attributes:\n\
               default: {default_value}  # Boolean value (no quotes)\n\
           \n\
           Benefits:\n\
           - Automatic validation (rejects invalid values like 'yes', '1')\n\
           - Type-safe: cmd.get_boolean(\"{argument_name}\") instead of manual parsing\n\
           - Better error messages for users\n\
           \n\
           If intentional (e.g., code template): Add suppress_type_hint: true\n\
           To suppress all hints: export UNILANG_SUPPRESS_TYPE_HINTS=1\n"
        )
      },

      TypeHint::IntegerAsString { argument_name, default_value } =>
      {
        format!(
          "💡 Type Hint: Argument '{argument_name}' might be better as Integer kind\n\
           \n\
           Current:\n\
           - name: \"{argument_name}\"\n\
             kind: \"String\"\n\
             attributes:\n\
               default: \"{default_value}\"  # String literal\n\
           \n\
           Suggestion:\n\
           - name: \"{argument_name}\"\n\
             kind: \"Integer\"\n\
             attributes:\n\
               default: {default_value}  # Integer value (no quotes)\n\
             validation_rules:\n\
               - \"min:0\"  # Add appropriate range\n\
               - \"max:100\"\n\
           \n\
           Benefits:\n\
           - Automatic range validation\n\
           - Type-safe: cmd.get_integer(\"{argument_name}\") instead of manual parsing\n\
           \n\
           If intentional (version/ID/code): Add suppress_type_hint: true\n\
           To suppress all hints: export UNILANG_SUPPRESS_TYPE_HINTS=1\n"
        )
      },
    }
  }

  pub( crate ) fn emit_hints( hints : &[ TypeHint ] )
  {
    if hints.is_empty()
    {
      return;
    }

    eprintln!();
    eprintln!( "{}", "=".repeat( 80 ) );
    eprintln!( "📋 Unilang Type Hints ({} suggestion{})",
      hints.len(),
      if hints.len() == 1 { "" } else { "s" }
    );
    eprintln!( "{}", "=".repeat( 80 ) );
    eprintln!();

    for hint in hints
    {
      eprintln!( "{}", generate_warning( hint ) );
      eprintln!( "{}", "-".repeat( 80 ) );
      eprintln!();
    }

    eprintln!(
      "ℹ️  Type hints help you choose appropriate argument types.\n\
       These are suggestions, not errors. Your build continues normally.\n"
    );
  }
