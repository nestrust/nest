use crate::common::decorators::http::request_mapping_decorator::Route;

impl Route {
    pub fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }
}
