use super::{tcp_service_controller::TcpServiceController, tcp_service_service::TcpServiceService};

#[derive(Debug, Clone, Copy)]
pub struct TcpServiceModule {
    pub tcp_service_service: TcpServiceService,
    pub tcp_service_controller: TcpServiceController,
}

impl Default for TcpServiceModule {
    fn default() -> Self {
        let tcp_service_service = TcpServiceService;
        Self {
            tcp_service_controller: TcpServiceController::new(tcp_service_service),
            tcp_service_service,
        }
    }
}
