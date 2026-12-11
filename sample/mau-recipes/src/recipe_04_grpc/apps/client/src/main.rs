use super::app_module::AppModule;

pub const DEFAULT_PORT: u16 = 3001;
pub const HERO_PACKAGE: &str = "HERO_PACKAGE";
pub const GRPC_SERVER_URL_ENV: &str = "GRPC_SERVER_URL";
pub const DEFAULT_GRPC_SERVER_URL: &str = "0.0.0.0:3002";
pub const PACKAGE: &str = "hero";

pub fn bootstrap() -> AppModule {
    AppModule::new()
}
