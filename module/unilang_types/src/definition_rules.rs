//! The rules a command definition must follow beyond reading, each with the one message it's
//! rejected in — applied by unilang's registration and by `unilang_build` to manifests, so a
//! definition the build compiles is one registration accepts, and a rejection reads the same
//! wherever it happens.
//!
//! Each rule returns `None` for a definition that follows it, or the problem naming the command
//! and argument. Name and namespace forms, the version and surfaces are checked when a
//! manifest is read (`CommandManifest`); the reserved parameter name by
//! `reserved_parameter_problem`.

use crate::argument_manifest::ArgumentAttributes;
use crate::kind::Kind;

/// Why `multiple: true` doesn't work with the argument's kind, if it doesn't: only a `List`
/// holds more than one value — any other kind keeps just the last one given.
///
/// `command` is the command's own name, as registration has always reported it.
///
/// # Examples
///
/// ```rust
/// use unilang_types::{ storage_problem, Kind };
///
/// let list : Kind = "List(String)".parse().unwrap();
/// assert!( storage_problem( ".tag", "labels", &list, true ).is_none() );
/// assert!( storage_problem( ".tag", "labels", &Kind::String, true ).unwrap().contains( "multiple:true" ) );
/// assert!( storage_problem( ".tag", "labels", &Kind::String, false ).is_none() );
/// ```
#[ must_use ]
pub fn storage_problem( command : &str, argument : &str, kind : &Kind, multiple : bool ) -> Option< String >
{
  if !multiple || matches!( kind, Kind::List( .. ) )
  {
    return None;
  }
  Some( format!(
    "Parameter '{argument}' in command '{command}' has multiple:true but storage type is {kind:?}. \
    Parameters accepting multiple values must use Kind::List storage to prevent data loss. \
    \n\nWithout List storage, multiple values silently overwrite each other instead of accumulating. \
    \n\nChange to: Kind::List( Box::new( Kind::String ), None ) or similar List variant."
  ))
}

/// Why the argument's kind is malformed, if it is (`Kind::structure_error`): an `Enum` with no
/// choice, a `Union` with one member, a `Record` with unnamed or repeated fields.
///
/// # Examples
///
/// ```rust
/// use unilang_types::{ argument_kind_problem, Kind };
///
/// let lone = Kind::Union( vec![ Kind::Integer ] );
/// assert!( argument_kind_problem( ".pick", "value", &lone ).unwrap().starts_with( "Command '.pick' argument 'value' has a malformed kind" ) );
/// assert!( argument_kind_problem( ".pick", "value", &Kind::Integer ).is_none() );
/// ```
#[ must_use ]
pub fn argument_kind_problem( full_name : &str, argument : &str, kind : &Kind ) -> Option< String >
{
  kind.structure_error().map( | problem | format!( "Command '{full_name}' argument '{argument}' has a malformed kind: {problem}" ) )
}

/// Why the output schema's kind is malformed, if it is (`Kind::output_kind_error`, FR-SCHEMA-5):
/// records must name their fields, every `Record` needs a field, every `Union` two members.
///
/// # Examples
///
/// ```rust
/// use unilang_types::{ output_schema_problem, Kind };
///
/// assert!( output_schema_problem( ".status", &Kind::Object ).unwrap().starts_with( "Command '.status' has a malformed output_schema" ) );
/// assert!( output_schema_problem( ".greet", &Kind::String ).is_none() );
/// ```
#[ must_use ]
pub fn output_schema_problem( full_name : &str, kind : &Kind ) -> Option< String >
{
  kind.output_kind_error().map( | problem | format!( "Command '{full_name}' has a malformed output_schema: {problem}" ) )
}

/// Why the argument's default can never be accepted, if it can't: an `Enum` default that isn't
/// one of its own choices would fail coercion every time it's used.
///
/// # Examples
///
/// ```rust
/// use unilang_types::{ enum_default_problem, ArgumentAttributes, Kind };
///
/// let format : Kind = "Enum(json,yaml)".parse().unwrap();
/// let attributes = | default : &str | ArgumentAttributes { optional : true, default : Some( default.into() ), ..Default::default() };
/// assert!( enum_default_problem( ".render", "format", &format, &attributes( "json" ) ).is_none() );
/// assert!( enum_default_problem( ".render", "format", &format, &attributes( "toml" ) ).unwrap().contains( "not among its enum choices" ) );
/// ```
#[ must_use ]
pub fn enum_default_problem( full_name : &str, argument : &str, kind : &Kind, attributes : &ArgumentAttributes ) -> Option< String >
{
  let ( Kind::Enum( choices ), Some( default ) ) = ( kind, &attributes.default ) else { return None };
  if choices.iter().any( | choice | choice == default )
  {
    return None;
  }
  Some( format!(
    "Parameter '{argument}' in command '{full_name}' declares default '{default}' which is not among its enum choices {choices:?}. \
    The default could never pass coercion. Add it to the choices or change the default."
  ))
}
