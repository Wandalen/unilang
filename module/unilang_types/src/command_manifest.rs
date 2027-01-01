//! `CommandManifest` — one command entry of a manifest, read by the one set of rules unilang's
//! runtime loader and `unilang_build` share: which fields are required, what the others default
//! to, the forms a name and namespace may take, and the checks every command must pass.

use std::collections::BTreeMap;
use crate::argument_manifest::ArgumentManifest;
use crate::command_semantics::{ Effect, check_exposure };
use crate::command_status::{ CommandStatus, construct_full_command_name };
use crate::error_schema::ErrorSchema;
use crate::output_schema::OutputSchema;
use crate::validation_core::{ validate_command_name_core, validate_namespace_core, validate_version_core };

  ///
  /// One command as a manifest declares it, read by the rules both unilang's runtime loader
  /// and the build-time generator (`unilang_build`) apply — so a manifest gets one verdict, and
  /// a command one set of values, whichever of them reads it. unilang's `CommandDefinition`
  /// deserializes through it.
  ///
  /// `name` and `description` are required, and so is `output_schema` (explicit `null`
  /// included); every other field defaults as its documentation says. A field the manifest
  /// format doesn't have is an error, as is one given twice.
  ///
  /// The name may come in either form: `name: .session.list` with no `namespace` is namespace
  /// `.session`, name `.list`, and so is `name: list` with `namespace: .session`. An explicit
  /// `namespace: ""` keeps a dotted name whole. The result must pass
  /// `validate_command_name_core`, the namespace `validate_namespace_core` and the version
  /// `validate_version_core`; surfaces and annotation keys must pass `check_exposure`.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang_types::{ CommandManifest, CommandStatus, Kind };
  ///
  /// let yaml = "name: .session.list\ndescription: Lists sessions\noutput_schema:\n  kind: String\n";
  /// let command : CommandManifest = serde_yaml_ng::from_str( yaml ).unwrap();
  /// assert_eq!( ( command.namespace.as_str(), command.name.as_str() ), ( ".session", ".list" ) );
  /// assert_eq!( command.full_name(), ".session.list" );
  /// assert_eq!( ( command.version.as_str(), command.idempotent, command.status ), ( "1.0.0", true, CommandStatus::Active ) );
  /// assert_eq!( command.output_schema.kind, Kind::String );
  ///
  /// let no_schema = serde_yaml_ng::from_str::< CommandManifest >( "name: .greet\ndescription: Greets" );
  /// assert!( no_schema.unwrap_err().to_string().contains( "command '.greet' has no output_schema" ) );
  /// ```
  #[ derive( Debug, Clone, PartialEq ) ]
  pub struct CommandManifest
  {
    /// The command's own name, dot-prefixed (`.list`). Required.
    pub name : String,
    /// The namespace, empty or dot-prefixed (`.session`); absent, empty.
    pub namespace : String,
    /// What the command does. Required.
    pub description : String,
    /// Its arguments, in declaration order; absent, none.
    pub arguments : Vec< ArgumentManifest >,
    /// The routine it's linked to by name; absent, none.
    pub routine_link : Option< String >,
    /// A one-line hint; absent, empty.
    pub hint : String,
    /// Its lifecycle stage; absent, `Active`.
    pub status : CommandStatus,
    /// Its version; absent, `1.0.0`.
    pub version : String,
    /// Tags; absent, none.
    pub tags : Vec< String >,
    /// Other names the command answers to; absent, none.
    pub aliases : Vec< String >,
    /// Permissions it needs; absent, none.
    pub permissions : Vec< String >,
    /// Whether running it twice has the effect of running it once; absent, `true`.
    pub idempotent : bool,
    /// Why it's deprecated, for a deprecated command; absent, empty.
    pub deprecation_message : String,
    /// The HTTP method a web projection suggests; absent, `GET`.
    pub http_method_hint : String,
    /// Usage examples; absent, none.
    pub examples : Vec< String >,
    /// Whether help is generated for it; absent, `true`.
    pub auto_help_enabled : bool,
    /// Its category in listings; absent, empty.
    pub category : String,
    /// A short description for listings; absent, empty.
    pub short_desc : String,
    /// Whether listings leave it out; absent, `false`.
    pub hidden_from_list : bool,
    /// Its position in listings; absent, `0`.
    pub priority : i32,
    /// Its group in listings; absent, empty.
    pub group : String,
    /// Whether its help shows the version; absent, `true`.
    pub show_version_in_help : bool,
    /// The shape of its successful result. Required.
    pub output_schema : OutputSchema,
    /// The failures it declares; absent, none.
    pub error_schema : ErrorSchema,
    /// What running it does; absent, unknown.
    pub effect : Option< Effect >,
    /// The surfaces it's exposed on; absent, all.
    pub surfaces : Vec< String >,
    /// Free-form annotations by namespaced key; absent, none.
    pub annotations : BTreeMap< String, String >,
  }

  impl CommandManifest
  {
    /// The name the command is registered and looked up by: `construct_full_command_name`
    /// of its namespace and name.
    #[ must_use ]
    pub fn full_name( &self ) -> String
    {
      construct_full_command_name( &self.namespace, &self.name )
    }
  }

  /// The fields a command entry may have.
  const FIELDS : &[ &str ] = &[
    "name",
    "description",
    "arguments",
    "routine_link",
    "namespace",
    "hint",
    "status",
    "version",
    "tags",
    "aliases",
    "permissions",
    "idempotent",
    "deprecation_message",
    "http_method_hint",
    "examples",
    "auto_help_enabled",
    "category",
    "short_desc",
    "hidden_from_list",
    "priority",
    "group",
    "show_version_in_help",
    "output_schema",
    "error_schema",
    "effect",
    "surfaces",
    "annotations",
  ];

  impl< 'de > serde::Deserialize< 'de > for CommandManifest
  {
    fn deserialize< D >( deserializer : D ) -> Result< Self, D::Error >
    where
      D : serde::Deserializer< 'de >,
    {
      deserializer.deserialize_struct( "CommandManifest", FIELDS, ManifestVisitor )
    }
  }

  /// A command entry's keys.
  #[ derive( serde::Deserialize ) ]
  #[ serde( field_identifier, rename_all = "snake_case" ) ]
  enum Field
  {
    Name,
    Description,
    Arguments,
    RoutineLink,
    Namespace,
    Hint,
    Status,
    Version,
    Tags,
    Aliases,
    Permissions,
    Idempotent,
    DeprecationMessage,
    HttpMethodHint,
    Examples,
    AutoHelpEnabled,
    Category,
    ShortDesc,
    HiddenFromList,
    Priority,
    Group,
    ShowVersionInHelp,
    OutputSchema,
    ErrorSchema,
    Effect,
    Surfaces,
    Annotations,
  }

  /// Every field as read, before required fields and defaults are applied.
  #[ derive( Default ) ]
  struct Entries
  {
    name : Option< String >,
    description : Option< String >,
    arguments : Option< Vec< ArgumentManifest > >,
    routine_link : Option< Option< String > >,
    namespace : Option< String >,
    hint : Option< String >,
    status : Option< CommandStatus >,
    version : Option< String >,
    tags : Option< Vec< String > >,
    aliases : Option< Vec< String > >,
    permissions : Option< Vec< String > >,
    idempotent : Option< bool >,
    deprecation_message : Option< String >,
    http_method_hint : Option< String >,
    examples : Option< Vec< String > >,
    auto_help_enabled : Option< bool >,
    category : Option< String >,
    short_desc : Option< String >,
    hidden_from_list : Option< bool >,
    priority : Option< i32 >,
    group : Option< String >,
    show_version_in_help : Option< bool >,
    output_schema : Option< Option< OutputSchema > >,
    error_schema : Option< ErrorSchema >,
    effect : Option< Option< Effect > >,
    surfaces : Option< Vec< String > >,
    annotations : Option< BTreeMap< String, String > >,
  }

  struct ManifestVisitor;

  impl< 'de > serde::de::Visitor< 'de > for ManifestVisitor
  {
    type Value = CommandManifest;

    fn expecting( &self, formatter : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      formatter.write_str( "a command definition" )
    }

    fn visit_map< V >( self, mut map : V ) -> Result< CommandManifest, V::Error >
    where
      V : serde::de::MapAccess< 'de >,
    {
      let mut entries = Entries::default();
      while let Some( key ) = map.next_key::< Field >()?
      {
        let outcome = match key
        {
          Field::Name => read( &mut map, &mut entries.name, "name" ),
          Field::Description => read( &mut map, &mut entries.description, "description" ),
          Field::Arguments => read( &mut map, &mut entries.arguments, "arguments" ),
          Field::RoutineLink => read( &mut map, &mut entries.routine_link, "routine_link" ),
          Field::Namespace => read( &mut map, &mut entries.namespace, "namespace" ),
          Field::Hint => read( &mut map, &mut entries.hint, "hint" ),
          Field::Status => read( &mut map, &mut entries.status, "status" ),
          Field::Version => read( &mut map, &mut entries.version, "version" ),
          Field::Tags => read( &mut map, &mut entries.tags, "tags" ),
          Field::Aliases => read( &mut map, &mut entries.aliases, "aliases" ),
          Field::Permissions => read( &mut map, &mut entries.permissions, "permissions" ),
          Field::Idempotent => read( &mut map, &mut entries.idempotent, "idempotent" ),
          Field::DeprecationMessage => read( &mut map, &mut entries.deprecation_message, "deprecation_message" ),
          Field::HttpMethodHint => read( &mut map, &mut entries.http_method_hint, "http_method_hint" ),
          Field::Examples => read( &mut map, &mut entries.examples, "examples" ),
          Field::AutoHelpEnabled => read( &mut map, &mut entries.auto_help_enabled, "auto_help_enabled" ),
          Field::Category => read( &mut map, &mut entries.category, "category" ),
          Field::ShortDesc => read( &mut map, &mut entries.short_desc, "short_desc" ),
          Field::HiddenFromList => read( &mut map, &mut entries.hidden_from_list, "hidden_from_list" ),
          Field::Priority => read( &mut map, &mut entries.priority, "priority" ),
          Field::Group => read( &mut map, &mut entries.group, "group" ),
          Field::ShowVersionInHelp => read( &mut map, &mut entries.show_version_in_help, "show_version_in_help" ),
          Field::OutputSchema => read( &mut map, &mut entries.output_schema, "output_schema" ),
          Field::ErrorSchema => read( &mut map, &mut entries.error_schema, "error_schema" ),
          Field::Effect => read( &mut map, &mut entries.effect, "effect" ),
          Field::Surfaces => read( &mut map, &mut entries.surfaces, "surfaces" ),
          Field::Annotations => read( &mut map, &mut entries.annotations, "annotations" ),
        };
        // A field that fails to read names the command, when the entry has named it already
        if let Err( error ) = outcome
        {
          return Err( match entries.name_so_far()
          {
            Some( name ) => serde::de::Error::custom( format!( "command '{name}': {error}" ) ),
            None => error,
          });
        }
      }
      entries.finish().map_err( serde::de::Error::custom )
    }
  }

  /// Reads the value of a key seen for the first time into `slot`.
  fn read< 'de, V, T >( map : &mut V, slot : &mut Option< T >, key : &'static str ) -> Result< (), V::Error >
  where
    V : serde::de::MapAccess< 'de >,
    T : serde::Deserialize< 'de >,
  {
    if slot.is_some()
    {
      return Err( serde::de::Error::duplicate_field( key ) );
    }
    *slot = Some( map.next_value()? );
    Ok( () )
  }

  impl Entries
  {
    /// The command's name as far as the fields read so far give it, to name it in an error.
    fn name_so_far( &self ) -> Option< String >
    {
      let name = self.name.as_deref().filter( | name | !name.is_empty() )?;
      Some( match self.namespace.as_deref()
      {
        Some( namespace ) => construct_full_command_name( namespace, name ),
        None => name.to_string(),
      })
    }

    /// The command these entries declare: required fields present, defaults applied, the
    /// name normalized, every check passed.
    fn finish( self ) -> Result< CommandManifest, String >
    {
      let Some( written_name ) = self.name else { return Err( "missing field `name`".to_string() ) };
      let Some( description ) = self.description else { return Err( "missing field `description`".to_string() ) };

      // Fix(BUG-103): presence of `namespace` is kept apart from its value, because an
      // explicit `namespace: ""` and an absent namespace mean different things below.
      // Root cause: defaulting the namespace first made an explicit empty namespace next to a
      // compound name (`.session.delete`) re-split as if no namespace had been given.
      // Pitfall: defaults here must keep presence information wherever "unset" and
      // "explicitly the default" are both valid and mean different things.
      let namespace_omitted = self.namespace.is_none();
      let mut namespace = self.namespace.unwrap_or_default();

      // Fix(issue-005): the name is checked once the whole entry is known, so a bare name
      // (`list`) takes its dot from the namespace (`.session`).
      // Root cause: checking `name` as soon as it was read rejected the documented
      // `namespace` + bare `name` form before `namespace` was seen.
      // Pitfall: a bare name is valid only when a namespace supplies the dot — with no
      // namespace it's still rejected.
      if written_name.is_empty()
      {
        // Rejected before a namespace can supply a dot and make it `.namespace.`
        validate_command_name_core( &written_name )?;
      }
      let name = if let Some( stripped ) = written_name.strip_prefix( '.' )
      {
        match stripped.rfind( '.' )
        {
          // The compact form (`.session.list`) with no namespace: the last segment is the
          // name, the rest the namespace, as the `namespace` + `name` form would give.
          Some( split ) if namespace_omitted =>
          {
            namespace = format!( ".{}", &stripped[ ..split ] );
            format!( ".{}", &stripped[ split + 1.. ] )
          },
          _ => written_name,
        }
      }
      else if namespace.is_empty()
      {
        written_name
      }
      else
      {
        format!( ".{written_name}" )
      };
      validate_command_name_core( &name )?;
      validate_namespace_core( &namespace )?;
      let full_name = construct_full_command_name( &namespace, &name );

      // FR-SCHEMA-1: absent and explicit `null` are both rejected, naming the command.
      let output_schema = self.output_schema.flatten().ok_or_else( || format!(
        "command '{full_name}' has no output_schema; every command must declare one, e.g. `output_schema: {{ kind: String }}`"
      ))?;
      let version = self.version.unwrap_or_else( || "1.0.0".to_string() );
      validate_version_core( &version ).map_err( | problem | format!( "command '{full_name}': {problem}" ) )?;
      let surfaces = self.surfaces.unwrap_or_default();
      let annotations = self.annotations.unwrap_or_default();
      check_exposure( surfaces.iter().map( String::as_str ), annotations.keys().map( String::as_str ) )
        .map_err( | problem | format!( "command '{full_name}': {problem}" ) )?;

      Ok( CommandManifest
      {
        name,
        namespace,
        description,
        arguments : self.arguments.unwrap_or_default(),
        routine_link : self.routine_link.flatten(),
        hint : self.hint.unwrap_or_default(),
        status : self.status.unwrap_or( CommandStatus::Active ),
        version,
        tags : self.tags.unwrap_or_default(),
        aliases : self.aliases.unwrap_or_default(),
        permissions : self.permissions.unwrap_or_default(),
        idempotent : self.idempotent.unwrap_or( true ),
        deprecation_message : self.deprecation_message.unwrap_or_default(),
        http_method_hint : self.http_method_hint.unwrap_or_else( || "GET".to_string() ),
        examples : self.examples.unwrap_or_default(),
        auto_help_enabled : self.auto_help_enabled.unwrap_or( true ),
        category : self.category.unwrap_or_default(),
        short_desc : self.short_desc.unwrap_or_default(),
        hidden_from_list : self.hidden_from_list.unwrap_or( false ),
        priority : self.priority.unwrap_or( 0 ),
        group : self.group.unwrap_or_default(),
        show_version_in_help : self.show_version_in_help.unwrap_or( true ),
        output_schema,
        error_schema : self.error_schema.unwrap_or_default(),
        effect : self.effect.flatten(),
        surfaces,
        annotations,
      })
    }
  }
