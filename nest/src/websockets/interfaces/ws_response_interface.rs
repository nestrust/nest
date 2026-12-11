//! Source: nestjs-upstream/packages/websockets/interfaces/ws-response.interface.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsResponse<T = String> {
    pub event: String,
    pub data: T,
}

impl<T> WsResponse<T> {
    pub fn new(event: impl Into<String>, data: T) -> Self {
        Self {
            event: event.into(),
            data,
        }
    }
}
