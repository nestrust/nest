#[derive(Debug, Default, Clone, Copy)]
pub struct RedisServiceService;

impl RedisServiceService {
    pub fn get_hello(&self) -> &'static str {
        "Hello from \"Redis\" service!"
    }
}
