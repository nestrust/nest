use crate::{PacketMetadata, Transport};
use std::net::SocketAddr;

#[derive(Clone, Debug)]
pub struct RpcContext {
    pub transport: Transport,
    pub pattern: String,
    pub metadata: PacketMetadata,
    pub peer: Option<SocketAddr>,
}
impl RpcContext {
    pub fn getPattern(&self) -> &str {
        &self.pattern
    }
    pub fn getMetadata(&self) -> &PacketMetadata {
        &self.metadata
    }
    pub fn getPeer(&self) -> Option<SocketAddr> {
        self.peer
    }
}
pub type TcpContext = RpcContext;
