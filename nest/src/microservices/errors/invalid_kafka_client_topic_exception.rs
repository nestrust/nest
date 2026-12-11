//! Source: nestjs-upstream/packages/microservices/errors/invalid-kafka-client-topic.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidKafkaClientTopicException {
    pub topic: Option<String>,
    pub message: String,
}

impl InvalidKafkaClientTopicException {
    pub fn new(topic: Option<impl Into<String>>) -> Self {
        let topic = topic.map(Into::into);
        Self {
            message: format!(
                "The client consumer did not subscribe to the corresponding reply topic ({}).",
                topic.as_deref().unwrap_or("undefined")
            ),
            topic,
        }
    }
}

impl fmt::Display for InvalidKafkaClientTopicException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidKafkaClientTopicException {}
