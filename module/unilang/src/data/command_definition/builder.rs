//! Type-state builder for CommandDefinition with compile-time required field enforcement.

use std::marker::PhantomData;
use super::super::argument_types::ArgumentDefinition;
use super::super::output_schema::OutputSchema;
use super::super::error_schema::ErrorSchema;
use super::super::command_semantics::Effect;
use std::collections::BTreeMap;

// Type-state markers for compile-time enforcement

/// Marker type indicating a required field has been set.
///
/// This zero-sized type is used in the type-state pattern to track
/// which required fields have been set in the `CommandDefinitionBuilder`.
#[ derive( Debug ) ]
pub struct Set;

/// Marker type indicating a required field has not been set.
///
/// This zero-sized type is used in the type-state pattern to track
/// which required fields have not yet been set in the `CommandDefinitionBuilder`.
#[ derive( Debug ) ]
pub struct NotSet;

/// Type-state builder for `CommandDefinition` that enforces required fields at compile time.
///
/// This builder uses the type-state pattern to ensure required fields are set before
/// building: name, description, and output schema for `end()`; those plus namespace, hint,
/// status, and version for `build()`.
///
/// # Design Rationale
///
/// **Why type-state builder pattern?**
///
/// The old API used public fields with `Default` trait, causing runtime errors:
///
/// ```text
/// // Old API - compiles but panics at runtime
/// let cmd = CommandDefinition::default(); // name is empty string!
/// registry.register(cmd); // Runtime panic: "Invalid command name"
/// ```
///
/// **Problems with old approach:**
///
/// 1. **Invalid states representable:** Empty names, invalid versions compile fine
/// 2. **Runtime failures:** Validation only at registration time, not construction
/// 3. **Unclear requirements:** No indication which fields are truly required
/// 4. **No IDE help:** Autocomplete doesn't guide you through required fields
///
/// **Benefits of type-state builder:**
///
/// - **Compile-time enforcement:** Incomplete builders don't compile
/// - **Progressive disclosure:** Type signature shows what's left to set
/// - **IDE guidance:** Autocomplete only shows methods for unset fields
/// - **Impossible states impossible:** Can't construct invalid CommandDefinition
/// - **Self-documenting:** Type signature IS the documentation
///
/// **How it works:**
///
/// Each type parameter (`Name`, `Description`, etc.) is either `Set` or `NotSet`:
///
/// ```text
/// CommandDefinitionBuilder<NotSet, NotSet, NotSet, NotSet, NotSet, NotSet, NotSet> // Initial
///   .name(".test") → CommandDefinitionBuilder<Set, NotSet, NotSet, NotSet, NotSet, NotSet, NotSet>
///   .description("Test") → CommandDefinitionBuilder<Set, Set, NotSet, NotSet, NotSet, NotSet, NotSet>
///   .output_schema(Kind::String) → CommandDefinitionBuilder<Set, Set, NotSet, NotSet, NotSet, NotSet, Set>
///   .end() // OK - requires Name, Description, and Schema to be Set
/// ```
///
/// The `build()` method is only available when ALL type parameters are `Set`:
///
/// ```text
/// impl CommandDefinitionBuilder<Set, Set, Set, Set, Set, Set, Set> {
///   pub fn build(self) -> CommandDefinition { ... }
/// }
/// ```
///
/// The output schema is a type-state parameter rather than an optional setter because every
/// command must declare one (FR-SCHEMA-1): a builder without it has no `end()` or `build()`.
///
/// **Trade-off:** More complex type signatures, but catches errors at compile time instead
/// of runtime. This is a **good trade-off** for domain objects where invalid states
/// should be impossible.
///
#[ derive( Debug ) ]
pub struct CommandDefinitionBuilder< Name, Description, Namespace, Hint, Status, Version, Schema >
{
  pub( super ) name : Option< String >,
  pub( super ) description : Option< String >,
  pub( super ) namespace : Option< String >,
  pub( super ) hint : Option< String >,
  pub( super ) status : Option< String >,
  pub( super ) version : Option< String >,
  pub( super ) arguments : Vec< ArgumentDefinition >,
  pub( super ) routine_link : Option< String >,
  pub( super ) tags : Vec< String >,
  pub( super ) aliases : Vec< String >,
  pub( super ) permissions : Vec< String >,
  pub( super ) idempotent : bool,
  pub( super ) deprecation_message : String,
  pub( super ) http_method_hint : String,
  pub( super ) examples : Vec< String >,
  pub( super ) auto_help_enabled : bool,
  pub( super ) category : String,
  pub( super ) short_desc : String,
  pub( super ) hidden_from_list : bool,
  pub( super ) priority : i32,
  pub( super ) group : String,
  pub( super ) show_version_in_help : bool,
  pub( super ) output_schema : Option< OutputSchema >,
  pub( super ) error_schema : ErrorSchema,
  pub( super ) effect : Option< Effect >,
  pub( super ) surfaces : Vec< String >,
  pub( super ) annotations : BTreeMap< String, String >,
  _marker : PhantomData< ( Name, Description, Namespace, Hint, Status, Version, Schema ) >,
}

