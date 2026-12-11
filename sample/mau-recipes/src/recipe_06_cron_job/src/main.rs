use super::app_module::AppModule;

pub const DEFAULT_PORT: u16 = 3000;
pub const APPLICATION_CONTEXT: &str = "AppModule";

pub fn bootstrap() -> AppModule {
    let app = AppModule::default();
    let _ = app.app_service.run("1970-01-01T00:00:00.000Z");
    app
}
