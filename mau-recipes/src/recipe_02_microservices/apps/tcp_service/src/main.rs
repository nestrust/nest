use super::tcp_service_module::TcpServiceModule;

pub const TRANSPORT: &str = "TCP";
pub const DEFAULT_HOST: &str = "0.0.0.0";
pub const DEFAULT_PORT: u16 = 3001;

pub fn bootstrap() -> TcpServiceModule {
    TcpServiceModule::default()
}
