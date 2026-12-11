use super::app_service::AppService;

#[derive(Debug, Default, Clone, Copy)]
pub struct AppModule {
    pub app_service: AppService,
}
