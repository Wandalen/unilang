//! Test Suite: Multi-Module YAML Conflict Detection
//!
//! Validates that MultiYamlAggregator correctly detects (and doesn't false-positive)
//! command name conflicts when aggregating multiple YAML files.
//!
//! ## FR Coverage
//! - FR-REG-3 / FT-5 (spec 01): multi-YAML conflict detection returns error for duplicate names
//!
//! ## Test Coverage
//! - No conflicts when commands are different
//! - Conflicts detected when commands are identical
//! - Module prefixes prevent conflicts
//! - Global prefixes work correctly
//! - Regression test for "example" placeholder bug

use unilang::multi_yaml::{ MultiYamlAggregator, AggregationConfig, ModuleConfig, ConflictResolutionStrategy, NamespaceIsolation };
use std::path::PathBuf;
use std::collections::HashMap;
use std::fs;
use std::io::Write;

/// Helper function to create temporary YAML file
fn create_temp_yaml( name: &str, content: &str ) -> PathBuf
{
  let temp_dir = std::env::temp_dir();
  let file_path = temp_dir.join( format!( "unilang_test_{}_{}.yaml", name, std::process::id() ) );
  let mut file = fs::File::create( &file_path ).expect( "Failed to create temp file" );
  file.write_all( content.as_bytes() ).expect( "Failed to write temp file" );
  file_path
}

/// Helper function to cleanup temporary YAML file
fn cleanup_temp_yaml( path: &PathBuf )
{
  let _ = fs::remove_file( path );
}

/// Test: No conflicts when modules have different commands
///
/// Module A: `.foo`, Module B: `.bar`
/// Expected: Zero conflicts detected
#[ test ]
fn test_no_conflict_different_commands()
{
  let yaml_a = r#"
- name: ".foo"
  namespace: ""
  description: "Command foo"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let yaml_b = r#"
- name: ".bar"
  namespace: ""
  description: "Command bar"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  // Create temporary YAML files
  let file_a = create_temp_yaml( "module_a", yaml_a );
  let file_b = create_temp_yaml( "module_b", yaml_b );

  let config = AggregationConfig
  {
    base_dir: std::env::temp_dir(),
    modules: vec!
    [
      ModuleConfig
      {
        name: "module_a".to_string(),
        yaml_path: file_a.to_string_lossy().to_string(),
        prefix: None,
        enabled: true,
      },
      ModuleConfig
      {
        name: "module_b".to_string(),
        yaml_path: file_b.to_string_lossy().to_string(),
        prefix: None,
        enabled: true,
      },
    ],
    global_prefix: None,
    detect_conflicts: true,
    env_overrides: HashMap::new(),
    conflict_resolution: ConflictResolutionStrategy::Fail,
    auto_discovery: false,
    discovery_patterns: vec![],
    namespace_isolation: NamespaceIsolation
    {
      enabled: false,
      separator: ".".to_string(),
      strict_mode: false,
    },
  };

  let mut aggregator = MultiYamlAggregator::new( config );

  // Load YAML files
  aggregator.load_yaml_files().expect( "Failed to load YAML files" );

  // Run conflict detection
  aggregator.detect_conflicts().expect( "every module's YAML is loaded and valid" );

  // Verify no conflicts
  assert_eq!( aggregator.conflicts().len(), 0, "Expected no conflicts between .foo and .bar" );

  // Cleanup
  cleanup_temp_yaml( &file_a );
  cleanup_temp_yaml( &file_b );
}

