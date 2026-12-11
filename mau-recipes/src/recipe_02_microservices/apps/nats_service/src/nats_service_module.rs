use super::{
    nats_service_controller::NatsServiceController, nats_service_service::NatsServiceService,
};

#[derive(Debug, Clone, Copy)]
pub struct NatsServiceModule {
    pub nats_service_service: NatsServiceService,
    pub nats_service_controller: NatsServiceController,
}

impl Default for NatsServiceModule {
    fn default() -> Self {
        let nats_service_service = NatsServiceService;
        Self {
            nats_service_controller: NatsServiceController::new(nats_service_service),
            nats_service_service,
        }
    }
}
