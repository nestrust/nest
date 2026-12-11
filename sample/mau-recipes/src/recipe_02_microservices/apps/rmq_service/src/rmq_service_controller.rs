use super::rmq_service_service::RmqServiceService;

#[derive(Debug, Clone, Copy)]
pub struct RmqServiceController {
    rmq_service_service: RmqServiceService,
}

impl RmqServiceController {
    pub fn new(rmq_service_service: RmqServiceService) -> Self {
        Self {
            rmq_service_service,
        }
    }

    pub fn get_hello(&self) -> &'static str {
        self.rmq_service_service.get_hello()
    }
}

impl Default for RmqServiceController {
    fn default() -> Self {
        Self::new(RmqServiceService)
    }
}
