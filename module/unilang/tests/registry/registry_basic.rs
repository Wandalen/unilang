//! Basic integration test for registry integration functionality
//!
//! This test validates that the `CommandRegistry::from_static_commands()` method
//! works correctly and that both `CommandRegistry` and `StaticCommandRegistry`
//! implement the `CommandRegistryTrait` properly.
//!
//! ## FR Coverage
//! - FR-REG-1 (FT-1): static PHF registry lookup returns registered command
//! - FR-REG-8 (FT-7): `StaticCommandRegistry` and `CommandRegistry` return identical definitions


use unilang::registry::{ CommandRegistry, CommandRegistryTrait };
use unilang::static_data::{ StaticCommandDefinition, StaticCommandMap, StaticKind, StaticOutputSchema };
use phf::phf_map;

// Create a test static command map for testing (internal implementation)
const TEST_STATIC_COMMANDS_INTERNAL: phf::Map<&'static str, &'static StaticCommandDefinition> = phf_map! {
  ".test_static" => &StaticCommandDefinition {
    name: ".test_static",
    namespace: "",
    description: "Test static command",
    hint: "A test command",
    arguments: &[],
    routine_link: None,
    status: "active",
    version: "1.0.0",
    tags: &[],
    aliases: &[],
    permissions: &[],
    idempotent: false,
    deprecation_message: "",
    http_method_hint: "POST",
    examples: &[],
    auto_help_enabled: true,
    category: "",
    show_version_in_help: true,
    short_desc: "",
    hidden_from_list: false,
    priority: 0,
    group: "",
    output_schema: StaticOutputSchema::new(StaticKind::String),
    error_schema: &[],
    effect: None,
    surfaces: &[],
    annotations: &[],
  },
};

/// Public wrapper for test static commands
static TEST_STATIC_COMMANDS: StaticCommandMap = StaticCommandMap::from_phf_internal(&TEST_STATIC_COMMANDS_INTERNAL);

/// FR-REG-1 (FT-1): Static PHF registry lookup returns registered command
#[test]
fn test_command_registry_from_static_commands_basic() {
  // Test that CommandRegistry can be created from static commands
  let registry = CommandRegistry::from_static_commands(&TEST_STATIC_COMMANDS);

  // The registry should contain the test static command
  let all_commands = registry.commands();

  // Should have our test command (at least 1)
  assert!(!all_commands.is_empty(), "Registry should contain static commands");

  // Verify that the static command can be retrieved
  let cmd = registry.command(".test_static").expect("Test static command should exist");
  assert_eq!(cmd.name().to_string(), ".test_static", "Command name should match");
  assert_eq!(cmd.description().to_string(), "Test static command", "Command description should match");
}

/// Code that only reads commands takes either registry through `CommandRegistryTrait` — what
/// the trait's doc now claims, and all it claims.
///
/// ## Root Cause
///
/// The trait's doc said Pipeline, SemanticAnalyzer and Interpreter work with any registry
/// through it; that genericity was planned and never built — all three take the concrete
/// `CommandRegistry`.
///
/// ## Why Not Caught
///
/// No test or doc example used the trait generically; the only check cast one registry to
/// `&dyn CommandRegistryTrait`, which says nothing about its consumers.
///
/// ## Fix Applied
///
/// `src/registry/traits.rs` documents the trait as the read interface both registries
/// implement, names the concrete type the three components take, and shows generic use in a
/// compiled doc example.
///
/// ## Prevention
///
/// This test reads both registries through one generic function, so the claim the doc makes
/// is compiled.
///
/// ## Pitfall
///
/// An interface doc listing its consumers goes stale when they aren't migrated; compile the
/// claimed use instead of naming it.
// test_kind: bug_reproducer(BUG-144)
#[test]
fn registry_trait_serves_generic_readers() {
  fn lookup<R: CommandRegistryTrait>(registry: &R, name: &str) -> Option<String> {
    registry.command(name).map(|command| command.description().to_string())
  }

  let dynamic = CommandRegistry::new();
  let static_registry = unilang::registry::StaticCommandRegistry::from_commands(&TEST_STATIC_COMMANDS);

  assert!(lookup(&dynamic, ".help").is_some());
  assert_eq!(lookup(&static_registry, ".test_static").as_deref(), Some("Test static command"));
  assert!(lookup(&dynamic, ".test_static").is_none());
}

#[test]
fn test_command_registry_trait_implementation() {
  let registry = CommandRegistry::new();

  // Test that CommandRegistry implements CommandRegistryTrait
  let _: &dyn CommandRegistryTrait = &registry;

  // Test trait methods work
  let _commands = registry.commands();
  // Note: CommandRegistry may include global static commands, so we can't assume it's empty

  // Test that non-existent command returns None
  assert!(registry.command("nonexistent").is_none());
  assert!(registry.help_for_command("nonexistent").is_none());
}