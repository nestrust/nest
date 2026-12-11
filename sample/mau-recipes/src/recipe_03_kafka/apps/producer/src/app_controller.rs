use super::app_service::{AppService, RecordedKafkaClient};

#[derive(Debug, Default)]
pub struct AppController {
    app_service: AppService<RecordedKafkaClient>,
}

impl AppController {
    pub fn new(app_service: AppService<RecordedKafkaClient>) -> Self {
        Self { app_service }
    }

    pub fn ping(&self) -> &'static str {
        self.app_service.ping();
        "Message sent"
    }
}
