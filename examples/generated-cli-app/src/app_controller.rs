use crate::app_service::AppService;

pub struct AppController {
    service: AppService,
}

impl AppController {
    pub fn new() -> Self {
        Self { service: AppService }
    }

    pub fn get_hello(&self) -> String {
        self.service.get_hello()
    }
}
