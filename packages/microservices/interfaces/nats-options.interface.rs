use crate::{PacketMetadata, RpcException};
use async_nats::{ConnectOptions, HeaderMap, HeaderName, HeaderValue, ServerAddr};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct NatsOptions {
    pub servers: Vec<ServerAddr>,
    pub queue: Option<String>,
    pub timeout: Duration,
    pub maxInFlight: usize,
    pub maxPayloadBytes: usize,
}
impl Default for NatsOptions {
    fn default() -> Self {
        Self {
            servers: vec![
                "nats://127.0.0.1:4222"
                    .parse()
                    .expect("valid loopback NATS URL"),
            ],
            queue: None,
            timeout: Duration::from_secs(5),
            maxInFlight: 128,
            maxPayloadBytes: 1024 * 1024,
        }
    }
}
impl NatsOptions {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.servers.is_empty()
            || self.timeout.is_zero()
            || self.maxInFlight == 0
            || self.maxInFlight > tokio::sync::Semaphore::MAX_PERMITS
            || self.maxPayloadBytes == 0
        {
            return Err("invalid NATS transport options".into());
        }
        Ok(())
    }
    pub(crate) async fn connect(&self) -> Result<async_nats::Client, String> {
        ConnectOptions::new()
            .connect(self.servers.clone())
            .await
            .map_err(|error| error.to_string())
    }
}

pub(crate) fn headers(metadata: PacketMetadata) -> Result<HeaderMap, RpcException> {
    let mut headers = HeaderMap::new();
    for (key, value) in metadata {
        let key: HeaderName = key
            .parse()
            .map_err(|_| RpcException::new("invalid NATS header name"))?;
        let value: HeaderValue = value
            .parse()
            .map_err(|_| RpcException::new("invalid NATS header value"))?;
        headers.insert(key, value);
    }
    Ok(headers)
}