/// FT-5: Multi-YAML conflict detection returns error for duplicate names.
///
/// Module A: `.foo`, Module B: `.foo`
/// Expected: One conflict detected
// test_kind: ft_spec(FT-5)  [feature/01_command_registry]
#[ test ]
fn test_conflict_same_command_name()
{
  let yaml_a = r#"
- name: ".foo"
  namespace: ""
  description: "Command foo from module A"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let yaml_b = r#"
- name: ".foo"
  namespace: ""
  description: "Command foo from module B"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let config = AggregationConfig
  {
    base_dir: PathBuf::from( "." ),
    modules: vec!
    [
      ModuleConfig
      {
        name: "module_a".to_string(),
        yaml_path: "a.yaml".to_string(),
        prefix: None,
        enabled: true,
      },
      ModuleConfig
      {
        name: "module_b".to_string(),
        yaml_path: "b.yaml".to_string(),
        prefix: None,
        enabled: true,
      },
    ],
    global_prefix: None,
    detect_conflicts: true,
    env_overrides: HashMap::new(),
    conflict_resolution: ConflictResolutionStrategy::Fail,
    auto_discovery: false,
    discovery_patterns: vec![],
    namespace_isolation: NamespaceIsolation
    {
      enabled: false,
      separator: ".".to_string(),
      strict_mode: false,
    },
  };

  let mut aggregator = MultiYamlAggregator::new( config );
  aggregator.yaml_files_mut().insert( "module_a".to_string(), yaml_a.to_string() );
  aggregator.yaml_files_mut().insert( "module_b".to_string(), yaml_b.to_string() );

  aggregator.detect_conflicts().expect( "every module's YAML is loaded and valid" );

  // Verify conflict detected
  assert_eq!( aggregator.conflicts().len(), 1, "Expected one conflict for duplicate .foo" );

  let conflict = &aggregator.conflicts()[0];
  assert_eq!( conflict.command_name, ".foo" );
  assert_eq!( conflict.modules.len(), 2 );
  assert!( conflict.modules.contains( &"module_a".to_string() ) );
  assert!( conflict.modules.contains( &"module_b".to_string() ) );
}

/// Test: Module prefix prevents conflicts
///
/// Module A: `.foo` (no prefix) → `.foo`
/// Module B: `.foo` (prefix "pr") → `.pr.foo`
/// Expected: Zero conflicts (different final names)
#[ test ]
fn test_prefix_prevents_conflict()
{
  let yaml_a = r#"
- name: ".foo"
  namespace: ""
  description: "Command foo"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let yaml_b = r#"
- name: ".foo"
  namespace: ""
  description: "Command foo with prefix"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let config = AggregationConfig
  {
    base_dir: PathBuf::from( "." ),
    modules: vec!
    [
      ModuleConfig
      {
        name: "module_a".to_string(),
        yaml_path: "a.yaml".to_string(),
        prefix: None,  // No prefix
        enabled: true,
      },
      ModuleConfig
      {
        name: "module_b".to_string(),
        yaml_path: "b.yaml".to_string(),
        prefix: Some( "pr".to_string() ),  // Prefix applied
        enabled: true,
      },
    ],
    global_prefix: None,
    detect_conflicts: true,
    env_overrides: HashMap::new(),
    conflict_resolution: ConflictResolutionStrategy::Fail,
    auto_discovery: false,
    discovery_patterns: vec![],
    namespace_isolation: NamespaceIsolation
    {
      enabled: false,
      separator: ".".to_string(),
      strict_mode: false,
    },
  };

  let mut aggregator = MultiYamlAggregator::new( config );
  aggregator.yaml_files_mut().insert( "module_a".to_string(), yaml_a.to_string() );
  aggregator.yaml_files_mut().insert( "module_b".to_string(), yaml_b.to_string() );

  aggregator.detect_conflicts().expect( "every module's YAML is loaded and valid" );

  // Verify no conflicts (.foo vs .pr.foo are different)
  assert_eq!( aggregator.conflicts().len(), 0,
    "Expected no conflicts: .foo and .pr.foo are different commands" );
}