impl Default for CommandDefinitionBuilder< NotSet, NotSet, NotSet, NotSet, NotSet, NotSet, NotSet >
{
  fn default() -> Self
  {
    Self::new()
  }
}

// Start with all required fields NotSet
impl CommandDefinitionBuilder< NotSet, NotSet, NotSet, NotSet, NotSet, NotSet, NotSet >
{
  /// Create a new builder with all required fields unset
  pub fn new() -> Self
  {
    Self
    {
      name : None,
      description : None,
      namespace : None,
      hint : None,
      status : None,
      version : None,
      arguments : vec![],
      routine_link : None,
      tags : vec![],
      aliases : vec![],
      permissions : vec![],
      idempotent : false,
      deprecation_message : String::new(),
      http_method_hint : String::new(),
      examples : vec![],
      auto_help_enabled : true, // Default to true - help is mandatory
      category : String::new(),
      short_desc : String::new(),
      hidden_from_list : false,
      priority : 0,
      group : String::new(),
      show_version_in_help : true,
      output_schema : None,
      error_schema : ErrorSchema::default(),
      effect : None,
      surfaces : Vec::new(),
      annotations : BTreeMap::new(),
      _marker : PhantomData,
    }
  }
}

impl< Name, Desc, Ns, Hint, Status, Version, Schema >
  CommandDefinitionBuilder< Name, Desc, Ns, Hint, Status, Version, Schema >
{
  /// Moves every field into a builder with different type-state markers, so each transition
  /// below states only the one field it sets.
  fn retype< Name2, Desc2, Ns2, Hint2, Status2, Version2, Schema2 >( self )
    -> CommandDefinitionBuilder< Name2, Desc2, Ns2, Hint2, Status2, Version2, Schema2 >
  {
    CommandDefinitionBuilder
    {
      name : self.name,
      description : self.description,
      namespace : self.namespace,
      hint : self.hint,
      status : self.status,
      version : self.version,
      arguments : self.arguments,
      routine_link : self.routine_link,
      tags : self.tags,
      aliases : self.aliases,
      permissions : self.permissions,
      idempotent : self.idempotent,
      deprecation_message : self.deprecation_message,
      http_method_hint : self.http_method_hint,
      examples : self.examples,
      auto_help_enabled : self.auto_help_enabled,
      category : self.category,
      short_desc : self.short_desc,
      hidden_from_list : self.hidden_from_list,
      priority : self.priority,
      group : self.group,
      show_version_in_help : self.show_version_in_help,
      output_schema : self.output_schema,
      error_schema : self.error_schema,
      effect : self.effect,
      surfaces : self.surfaces,
      annotations : self.annotations,
      _marker : PhantomData,
    }
  }
}

// Method to set name (transitions Name from NotSet to Set)
impl< Desc, Ns, Hint, Status, Version, Schema >
  CommandDefinitionBuilder< NotSet, Desc, Ns, Hint, Status, Version, Schema >
{
  /// Sets the command name (required field).
  ///
  /// This method transitions the `Name` type parameter from `NotSet` to `Set`,
  /// ensuring compile-time tracking of this required field.
  ///
  /// # Examples
  /// ```
  /// use unilang::data::CommandDefinition;
  ///
  /// let builder = CommandDefinition::former()
  ///     .name(".my_command");
  /// ```
  pub fn name( self, name : impl Into< String > )
    -> CommandDefinitionBuilder< Set, Desc, Ns, Hint, Status, Version, Schema >
  {
    let mut next = self.retype();
    next.name = Some( name.into() );
    next
  }
}

