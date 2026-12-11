#[derive(Debug, Default, Clone, Copy)]
pub struct NatsServiceService;

impl NatsServiceService {
    pub fn get_hello(&self) -> &'static str {
        "Hello from \"NATS\" service!"
    }
}
