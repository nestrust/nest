use super::redis_service_service::RedisServiceService;

#[derive(Debug, Clone, Copy)]
pub struct RedisServiceController {
    redis_service_service: RedisServiceService,
}

impl RedisServiceController {
    pub fn new(redis_service_service: RedisServiceService) -> Self {
        Self {
            redis_service_service,
        }
    }

    pub fn get_hello(&self) -> &'static str {
        self.redis_service_service.get_hello()
    }
}

impl Default for RedisServiceController {
    fn default() -> Self {
        Self::new(RedisServiceService)
    }
}
