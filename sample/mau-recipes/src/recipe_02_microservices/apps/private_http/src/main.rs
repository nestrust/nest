use super::private_http_module::PrivateHttpModule;

pub const DEFAULT_PORT: u16 = 3002;

pub fn bootstrap() -> PrivateHttpModule {
    PrivateHttpModule::default()
}
