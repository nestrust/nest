use super::private_http_service::PrivateHttpService;

#[derive(Debug, Clone, Copy)]
pub struct PrivateHttpController {
    private_http_service: PrivateHttpService,
}

impl PrivateHttpController {
    pub fn new(private_http_service: PrivateHttpService) -> Self {
        Self {
            private_http_service,
        }
    }

    pub fn get_hello(&self) -> &'static str {
        self.private_http_service.get_hello()
    }
}

impl Default for PrivateHttpController {
    fn default() -> Self {
        Self::new(PrivateHttpService)
    }
}
