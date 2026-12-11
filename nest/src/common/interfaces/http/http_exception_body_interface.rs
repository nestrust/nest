//! Port path for upstream `packages/common/interfaces/http/http-exception-body.interface`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpExceptionBody {
    pub status_code: u16,
    pub message: String,
    pub error: Option<String>,
}
