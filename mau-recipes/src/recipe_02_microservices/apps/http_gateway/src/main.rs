use super::app_module::AppModule;

pub const DEFAULT_PORT: u16 = 3000;

pub fn bootstrap() -> AppModule {
    AppModule::default()
}
