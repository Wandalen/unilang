//! Where a command is served: its path, from its name, and its method, from its effect.

use axum::http::Method;
use percent_encoding::percent_decode_str;
use unilang::data::{ CommandDefinition, Effect };

/// The command a request path names: `/video/cut` names `.video.cut`. Each segment is
/// percent-decoded on its own, so an encoded `/` can't join two; a path with an empty segment,
/// or a segment holding `.` or `/` once decoded, names nothing. So each command has exactly
/// one path, and one spelling of it, which a proxy matching paths can rely on.
pub( crate ) fn command_name( path : &str ) -> Option< String >
{
  let mut name = String::new();
  for segment in path.strip_prefix( '/' )?.split( '/' )
  {
    let segment = percent_decode_str( segment ).decode_utf8().ok()?;
    if segment.is_empty() || segment.contains( [ '.', '/' ] )
    {
      return None;
    }
    name.push( '.' );
    name.push_str( &segment );
  }
  Some( name )
}

/// The method a command is served on: GET for one declared read-only, POST for any other —
/// unless its `http_method_hint` names GET, POST, PUT, PATCH or DELETE (in any case), which is
/// used instead. A hint of GET counts only for a read-only command: browsers send GET across
/// sites without asking, and caches and crawlers repeat it, so it must never change anything.
pub( crate ) fn method( definition : &CommandDefinition ) -> Method
{
  let read_only = definition.effect() == Some( Effect::ReadOnly );
  let hint = definition.http_method_hint().trim();
  let hinted = [ Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE ]
    .into_iter()
    .find( | method | method.as_str().eq_ignore_ascii_case( hint ) );
  match hinted
  {
    Some( method ) if method != Method::GET || read_only => method,
    _ if read_only => Method::GET,
    _ => Method::POST,
  }
}

/// Whether a method's arguments come from the query string; the others' come from a JSON
/// body.
pub( crate ) fn takes_query( method : &Method ) -> bool
{
  *method == Method::GET || *method == Method::DELETE
}
