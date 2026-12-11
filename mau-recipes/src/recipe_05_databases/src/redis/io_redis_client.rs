#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedisClientState {
    Created,
    Open,
    Ready,
    Closed,
    Error,
}

#[derive(Debug, Clone)]
pub struct IoRedisClient {
    pub endpoint: String,
    pub token_env: &'static str,
    pub production_tls: bool,
    pub state: RedisClientState,
}

impl IoRedisClient {
    pub fn new(endpoint: impl Into<String>, production_tls: bool) -> Self {
        Self {
            endpoint: endpoint.into(),
            token_env: "REDIS_TOKEN",
            production_tls,
            state: RedisClientState::Created,
        }
    }

    pub fn on_module_init(&mut self) -> RedisClientState {
        self.state = RedisClientState::Ready;
        self.state
    }

    pub fn on_application_shutdown(&mut self) -> RedisClientState {
        self.quit()
    }

    pub fn quit(&mut self) -> RedisClientState {
        self.state = RedisClientState::Closed;
        self.state
    }
}

impl Default for IoRedisClient {
    fn default() -> Self {
        Self::new("localhost:6379", false)
    }
}
