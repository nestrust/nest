//! Port path for upstream `packages/common/interfaces/external/https-options.interface`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HttpsOptions {
    pub key: Option<String>,
    pub cert: Option<String>,
}
