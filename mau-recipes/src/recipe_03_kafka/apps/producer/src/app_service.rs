use std::cell::RefCell;

pub trait KafkaClient {
    fn emit(&self, topic: &str, payload: &str);
}

#[derive(Debug, Default)]
pub struct RecordedKafkaClient {
    messages: RefCell<Vec<(String, String)>>,
}

impl RecordedKafkaClient {
    pub fn messages(&self) -> Vec<(String, String)> {
        self.messages.borrow().clone()
    }
}

impl KafkaClient for RecordedKafkaClient {
    fn emit(&self, topic: &str, payload: &str) {
        self.messages
            .borrow_mut()
            .push((topic.to_string(), payload.to_string()));
    }
}

#[derive(Debug, Default)]
pub struct AppService<C: KafkaClient = RecordedKafkaClient> {
    pub client: C,
}

impl<C: KafkaClient> AppService<C> {
    pub fn new(client: C) -> Self {
        Self { client }
    }

    pub fn ping(&self) {
        self.client.emit("ping", "Hello from producer");
    }
}
