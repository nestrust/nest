//! Port path for upstream `packages/common/interfaces/http/http-redirect-response.interface`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRedirectResponse {
    pub url: String,
    pub status_code: Option<u16>,
}
