use super::{
    redis_service_controller::RedisServiceController, redis_service_service::RedisServiceService,
};

#[derive(Debug, Clone, Copy)]
pub struct RedisServiceModule {
    pub redis_service_service: RedisServiceService,
    pub redis_service_controller: RedisServiceController,
}

impl Default for RedisServiceModule {
    fn default() -> Self {
        let redis_service_service = RedisServiceService;
        Self {
            redis_service_controller: RedisServiceController::new(redis_service_service),
            redis_service_service,
        }
    }
}
