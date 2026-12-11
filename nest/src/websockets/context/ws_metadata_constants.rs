//! Source: nestjs-upstream/packages/websockets/context/ws-metadata-constants.ts.

use crate::websockets::params::WsParamtype;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallbackMetadata {
    pub index: usize,
    pub data: Option<String>,
    pub pipes: Vec<String>,
}

impl CallbackMetadata {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            data: None,
            pipes: Vec::new(),
        }
    }
}

pub fn default_callback_metadata() -> Vec<(String, CallbackMetadata)> {
    vec![
        (
            format!("{}:2", WsParamtype::Ack.as_number()),
            CallbackMetadata::new(2),
        ),
        (
            format!("{}:1", WsParamtype::Payload.as_number()),
            CallbackMetadata::new(1),
        ),
        (
            format!("{}:0", WsParamtype::Socket.as_number()),
            CallbackMetadata::new(0),
        ),
    ]
}
