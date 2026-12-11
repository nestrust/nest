//! Source: nestjs-upstream/packages/microservices/interfaces/message-handler.interface.ts.

pub trait MessageHandler: crate::microservices::server::MessageHandler {}

impl<T> MessageHandler for T where T: crate::microservices::server::MessageHandler {}

pub type MessageHandlerMetadata = crate::microservices::server::MessageHandlerMetadata;
