//! Which browser pages may call: those on this machine and those allowed, not other sites'.

use axum::http::{ header, HeaderMap };

/// Whether a request may proceed, judged by its `Origin`: one without it — not sent by a
/// browser — may, as may a page on this machine (`localhost`, `127.0.0.1` or `[::1]`, on any
/// port) or from one of `allowed` (`https://app.example.com`, matched exactly). A page from
/// any other site may not, nor one reaching a local server through DNS rebinding, whose
/// `Origin` still names the site it came from.
///
/// # Examples
///
/// ```rust
/// use axum::http::HeaderMap;
/// use unilang_http::origin_allowed;
///
/// let mut headers = HeaderMap::new();
/// assert!( origin_allowed( &headers, &[] ) );
/// headers.insert( "origin", "http://localhost:5173".parse().unwrap() );
/// assert!( origin_allowed( &headers, &[] ) );
/// headers.insert( "origin", "https://app.example.com".parse().unwrap() );
/// assert!( !origin_allowed( &headers, &[] ) );
/// assert!( origin_allowed( &headers, &[ "https://app.example.com".to_string() ] ) );
/// ```
#[ must_use ]
pub fn origin_allowed( headers : &HeaderMap, allowed : &[ String ] ) -> bool
{
  headers.get_all( header::ORIGIN ).iter().all( | origin |
  {
    origin.to_str().is_ok_and( | origin | is_local( origin ) || allowed.iter().any( | allowed | allowed == origin ) )
  })
}

/// Whether an `Origin` is this machine: `localhost`, `127.0.0.1` or `[::1]`, on any port.
fn is_local( origin : &str ) -> bool
{
  let Some( authority ) = origin.strip_prefix( "http://" ).or_else( || origin.strip_prefix( "https://" ) ) else
  {
    return false;
  };
  [ "localhost", "127.0.0.1", "[::1]" ].iter().any( | host |
  {
    authority.strip_prefix( host ).is_some_and( | port |
    {
      port.is_empty() || port.strip_prefix( ':' ).is_some_and( | digits | !digits.is_empty() && digits.bytes().all( | byte | byte.is_ascii_digit() ) )
    })
  })
}
