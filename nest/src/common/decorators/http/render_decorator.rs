use crate::common::decorators::http::request_mapping_decorator::Route;

impl Route {
    pub fn with_render(mut self, template: impl Into<String>) -> Self {
        self.render = Some(template.into());
        self
    }
}
