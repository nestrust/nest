use super::{app_controller::AppController, app_service::AppService};

#[derive(Debug, Clone, Copy)]
pub struct AppModule {
    pub app_service: AppService,
    pub app_controller: AppController,
}

impl Default for AppModule {
    fn default() -> Self {
        let app_service = AppService;
        Self {
            app_controller: AppController::new(app_service),
            app_service,
        }
    }
}
