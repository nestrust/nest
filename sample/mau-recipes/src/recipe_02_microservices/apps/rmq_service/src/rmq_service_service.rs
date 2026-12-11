#[derive(Debug, Default, Clone, Copy)]
pub struct RmqServiceService;

impl RmqServiceService {
    pub fn get_hello(&self) -> &'static str {
        "Hello from \"RabbitMQ\" service!"
    }
}
