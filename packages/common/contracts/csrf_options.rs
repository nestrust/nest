use super::http::HttpRequest;
use std::sync::Arc;
pub type ExcludePredicate = Arc<dyn Fn(&HttpRequest) -> bool + Send + Sync>;
#[derive(Clone, Default)]
pub struct CsrfProtectionOptions {
    pub trustedOrigins: Vec<String>,
    pub exclude: Option<ExcludePredicate>,
}
