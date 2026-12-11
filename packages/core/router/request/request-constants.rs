pub const REQUEST: &str = "REQUEST";
// Native, type-identified extension key (not a user string).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RequestContextIdKey;
pub const REQUEST_CONTEXT_ID: RequestContextIdKey = RequestContextIdKey;
