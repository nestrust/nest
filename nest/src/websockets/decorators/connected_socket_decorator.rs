//! Source: nestjs-upstream/packages/websockets/decorators/connected-socket.decorator.ts.

use crate::websockets::params::{WsParamDecoratorMetadata, WsParamMetadata, WsParamtype};

pub fn connected_socket(index: usize) -> WsParamDecoratorMetadata {
    WsParamDecoratorMetadata {
        param_type: WsParamtype::Socket,
        metadata: WsParamMetadata::new(index),
    }
}
