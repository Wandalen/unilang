// BUG-139 task/unilang/bug/139_kind_text_grammar_not_round_trip.md — the Display -> FromStr round-trip test below covers only a single-level Enum
//!
//! # `Kind` Serialize/Deserialize Asymmetry Regression-Pinning Tests
//!
//! ## What This Tests
//!
//! That `Kind`'s `Serialize` (derived, `#[serde(untagged)]`) and its `Deserialize`
//! (hand-written, via `FromStr` on a flat grammar string like `"Enum(a,b)"`) are genuinely
//! NOT inverses of each other, as documented in
//! `docs/invariant/007_kind_description_language.md`.
//!
//! ## Why This Matters
//!
//! Writing a `Kind` (or anything containing one, e.g. `ArgumentDefinition`, `OutputSchema`)
//! out via ordinary `serde_json::to_value`/`serde_yaml::to_string` does **not** round-trip
//! through the hand-written `FromStr`/`Deserialize` path: a unit variant serializes to JSON
//! `null`, and a tuple variant serializes to a bare JSON array — neither matches the
//! `FromStr`-compatible flat-string form (`"String"`, `"Enum(a,b)"`) that YAML authoring and
//! deserialization actually expect. This is a pre-existing, intentionally-NOT-fixed hazard
//! (fixing it would require either deriving `Deserialize` too, breaking YAML authoring's
//! flat-string grammar, or hand-writing `Serialize`, which is follow-on scope for
//! `unilang_schema_export`'s `kind_to_json_schema`). These tests pin *today's* behavior so:
//! - A future attempt to "fix" this by deriving `Deserialize` is caught here first, rather
//!   than silently breaking every YAML manifest that relies on the flat-string grammar.
//! - The invariant doc's claim stays mechanically checked instead of merely asserted in prose.
//!
//! ## Failure Interpretation
//!
//! - If a unit variant stops serializing to `null`, or a tuple variant stops serializing to
//!   a bare array: `Kind`'s `#[derive(Serialize)] #[serde(untagged)]` attribute changed —
//!   update `docs/invariant/007_kind_description_language.md` to match the new reality before
//!   touching these assertions.
//! - If `Kind::from_str` stops accepting the flat-string grammar: the hand-written
//!   `FromStr` impl in `src/data/kind.rs` regressed; YAML authoring is now broken.

use std::str::FromStr;
use unilang::data::Kind;

#[ test ]
fn unit_variant_serializes_to_null_not_to_its_name_string()
{
  let value = serde_json::to_value( Kind::String ).unwrap();

  assert_eq!( value, serde_json::Value::Null, "untagged unit variant serializes to JSON null, not the string \"String\"" );
  assert_ne!( value, serde_json::Value::String( "String".to_string() ) );
}

#[ test ]
fn enum_variant_serializes_to_a_bare_array_not_to_flat_string_grammar()
{
  let value = serde_json::to_value( Kind::Enum( vec![ "a".to_string(), "b".to_string() ] ) ).unwrap();

  assert_eq!( value, serde_json::json!( [ "a", "b" ] ), "untagged tuple variant serializes to a bare JSON array" );
  assert_ne!(
    value,
    serde_json::Value::String( "Enum(a,b)".to_string() ),
    "this is exactly the string FromStr expects — Serialize does NOT produce it"
  );
}

#[ test ]
fn from_str_accepts_the_flat_string_grammar_serialize_does_not_produce()
{
  // The flat-string grammar FromStr/YAML authoring actually relies on.
  assert_eq!( Kind::from_str( "String" ).unwrap(), Kind::String );
  assert_eq!(
    Kind::from_str( "Enum(a,b)" ).unwrap(),
    Kind::Enum( vec![ "a".to_string(), "b".to_string() ] )
  );

  // ... but Serialize's own output for the same values is not that string, confirming the
  // round-trip genuinely does not hold: encode-then-decode is not the identity function here.
  let unit_json = serde_json::to_value( Kind::String ).unwrap();
  assert!( serde_json::from_value::< String >( unit_json ).is_err(), "null cannot be parsed back as the string \"String\"" );
}

#[ test ]
fn display_impl_is_the_working_round_trip_partner_for_from_str()
{
  // `Display`/`Into<String>` — not `Serialize` — is the hand-written counterpart that
  // actually round-trips with `FromStr`, per the invariant doc's documented rule.
  let kind = Kind::Enum( vec![ "red".to_string(), "green".to_string() ] );
  let displayed = kind.to_string();
  let parsed = Kind::from_str( &displayed ).unwrap();

  assert_eq!( parsed, kind, "Display -> FromStr must round-trip even though Serialize -> Deserialize does not" );
}
