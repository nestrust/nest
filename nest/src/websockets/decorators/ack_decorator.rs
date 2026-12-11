//! Source: nestjs-upstream/packages/websockets/decorators/ack.decorator.ts.

use crate::websockets::params::{WsParamDecoratorMetadata, WsParamMetadata, WsParamtype};

pub fn ack(index: usize) -> WsParamDecoratorMetadata {
    WsParamDecoratorMetadata {
        param_type: WsParamtype::Ack,
        metadata: WsParamMetadata::new(index),
    }
}
