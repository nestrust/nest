use super::tcp_service_service::TcpServiceService;

#[derive(Debug, Clone, Copy)]
pub struct TcpServiceController {
    tcp_service_service: TcpServiceService,
}

impl TcpServiceController {
    pub fn new(tcp_service_service: TcpServiceService) -> Self {
        Self {
            tcp_service_service,
        }
    }

    pub fn get_hello(&self) -> &'static str {
        self.tcp_service_service.get_hello()
    }
}

impl Default for TcpServiceController {
    fn default() -> Self {
        Self::new(TcpServiceService)
    }
}
