use super::{app_controller::AppController, app_service::AppService};

#[derive(Debug, Default, Clone, Copy)]
pub struct AppModule {
    pub app_controller: AppController,
}

impl AppModule {
    pub fn new() -> Self {
        Self {
            app_controller: AppController::new(AppService::default()),
        }
    }
}
