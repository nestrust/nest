use crate::common::decorators::http::request_mapping_decorator::Route;
use crate::core::metadata::RedirectMetadata;

impl Route {
    pub fn with_redirect(mut self, url: impl Into<String>, status_code: Option<u16>) -> Self {
        let mut redirect = RedirectMetadata::new(url);
        redirect.status_code = status_code;
        self.redirect = Some(redirect);
        self
    }
}
