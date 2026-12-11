use super::io_redis_client::IoRedisClient;

#[derive(Debug, Clone, Default)]
pub struct RedisModule {
    pub io_redis_client: IoRedisClient,
}
