use super::app_service::AppService;

#[derive(Debug, Clone, Copy)]
pub struct AppController {
    app_service: AppService,
}

impl AppController {
    pub fn new(app_service: AppService) -> Self {
        Self { app_service }
    }

    pub fn get_hello(&self) -> &'static str {
        self.app_service.get_hello()
    }
}

impl Default for AppController {
    fn default() -> Self {
        Self::new(AppService)
    }
}
