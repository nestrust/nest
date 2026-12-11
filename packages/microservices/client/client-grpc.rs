use tokio::sync::Mutex;
use tonic::transport::{Channel, Endpoint, Error};

pub struct ClientGrpc {
    endpoint: Endpoint,
    channel: Mutex<Option<Channel>>,
}
impl ClientGrpc {
    pub fn new(endpoint: Endpoint) -> Self {
        Self {
            endpoint,
            channel: Mutex::new(None),
        }
    }
    pub async fn connect(&self) -> Result<Channel, Error> {
        let mut channel = self.channel.lock().await;
        if let Some(connection) = channel.as_ref() {
            return Ok(connection.clone());
        }
        let connected = self.endpoint.connect().await?;
        *channel = Some(connected.clone());
        Ok(connected)
    }
    pub async fn getService<S>(&self, make: impl FnOnce(Channel) -> S) -> Result<S, Error> {
        Ok(make(self.connect().await?))
    }
    pub async fn close(&self) {
        self.channel.lock().await.take();
    }
}
