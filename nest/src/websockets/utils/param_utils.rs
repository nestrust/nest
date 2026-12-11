//! Source: nestjs-upstream/packages/websockets/utils/param.utils.ts.

use crate::websockets::params::{WsParamDecoratorMetadata, WsParamMetadata};

pub fn ack(index: usize) -> WsParamDecoratorMetadata {
    crate::websockets::decorators::ack(index)
}

pub fn connected_socket(index: usize) -> WsParamDecoratorMetadata {
    crate::websockets::decorators::connected_socket(index)
}

pub fn message_body(
    index: usize,
    data: Option<impl Into<String>>,
    pipes: impl IntoIterator<Item = impl Into<String>>,
) -> WsParamDecoratorMetadata {
    crate::websockets::decorators::message_body(index, data, pipes)
}

pub fn create_param_metadata(index: usize) -> WsParamMetadata {
    WsParamMetadata::new(index)
}
