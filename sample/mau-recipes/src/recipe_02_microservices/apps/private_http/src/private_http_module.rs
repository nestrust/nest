use super::{
    private_http_controller::PrivateHttpController, private_http_service::PrivateHttpService,
};

#[derive(Debug, Clone, Copy)]
pub struct PrivateHttpModule {
    pub private_http_service: PrivateHttpService,
    pub private_http_controller: PrivateHttpController,
}

impl Default for PrivateHttpModule {
    fn default() -> Self {
        let private_http_service = PrivateHttpService;
        Self {
            private_http_controller: PrivateHttpController::new(private_http_service),
            private_http_service,
        }
    }
}
