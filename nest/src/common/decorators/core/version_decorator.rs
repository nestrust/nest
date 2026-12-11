use crate::common::decorators::core::controller_decorator::Controller;
use crate::common::decorators::http::request_mapping_decorator::Route;

impl Controller {
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }
}

impl Route {
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }
}
