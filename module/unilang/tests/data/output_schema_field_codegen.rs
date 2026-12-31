// BUG-145 task/unilang/bug/145_aggregated_registry_source_does_not_compile.md — these checks grep the generated text; none compiles it
// BUG-146 task/unilang/bug/146_aggregator_drops_validation_rules.md — no manifest here declares a validation rule
//!
//! # `output_schema` Field Code Generation Tests
//!
//! ## What This Tests
//!
//! That `MultiYamlAggregator::generate_static_registry_source()` emits an
//! `output_schema: <CONST>,` line backed by a `StaticOutputSchema` struct-literal const for
//! every command loaded from YAML, whose kind is one `Kind::static_expr()` expression —
//! records as `StaticKind::Record( &[ StaticFieldDefinition { … } ] )`, list items and map
//! keys and values as declared — and that YAML without a schema never reaches codegen.
//!
//! ## Why This Matters
//!
//! `src/multi_yaml/aggregator/codegen.rs::generate_command_definition_body()` emits one
//! `content.push_str(...)` line per `StaticCommandDefinition` field in a fixed order. These
//! tests pin the exact text of the schema const; `tests/build/generated_source_round_trip.rs`
//! compiles the whole generated file and compares what it reads back with the runtime
//! loader, which catches what text checks can't: a missing import, a field left at its
//! default.
//!
//! ## Failure Interpretation
//!
//! - `aggregator_rejects_yaml_without_output_schema` fails: a schemaless command got past
//!   `process_yaml_files()`, so codegen would have to invent a schema for it.
//! - `codegen_emits_scalar_output_schema` fails: `generate_output_schema_const()` changed the
//!   const's name or shape — check `src/multi_yaml/aggregator/codegen.rs`.
//! - `codegen_emits_record_output_schema_with_fields`, `codegen_emits_list_of_records_output_schema`
//!   or `codegen_preserves_map_key_and_value_kind` fails: `Kind::static_expr()` in
//!   `src/data/kind.rs` lost or reshaped a nested kind — a record's fields, a list's item, a
//!   map's key or value.

use unilang::multi_yaml::{ MultiYamlAggregator, AggregationConfig, ModuleConfig, ConflictResolutionStrategy, NamespaceIsolation };
use std::path::PathBuf;
use std::collections::HashMap;

fn aggregator_with_yaml( yaml : &str ) -> MultiYamlAggregator
{
  let config = AggregationConfig
  {
    base_dir : PathBuf::from( "." ),
    modules : vec![ ModuleConfig
    {
      name : "test_mod".to_string(),
      yaml_path : "unused.yaml".to_string(),
      prefix : None,
      enabled : true,
    } ],
    global_prefix : None,
    detect_conflicts : true,
    env_overrides : HashMap::new(),
    conflict_resolution : ConflictResolutionStrategy::Fail,
    auto_discovery : false,
    discovery_patterns : vec![],
    namespace_isolation : NamespaceIsolation { enabled : true, separator : ".".to_string(), strict_mode : false },
  };

  let mut aggregator = MultiYamlAggregator::new( config );
  aggregator.yaml_files_mut().insert( "test_mod".to_string(), yaml.to_string() );
  aggregator
}

fn aggregator_from_yaml( yaml : &str ) -> MultiYamlAggregator
{
  let mut aggregator = aggregator_with_yaml( yaml );
  aggregator.process_yaml_files().expect( "inline test YAML should parse" );
  aggregator
}

#[ test ]
fn aggregator_rejects_yaml_without_output_schema()
{
  let yaml = r#"---
- name: ".no_schema"
  namespace: ""
  description: "A command with no output_schema"
"#;

  let error = aggregator_with_yaml( yaml ).process_yaml_files().expect_err( "a command with no output_schema must not load" ).to_string();
  assert!( error.contains( ".no_schema" ) && error.contains( "output_schema" ), "error must name the command and the field, got: {error}" );
}

#[ test ]
fn codegen_emits_scalar_output_schema()
{
  let yaml = r#"---
- name: ".scalar_schema"
  namespace: ""
  description: "A command with a bare scalar output_schema"
  hint: ""
  arguments: []
  routine_link: null
  status: "stable"
  version: "1.0.0"
  tags: []
  aliases: []
  permissions: []
  idempotent: true
  deprecation_message: ""
  http_method_hint: ""
  examples: []
  output_schema:
    kind: "Integer"
    description: "the computed total"
    fields: []
"#;

  let source = aggregator_from_yaml( yaml ).generate_static_registry_source();

  assert!( source.contains( "output_schema: _SCALAR_SCHEMA_OUTPUT_SCHEMA," ), "declared output_schema should generate a reference to its const, got:\n{source}" );
  assert!
  (
    source.contains
    (
      "const _SCALAR_SCHEMA_OUTPUT_SCHEMA: ::unilang::static_data::StaticOutputSchema = ::unilang::static_data::StaticOutputSchema \
       { kind : ::unilang::static_data::StaticKind::Integer, description : \"the computed total\", sensitive : false };"
    ),
    "the schema const must carry the kind, description and sensitivity as declared, got:\n{source}"
  );
}

