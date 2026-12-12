//!
//! # `output_schema` Field Code Generation Tests
//!
//! ## What This Tests
//!
//! That `MultiYamlAggregator::generate_static_registry_source()` emits a correct
//! `output_schema: Some( ... )` / `output_schema: None,` line for commands loaded from YAML,
//! including a `StaticOutputSchema` const with nested `StaticOutputFieldDefinition` entries
//! when the schema declares record fields.
//!
//! ## Why This Matters
//!
//! `src/multi_yaml/aggregator/codegen.rs::generate_command_definition_body()` emits one
//! `content.push_str(...)` line per `StaticCommandDefinition` field in a fixed order. A
//! generator that forgets a field produces code that still compiles (the field just silently
//! defaults) — unlike the `conversions.rs` destructure, nothing here forces a compile error,
//! so only a content-based test like this one catches a forgotten or malformed field.
//!
//! ## Failure Interpretation
//!
//! - `codegen_omits_output_schema_when_absent` fails: generator emitting `Some(...)` for a
//!   command that declared no `output_schema:` in YAML, or omitting the field outright.
//! - `codegen_emits_scalar_output_schema` fails: `generate_output_schema_const()` broken for
//!   the bare-scalar case — check `src/multi_yaml/aggregator/codegen.rs`.
//! - `codegen_emits_record_output_schema_with_fields` fails: nested field array generation
//!   broken, or const-naming collision with argument-side consts (see the `_OUT`-suffixed
//!   const-name-base rationale in `generate_output_schema_const`'s doc comment).
//! - `codegen_emits_list_of_records_output_schema` fails: `generate_kind_string()`'s
//!   `Kind::List`/`Kind::Map` recursion regressed back to discarding the item/key/value
//!   `Kind` and hardcoding `StaticKind::String` — check `src/multi_yaml/aggregator/codegen.rs`.

use unilang::multi_yaml::{ MultiYamlAggregator, AggregationConfig, ModuleConfig, ConflictResolutionStrategy, NamespaceIsolation };
use std::path::PathBuf;
use std::collections::HashMap;

fn aggregator_from_yaml( yaml : &str ) -> MultiYamlAggregator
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
  aggregator.process_yaml_files().expect( "inline test YAML should parse" );
  aggregator
}

#[ test ]
fn codegen_omits_output_schema_when_absent()
{
  let yaml = r#"---
- name: ".no_schema"
  namespace: ""
  description: "A command with no output_schema"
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
"#;

  let source = aggregator_from_yaml( yaml ).generate_static_registry_source();

  assert!( source.contains( "output_schema: None," ), "absent output_schema should generate `output_schema: None,`" );
  assert!( !source.contains( "output_schema: Some(" ), "absent output_schema must never generate a Some(...) line" );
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

  assert!( source.contains( "output_schema: Some(" ), "declared output_schema should generate a Some(...) reference" );
  assert!( source.contains( "StaticOutputSchema::new( StaticKind::Integer )" ), "schema kind should translate to StaticKind::Integer" );
  assert!( source.contains( "the computed total" ), "schema description should be emitted verbatim" );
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

  assert!( source.contains( "StaticOutputFieldDefinition" ), "record schema should emit StaticOutputFieldDefinition entries" );
  assert!( source.contains( "\"id\"" ), "field name 'id' should be emitted" );
  assert!( source.contains( "\"nickname\"" ), "field name 'nickname' should be emitted" );
  assert!( source.contains( ".with_optional( true )" ), "optional field should emit with_optional( true )" );
  assert!( source.contains( ".with_fields(" ), "record schema should wire the fields array into with_fields(...)" );
  assert!( source.contains( "StaticOutputSchema::new( StaticKind::Object )" ), "bare Object kind must codegen to StaticKind::Object, not be mismapped to StaticKind::JsonString" );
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

  // The item Kind (Object) must survive codegen — this is exactly the bug this test
  // guards against: generate_kind_string() previously discarded a List's item Kind
  // and hardcoded StaticKind::String regardless of what the YAML actually declared.
  assert!( source.contains( "StaticKind::List( &( StaticKind::Object ), None )" ), "List's item Kind must codegen as Object, not be discarded or substituted with String" );
  assert!( source.contains( "\"display_path\"" ), "field name 'display_path' should be emitted" );
  assert!( source.contains( "\"conversations\"" ), "field name 'conversations' should be emitted" );
}

#[ test ]
fn codegen_preserves_map_key_and_value_kind()
{
  // Map shares generate_kind_string's recursion with List and had the identical bug
  // (key/value Kind discarded, hardcoded to StaticKind::String) — pinned here even
  // though .projects itself needs List, not Map, since the fix touched both arms.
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

  assert!( source.contains( "StaticKind::Map( &( StaticKind::String ), &( StaticKind::Integer ), None, None )" ), "Map's key/value Kind must codegen as declared, not be discarded or substituted with String/String" );
}
