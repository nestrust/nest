use crate::common::decorators::http::request_mapping_decorator::Route;

impl Route {
    pub fn with_sse(mut self) -> Self {
        self.sse = true;
        self
    }
}
