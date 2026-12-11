//! Source: nestjs-upstream/packages/websockets/decorators/subscribe-message.decorator.ts.

use crate::websockets::metadata::HandlerId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubscribeMessageMetadata {
    pub handler_id: HandlerId,
    pub message: String,
}

impl SubscribeMessageMetadata {
    pub fn new(handler_id: HandlerId, message: impl Into<String>) -> Self {
        Self {
            handler_id,
            message: message.into(),
        }
    }
}

pub fn subscribe_message(
    handler_id: HandlerId,
    message: impl Into<String>,
) -> SubscribeMessageMetadata {
    SubscribeMessageMetadata::new(handler_id, message)
}
