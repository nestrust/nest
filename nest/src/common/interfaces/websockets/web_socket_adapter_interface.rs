//! Port path for upstream `packages/common/interfaces/websockets/web-socket-adapter.interface`.

pub trait WebSocketAdapter {
    fn create(&self) {}
    fn bind_client_connect(&self) {}
    fn close(&self) {}
}
