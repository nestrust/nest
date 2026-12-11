//! Redis option mirror from upstream `external/redis.interface.ts`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IORedisOptions {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub db: Option<u32>,
    pub connection_name: Option<String>,
    pub command_timeout: Option<u64>,
    pub connect_timeout: Option<u64>,
    pub keep_alive: Option<u64>,
    pub no_delay: Option<bool>,
    pub lazy_connect: Option<bool>,
    pub enable_ready_check: Option<bool>,
}