/// Test: Regression test for "example" placeholder bug
///
/// This is the actual bug we're fixing: get_module_base_commands()
/// was returning vec!["example"] for all modules, causing false positives.
///
/// Module A: `.review`, Module B: `.list`
/// Old behavior: Both return "example" → false conflict
/// New behavior: Parse actual YAMLs → no conflict
#[ test ]
fn test_placeholder_regression()
{
  let yaml_review = r#"
- name: ".review"
  namespace: ""
  description: "Review command"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let yaml_list = r#"
- name: ".list"
  namespace: ""
  description: "List command"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let config = AggregationConfig
  {
    base_dir: PathBuf::from( "." ),
    modules: vec!
    [
      ModuleConfig
      {
        name: "wip".to_string(),
        yaml_path: "wip.yaml".to_string(),
        prefix: None,
        enabled: true,
      },
      ModuleConfig
      {
        name: "pr_review_workflow".to_string(),
        yaml_path: "pr_review.yaml".to_string(),
        prefix: Some( "pr".to_string() ),
        enabled: true,
      },
    ],
    global_prefix: None,
    detect_conflicts: true,
    env_overrides: HashMap::new(),
    conflict_resolution: ConflictResolutionStrategy::Fail,
    auto_discovery: false,
    discovery_patterns: vec![],
    namespace_isolation: NamespaceIsolation
    {
      enabled: false,
      separator: ".".to_string(),
      strict_mode: false,
    },
  };

  let mut aggregator = MultiYamlAggregator::new( config );
  aggregator.yaml_files_mut().insert( "wip".to_string(), yaml_list.to_string() );
  aggregator.yaml_files_mut().insert( "pr_review_workflow".to_string(), yaml_review.to_string() );

  aggregator.detect_conflicts().expect( "every module's YAML is loaded and valid" );

  // With placeholder: Would incorrectly detect "example" conflict
  // With fix: Correctly detects no conflicts (.list vs .pr.review)
  assert_eq!( aggregator.conflicts().len(), 0,
    "Regression: Placeholder was returning 'example' for all modules" );
}

/// Test: Real wip + pr_review_workflow integration scenario
///
/// Uses actual command names from the two projects:
/// - wip: `.prs`, `.prs.list`, `.orgs`, etc.
/// - pr_review_workflow: `.review`, `.workflow.generate` (with "pr" prefix)
///
/// Expected: Zero conflicts
#[ test ]
fn test_real_wip_integration()
{
  let wip_yaml = r#"
- name: ".prs"
  namespace: ""
  description: "PR commands help"
  output_schema:
    kind: String
  arguments: []
  examples: []
- name: ".prs.list"
  namespace: ""
  description: "List PRs"
  output_schema:
    kind: String
  arguments: []
  examples: []
- name: ".orgs"
  namespace: ""
  description: "Org commands help"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let pr_review_yaml = r#"
- name: ".review"
  namespace: ""
  description: "Execute PR review"
  output_schema:
    kind: String
  arguments: []
  examples: []
- name: ".workflow.generate"
  namespace: ""
  description: "Generate workflow"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let config = AggregationConfig
  {
    base_dir: PathBuf::from( "." ),
    modules: vec!
    [
      ModuleConfig
      {
        name: "wip".to_string(),
        yaml_path: "wip.commands.yaml".to_string(),
        prefix: None,
        enabled: true,
      },
      ModuleConfig
      {
        name: "pr_review_workflow".to_string(),
        yaml_path: "pr_review.commands.yaml".to_string(),
        prefix: Some( "pr".to_string() ),  // Commands become .pr.review, .pr.workflow.generate
        enabled: true,
      },
    ],
    global_prefix: None,
    detect_conflicts: true,
    env_overrides: HashMap::new(),
    conflict_resolution: ConflictResolutionStrategy::Fail,
    auto_discovery: false,
    discovery_patterns: vec![],
    namespace_isolation: NamespaceIsolation
    {
      enabled: false,
      separator: ".".to_string(),
      strict_mode: false,
    },
  };

  let mut aggregator = MultiYamlAggregator::new( config );
  aggregator.yaml_files_mut().insert( "wip".to_string(), wip_yaml.to_string() );
  aggregator.yaml_files_mut().insert( "pr_review_workflow".to_string(), pr_review_yaml.to_string() );

  aggregator.detect_conflicts().expect( "every module's YAML is loaded and valid" );

  // Verify no conflicts in real integration scenario
  assert_eq!( aggregator.conflicts().len(), 0,
    "Real integration should have zero conflicts:\n\
     wip: .prs, .prs.list, .orgs\n\
     pr_review_workflow: .pr.review, .pr.workflow.generate" );
}

