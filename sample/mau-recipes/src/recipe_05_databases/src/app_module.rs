use super::{app_controller::AppController, app_service::AppService};

pub const DB_HOST_ENV: &str = "DB_HOST";
pub const DB_PORT_ENV: &str = "DB_PORT";
pub const DB_USER_ENV: &str = "DB_USER";
pub const DB_PASSWORD_ENV: &str = "DB_PASSWORD";
pub const DB_NAME_ENV: &str = "DB_NAME";
pub const MONGODB_URI_ENV: &str = "MONGODB_URI";
pub const MONGODB_USER_ENV: &str = "MONGODB_USER";
pub const MONGODB_PASSWORD_ENV: &str = "MONGODB_PASSWORD";
pub const TLS_CA_FILE: &str = "certs/global-bundle.pem";

#[derive(Debug, Clone, Copy)]
pub struct AppModule {
    pub app_controller: AppController,
    pub app_service: AppService,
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
