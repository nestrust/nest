//! Source: nestjs-upstream/packages/microservices/ctx-host/rmq.context.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmqContext<Message, Channel> {
    args: (Message, Channel, String),
}

impl<Message, Channel> RmqContext<Message, Channel> {
    pub fn new(message: Message, channel_ref: Channel, pattern: impl Into<String>) -> Self {
        Self {
            args: (message, channel_ref, pattern.into()),
        }
    }

    pub fn get_message(&self) -> &Message {
        &self.args.0
    }

    pub fn get_channel_ref(&self) -> &Channel {
        &self.args.1
    }

    pub fn get_pattern(&self) -> &str {
        &self.args.2
    }

    pub fn get_args(&self) -> &(Message, Channel, String) {
        &self.args
    }
}
