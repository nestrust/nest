use std::{
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

#[derive(Clone, Debug)]
pub struct GrpcOptions {
    pub address: SocketAddr,
    pub maxConcurrentStreams: u32,
    pub requestTimeout: Option<Duration>,
    pub shutdownTimeout: Duration,
}
impl Default for GrpcOptions {
    fn default() -> Self {
        Self {
            address: (Ipv4Addr::LOCALHOST, 5000).into(),
            maxConcurrentStreams: 128,
            requestTimeout: None,
            shutdownTimeout: Duration::from_secs(10),
        }
    }
}