#[ test ]
fn codegen_emits_record_output_schema_with_fields()
{
  let yaml = r#"---
- name: ".record_schema"
  namespace: ""
  description: "A command with a record-shaped output_schema"
  hint: ""
  arguments: []
  routine_link: null
  status: "stable"
  version: "1.0.0"
  tags: []
  aliases: []
  permissions: []
  idempotent: true
  deprecation_message: ""
  http_method_hint: ""
  examples: []
  output_schema:
    kind: "Object"
    description: "a user record"
    fields:
      - name: "id"
        kind: "String"
        description: "the record id"
        optional: false
      - name: "nickname"
        kind: "String"
        description: ""
        optional: true
"#;

  let source = aggregator_from_yaml( yaml ).generate_static_registry_source();

  let record = "::unilang::static_data::StaticKind::Record( &[ \
    ::unilang::static_data::StaticFieldDefinition { name : \"id\", kind : ::unilang::static_data::StaticKind::String, description : \"the record id\", optional : false, sensitive : false }, \
    ::unilang::static_data::StaticFieldDefinition { name : \"nickname\", kind : ::unilang::static_data::StaticKind::String, description : \"\", optional : true, sensitive : false } ] )";
  assert!
  (
    source.contains( &format!( "StaticOutputSchema {{ kind : {record}, description : \"a user record\", sensitive : false }}" ) ),
    "an Object with fields must codegen as one Record of exactly those fields, got:\n{source}"
  );
}

#[ test ]
fn codegen_emits_list_of_records_output_schema()
{
  let yaml = r#"---
- name: ".list_of_records_schema"
  namespace: ""
  description: "A command whose output is a list of per-project rows"
  hint: ""
  arguments: []
  routine_link: null
  status: "stable"
  version: "1.0.0"
  tags: []
  aliases: []
  permissions: []
  idempotent: true
  deprecation_message: ""
  http_method_hint: ""
  examples: []
  output_schema:
    kind: "List(Object)"
    description: "one row per project"
    fields:
      - name: "display_path"
        kind: "String"
        description: "decoded project path"
        optional: false
      - name: "conversations"
        kind: "Integer"
        description: "root conversation count"
        optional: false
"#;

  let source = aggregator_from_yaml( yaml ).generate_static_registry_source();

  // A list's item kind must survive codegen: an earlier generator discarded it and wrote
  // StaticKind::String whatever the YAML declared.
  assert!
  (
    source.contains
    (
      "kind : ::unilang::static_data::StaticKind::List( &::unilang::static_data::StaticKind::Record( &[ \
       ::unilang::static_data::StaticFieldDefinition { name : \"display_path\", kind : ::unilang::static_data::StaticKind::String, description : \"decoded project path\", optional : false, sensitive : false }, \
       ::unilang::static_data::StaticFieldDefinition { name : \"conversations\", kind : ::unilang::static_data::StaticKind::Integer, description : \"root conversation count\", optional : false, sensitive : false } ] ), None )"
    ),
    "a List(Object) with fields must codegen as a List of that Record, got:\n{source}"
  );
}

#[ test ]
fn codegen_preserves_map_key_and_value_kind()
{
  // A map's key and value go through the same recursion as a list's item and once had the
  // same bug (both discarded, written as StaticKind::String), so they're pinned as well.
  let yaml = r#"---
- name: ".map_schema"
  namespace: ""
  description: "A command with a Map-shaped output_schema"
  hint: ""
  arguments: []
  routine_link: null
  status: "stable"
  version: "1.0.0"
  tags: []
  aliases: []
  permissions: []
  idempotent: true
  deprecation_message: ""
  http_method_hint: ""
  examples: []
  output_schema:
    kind: "Map(String,Integer)"
    description: "counts by label"
    fields: []
"#;

  let source = aggregator_from_yaml( yaml ).generate_static_registry_source();

  assert!
  (
    source.contains( "kind : ::unilang::static_data::StaticKind::Map( &::unilang::static_data::StaticKind::String, &::unilang::static_data::StaticKind::Integer, None, None )" ),
    "Map's key and value kinds must codegen as declared, got:\n{source}"
  );
}