// Method to set description (transitions Description from NotSet to Set)
impl< Name, Ns, Hint, Status, Version, Schema >
  CommandDefinitionBuilder< Name, NotSet, Ns, Hint, Status, Version, Schema >
{
  /// Sets the command description (required field).
  ///
  /// This method transitions the `Description` type parameter from `NotSet` to `Set`.
  pub fn description( self, description : impl Into< String > )
    -> CommandDefinitionBuilder< Name, Set, Ns, Hint, Status, Version, Schema >
  {
    let mut next = self.retype();
    next.description = Some( description.into() );
    next
  }
}

// Method to set namespace (transitions Namespace from NotSet to Set)
impl< Name, Desc, Hint, Status, Version, Schema >
  CommandDefinitionBuilder< Name, Desc, NotSet, Hint, Status, Version, Schema >
{
  /// Sets the command namespace (required field).
  ///
  /// Use empty string `""` for global namespace commands.
  pub fn namespace( self, namespace : impl Into< String > )
    -> CommandDefinitionBuilder< Name, Desc, Set, Hint, Status, Version, Schema >
  {
    let mut next = self.retype();
    next.namespace = Some( namespace.into() );
    next
  }
}

// Method to set hint (transitions Hint from NotSet to Set)
impl< Name, Desc, Ns, Status, Version, Schema >
  CommandDefinitionBuilder< Name, Desc, Ns, NotSet, Status, Version, Schema >
{
  /// Sets the command hint (required field).
  ///
  /// A short hint shown in help text.
  pub fn hint( self, hint : impl Into< String > )
    -> CommandDefinitionBuilder< Name, Desc, Ns, Set, Status, Version, Schema >
  {
    let mut next = self.retype();
    next.hint = Some( hint.into() );
    next
  }
}

// Method to set status (transitions Status from NotSet to Set)
impl< Name, Desc, Ns, Hint, Version, Schema >
  CommandDefinitionBuilder< Name, Desc, Ns, Hint, NotSet, Version, Schema >
{
  /// Sets the command status (required field).
  ///
  /// Common values: `"stable"`, `"beta"`, `"experimental"`, `"deprecated"`.
  pub fn status( self, status : impl Into< String > )
    -> CommandDefinitionBuilder< Name, Desc, Ns, Hint, Set, Version, Schema >
  {
    let mut next = self.retype();
    next.status = Some( status.into() );
    next
  }
}

// Method to set version (transitions Version from NotSet to Set)
impl< Name, Desc, Ns, Hint, Status, Schema >
  CommandDefinitionBuilder< Name, Desc, Ns, Hint, Status, NotSet, Schema >
{
  /// Sets the command version (required field).
  ///
  /// Typically follows semantic versioning (e.g., `"1.0.0"`).
  pub fn version( self, version : impl Into< String > )
    -> CommandDefinitionBuilder< Name, Desc, Ns, Hint, Status, Set, Schema >
  {
    let mut next = self.retype();
    next.version = Some( version.into() );
    next
  }
}

// Method to set the output schema (transitions Schema from NotSet to Set)
impl< Name, Desc, Ns, Hint, Status, Version >
  CommandDefinitionBuilder< Name, Desc, Ns, Hint, Status, Version, NotSet >
{
  /// Sets the output schema (required field, FR-SCHEMA-1).
  ///
  /// Takes anything convertible into `OutputSchema`, so a bare `Kind` works for a plain
  /// result. Neither `end()` nor `build()` exists until this is called.
  ///
  /// # Examples
  /// ```
  /// use unilang::data::{ CommandDefinition, FieldDefinition, Kind, OutputSchema };
  ///
  /// let greet = CommandDefinition::former()
  ///   .name( ".greet" )
  ///   .description( "Greets the user" )
  ///   .output_schema( Kind::String )
  ///   .end();
  /// assert_eq!( greet.output_schema().kind, Kind::String );
  ///
  /// let status = CommandDefinition::former()
  ///   .name( ".status" )
  ///   .description( "Reports service status" )
  ///   .output_schema( OutputSchema::new( Kind::Record( vec![
  ///     FieldDefinition::new( "healthy", Kind::Boolean ).with_description( "Every check passed" ),
  ///   ])))
  ///   .end();
  /// assert_eq!( status.output_schema().kind.to_string(), "Record(healthy:Boolean)" );
  /// ```
  pub fn output_schema( self, output_schema : impl Into< OutputSchema > )
    -> CommandDefinitionBuilder< Name, Desc, Ns, Hint, Status, Version, Set >
  {
    let mut next = self.retype();
    next.output_schema = Some( output_schema.into() );
    next
  }
}
