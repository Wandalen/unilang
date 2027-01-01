//! How a manifest declares an argument: `ArgumentAttributes` and `ArgumentManifest`, the one
//! reading of an argument entry that unilang's runtime loader and `unilang_build` share.

use crate::kind::Kind;
use crate::validation_rule::ValidationRule;

  ///
  /// Holds attributes and configuration for a specific argument within a command.
  ///
  /// This struct enables fine-grained control over how arguments behave,
  /// such as whether they are required, accept multiple values, or have
  /// default values.
  ///
  /// In a manifest every attribute is optional: an absent one is off (`default` absent), so
  /// `attributes: { optional: true }` is enough.
  #[allow(clippy::struct_excessive_bools)]
  #[ derive( Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize ) ]
  #[ serde( default ) ]
  pub struct ArgumentAttributes
  {
    /// Indicates if the argument is optional.
    /// If true, the argument can be omitted without causing validation errors.
    pub optional : bool,
    /// Indicates if the argument can accept multiple values.
    /// If true, the argument can be provided multiple times in a single command invocation.
    pub multiple : bool,
    /// The default value for the argument if not provided.
    /// Only applicable when the argument is optional.
    pub default : Option< String >,
    /// Indicates if the argument contains sensitive data (e.g., passwords).
    /// If true, the argument might be masked or logged differently.
    pub sensitive : bool,
    /// Indicates if the argument might require user interaction (e.g., prompts).
    /// If true, the system may need to handle interactive input.
    ///
    /// # REPL Implementation Notes
    ///
    /// **Critical Behavior**: When `interactive: true` and the argument is required but not provided:
    /// - Semantic analysis returns `UNILANG_ARGUMENT_INTERACTIVE_REQUIRED` error
    /// - REPL loops should catch this error and prompt for secure input
    /// - **Important**: Optional interactive arguments with defaults do NOT trigger the error
    ///
    /// **Security Best Practices**:
    /// - Always combine with `sensitive: true` for passwords/API keys
    /// - Never log or store interactive argument values
    /// - Use secure input methods (masked input) in REPL implementations
    ///
    /// **Common Pitfalls**:
    /// - ❌ Don't handle interactive prompts during command execution
    /// - ❌ Don't store interactive values in command history  
    /// - ✅ Handle interactive prompts at the REPL level before re-execution
    /// - ✅ Clear sensitive values from memory after use
    pub interactive : bool,
  }

  ///
  /// One argument as a manifest declares it. `name` and `kind` are required; everything else
  /// may be left out — text and lists empty, attributes off — so the short form the docs show
  /// reads the same through unilang's runtime loader and the build-time generator. unilang's
  /// `ArgumentDefinition` deserializes through it.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang_types::{ ArgumentManifest, Kind };
  ///
  /// let argument : ArgumentManifest = serde_yaml_ng::from_str( "name: path\nkind: Path" ).unwrap();
  /// assert_eq!( argument.kind, Kind::Path );
  /// assert!( !argument.attributes.optional && argument.validation_rules.is_empty() );
  /// assert!( serde_yaml_ng::from_str::< ArgumentManifest >( "name: path" ).is_err() );
  /// ```
  #[ derive( Debug, Clone, PartialEq, serde::Deserialize ) ]
  pub struct ArgumentManifest
  {
    /// The name the argument is passed by.
    pub name : String,
    /// The kind of value it takes.
    pub kind : Kind,
    /// Its attributes; absent, all off.
    #[ serde( default ) ]
    pub attributes : ArgumentAttributes,
    /// A one-line hint; absent, empty.
    #[ serde( default ) ]
    pub hint : String,
    /// A longer description; absent, empty.
    #[ serde( default ) ]
    pub description : String,
    /// Constraints on the value, each in its text form (`minlength:3`); absent, none.
    #[ serde( default ) ]
    pub validation_rules : Vec< ValidationRule >,
    /// Other names the argument answers to; absent, none.
    #[ serde( default ) ]
    pub aliases : Vec< String >,
    /// Tags; absent, none.
    #[ serde( default ) ]
    pub tags : Vec< String >,
  }
