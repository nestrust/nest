use crate::common::decorators::http::request_mapping_decorator::Route;
use crate::core::metadata::RouteHeaderMetadata;

impl Route {
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push(RouteHeaderMetadata::new(name, value));
        self
    }
}
