// T65: `ErrorCode` is `#[non_exhaustive]`, so a match outside `unilang_types`, where it's
// defined, needs a wildcard arm even when it names every variant, `Custom` included: a built-in
// code added later then can't break it (AP-16).
use unilang::data::ErrorCode;

fn classify( code : &ErrorCode ) -> &'static str
{
  match code
  {
    ErrorCode::CommandNotFound => "command not found",
    ErrorCode::ArgumentMissing => "argument missing",
    ErrorCode::ArgumentTypeMismatch => "argument type mismatch",
    ErrorCode::ArgumentInteractiveRequired => "argument interactive required",
    ErrorCode::ValidationRuleFailed => "validation rule failed",
    ErrorCode::TooManyArguments => "too many arguments",
    ErrorCode::UnknownParameter => "unknown parameter",
    ErrorCode::CommandAlreadyExists => "command already exists",
    ErrorCode::CommandNotImplemented => "command not implemented",
    ErrorCode::TypeMismatch => "type mismatch",
    ErrorCode::InternalError => "internal error",
    ErrorCode::HelpRequested => "help requested",
    ErrorCode::ParseError => "parse error",
    ErrorCode::Cancelled => "cancelled",
    ErrorCode::DeadlineExceeded => "deadline exceeded",
    ErrorCode::Custom( _ ) => "custom",
  }
}

fn main()
{
  let _ = classify( &ErrorCode::CommandNotFound );
}
