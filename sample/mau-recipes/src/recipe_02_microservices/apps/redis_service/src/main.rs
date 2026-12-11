use super::redis_service_module::RedisServiceModule;

pub const TRANSPORT: &str = "REDIS";
pub const REDIS_DB_HOST_ENV: &str = "REDIS_DB_HOST";
pub const DEFAULT_HOST: &str = "localhost";
pub const DEFAULT_PORT: u16 = 6379;
pub const DEFAULT_USERNAME: &str = "default";
pub const REDIS_DB_TOKEN_ENV: &str = "REDIS_DB_TOKEN";

pub fn bootstrap() -> RedisServiceModule {
    RedisServiceModule::default()
}
