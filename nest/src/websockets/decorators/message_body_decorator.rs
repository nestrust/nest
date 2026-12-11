//! Source: nestjs-upstream/packages/websockets/decorators/message-body.decorator.ts.

use crate::websockets::params::{WsParamDecoratorMetadata, WsParamMetadata, WsParamtype};

pub fn message_body(
    index: usize,
    data: Option<impl Into<String>>,
    pipes: impl IntoIterator<Item = impl Into<String>>,
) -> WsParamDecoratorMetadata {
    let mut metadata = WsParamMetadata::new(index);
    if let Some(data) = data {
        metadata = metadata.with_data(data);
    }
    for pipe in pipes {
        metadata = metadata.with_pipe(pipe);
    }

    WsParamDecoratorMetadata {
        param_type: WsParamtype::Payload,
        metadata,
    }
}
