use super::{rmq_service_controller::RmqServiceController, rmq_service_service::RmqServiceService};

#[derive(Debug, Clone, Copy)]
pub struct RmqServiceModule {
    pub rmq_service_service: RmqServiceService,
    pub rmq_service_controller: RmqServiceController,
}

impl Default for RmqServiceModule {
    fn default() -> Self {
        let rmq_service_service = RmqServiceService;
        Self {
            rmq_service_controller: RmqServiceController::new(rmq_service_service),
            rmq_service_service,
        }
    }
}