/// FT-16: Build-time validation rejects manifest with duplicate command names.
///
/// A YAML manifest containing two command entries that both resolve to full name
/// `.dup.command` must produce a build error showing both occurrences; the build must
/// not silently keep only one definition. This is exercised at the registry level via
/// `MultiYamlAggregator::detect_conflicts()`, the mechanism `build.rs` invokes to catch
/// duplicate command names across aggregated YAML manifests before code generation.
// test_kind: ft_spec(FT-16)  [feature/01_command_registry]
#[ test ]
fn test_ft16_build_time_validation_rejects_duplicate_manifest_command_names()
{
  let yaml_a = r#"
- name: ".dup.command"
  namespace: ""
  description: "First occurrence of .dup.command"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let yaml_b = r#"
- name: ".dup.command"
  namespace: ""
  description: "Second occurrence of .dup.command"
  output_schema:
    kind: String
  arguments: []
  examples: []
"#;

  let config = AggregationConfig
  {
    base_dir: PathBuf::from( "." ),
    modules: vec!
    [
      ModuleConfig
      {
        name: "manifest_a".to_string(),
        yaml_path: "manifest_a.yaml".to_string(),
        prefix: None,
        enabled: true,
      },
      ModuleConfig
      {
        name: "manifest_b".to_string(),
        yaml_path: "manifest_b.yaml".to_string(),
        prefix: None,
        enabled: true,
      },
    ],
    global_prefix: None,
    detect_conflicts: true,
    env_overrides: HashMap::new(),
    conflict_resolution: ConflictResolutionStrategy::Fail,
    auto_discovery: false,
    discovery_patterns: vec![],
    namespace_isolation: NamespaceIsolation
    {
      enabled: false,
      separator: ".".to_string(),
      strict_mode: false,
    },
  };

  let mut aggregator = MultiYamlAggregator::new( config );
  aggregator.yaml_files_mut().insert( "manifest_a".to_string(), yaml_a.to_string() );
  aggregator.yaml_files_mut().insert( "manifest_b".to_string(), yaml_b.to_string() );

  aggregator.detect_conflicts().expect( "every module's YAML is loaded and valid" );

  // Build-time validation must surface the duplicate, not silently keep only one definition
  assert_eq!(
    aggregator.conflicts().len(), 1,
    "Expected exactly one conflict for duplicate '.dup.command' across two manifests"
  );

  let conflict = &aggregator.conflicts()[0];
  assert_eq!( conflict.command_name, ".dup.command" );
  assert_eq!(
    conflict.modules.len(), 2,
    "Conflict must show both occurrences of '.dup.command', not silently deduplicate"
  );
  assert!( conflict.modules.contains( &"manifest_a".to_string() ) );
  assert!( conflict.modules.contains( &"manifest_b".to_string() ) );
}

/// Conflict detection fails, naming the module, when a module's YAML isn't loaded yet or doesn't
/// load as commands (BUG-127): the empty command list it used to assume reported such a module
/// conflict-free, whatever it declared.
#[ test ]
fn detect_conflicts_fails_on_a_module_that_does_not_load()
{
  let broken = create_temp_yaml( "module_broken", "- name: [unclosed\n" );
  let config = AggregationConfig
  {
    base_dir : std::env::temp_dir(),
    modules : vec![ ModuleConfig { name : "broken".to_string(), yaml_path : broken.to_string_lossy().to_string(), prefix : None, enabled : true } ],
    detect_conflicts : true,
    ..AggregationConfig::default()
  };
  let mut aggregator = MultiYamlAggregator::new( config );

  let unloaded = aggregator.detect_conflicts().expect_err( "nothing is loaded yet" ).to_string();
  assert!( unloaded.contains( "module 'broken': its YAML isn't loaded" ), "{unloaded}" );

  aggregator.load_yaml_files().expect( "the file reads" );
  let unparseable = aggregator.detect_conflicts().expect_err( "the YAML doesn't parse" ).to_string();
  assert!( unparseable.contains( &format!( "module 'broken': can't load {}: ", broken.display() ) ), "{unparseable}" );

  cleanup_temp_yaml( &broken );
}
