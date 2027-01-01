//! The HTTP status an error code gets unless `HttpApi::with_status` says otherwise.

use axum::http::StatusCode;
use unilang::data::ErrorCode;

/// | Code | Status |
/// |------|--------|
/// | `CommandNotFound` | 404 Not Found |
/// | `ParseError` | 400 Bad Request |
/// | the argument codes: `ArgumentMissing`, `ArgumentTypeMismatch`, `ArgumentInteractiveRequired`, `ValidationRuleFailed`, `TooManyArguments`, `UnknownParameter` | 422 Unprocessable Content |
/// | a custom code a command declares | 422 Unprocessable Content |
/// | `CommandNotImplemented` | 501 Not Implemented |
/// | `Cancelled` | 503 Service Unavailable |
/// | `DeadlineExceeded` | 504 Gateway Timeout |
/// | any other | 500 Internal Server Error |
pub( crate ) fn default_status( code : &ErrorCode ) -> StatusCode
{
  match code
  {
    ErrorCode::CommandNotFound => StatusCode::NOT_FOUND,
    ErrorCode::ParseError => StatusCode::BAD_REQUEST,
    ErrorCode::ArgumentMissing
    | ErrorCode::ArgumentTypeMismatch
    | ErrorCode::ArgumentInteractiveRequired
    | ErrorCode::ValidationRuleFailed
    | ErrorCode::TooManyArguments
    | ErrorCode::UnknownParameter
    | ErrorCode::Custom( _ ) => StatusCode::UNPROCESSABLE_ENTITY,
    ErrorCode::CommandNotImplemented => StatusCode::NOT_IMPLEMENTED,
    ErrorCode::Cancelled => StatusCode::SERVICE_UNAVAILABLE,
    ErrorCode::DeadlineExceeded => StatusCode::GATEWAY_TIMEOUT,
    _ => StatusCode::INTERNAL_SERVER_ERROR,
  }
}
