use super::nats_service_service::NatsServiceService;

#[derive(Debug, Clone, Copy)]
pub struct NatsServiceController {
    nats_service_service: NatsServiceService,
}

impl NatsServiceController {
    pub fn new(nats_service_service: NatsServiceService) -> Self {
        Self {
            nats_service_service,
        }
    }

    pub fn get_hello(&self) -> &'static str {
        self.nats_service_service.get_hello()
    }
}

impl Default for NatsServiceController {
    fn default() -> Self {
        Self::new(NatsServiceService)
    }
}
