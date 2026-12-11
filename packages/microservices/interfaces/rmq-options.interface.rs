use crate::{PacketMetadata, RpcException};
use amqprs::{
    BasicProperties, FieldTable, FieldValue,
    callbacks::{DefaultChannelCallback, DefaultConnectionCallback},
    channel::{Channel, QueueDeclareArguments},
    connection::{Connection, OpenConnectionArguments},
};
use std::time::Duration;

#[derive(Clone)]
pub struct RmqOptions {
    pub host: String,
    pub port: u16,
    pub virtualHost: String,
    pub credentials: (String, String),
    pub queue: String,
    pub durable: bool,
    pub persistent: bool,
    pub prefetchCount: u16,
    pub timeout: Duration,
    pub maxPayloadBytes: usize,
}
impl Default for RmqOptions {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 5672,
            virtualHost: "/".into(),
            credentials: ("guest".into(), "guest".into()),
            queue: "default".into(),
            durable: true,
            persistent: false,
            prefetchCount: 32,
            timeout: Duration::from_secs(5),
            maxPayloadBytes: 1024 * 1024,
        }
    }
}
impl RmqOptions {
    pub(crate) fn validate(&self) -> Result<(), RpcException> {
        if self.host.is_empty()
            || self.port == 0
            || self.queue.is_empty()
            || self.queue.len() > 255
            || self.prefetchCount == 0
            || self.timeout.is_zero()
            || self.maxPayloadBytes == 0
        {
            return Err(RpcException::new("invalid RabbitMQ transport options"));
        }
        Ok(())
    }
    pub(crate) async fn connect(&self) -> Result<Connection, RpcException> {
        let args = OpenConnectionArguments::new(
            &self.host,
            self.port,
            &self.credentials.0,
            &self.credentials.1,
        )
        .virtual_host(&self.virtualHost)
        .finish();
        let connection = Connection::open(&args).await.map_err(rmqError)?;
        connection
            .register_callback(DefaultConnectionCallback)
            .await
            .map_err(rmqError)?;
        Ok(connection)
    }
    pub(crate) async fn declare(&self, channel: &Channel) -> Result<(), RpcException> {
        channel
            .queue_declare(
                QueueDeclareArguments::new(&self.queue)
                    .durable(self.durable)
                    .finish(),
            )
            .await
            .map_err(rmqError)?;
        Ok(())
    }
}
pub(crate) async fn openChannel(connection: &Connection) -> Result<Channel, RpcException> {
    let channel = connection.open_channel(None).await.map_err(rmqError)?;
    channel
        .register_callback(DefaultChannelCallback)
        .await
        .map_err(rmqError)?;
    Ok(channel)
}
pub(crate) fn rmqError(error: impl std::fmt::Display) -> RpcException {
    RpcException::new(error.to_string())
}
pub(crate) fn headers(metadata: PacketMetadata) -> Result<FieldTable, RpcException> {
    let mut table = FieldTable::new();
    for (key, value) in metadata {
        table.insert(
            key.try_into().map_err(rmqError)?,
            FieldValue::S(value.try_into().map_err(rmqError)?),
        );
    }
    Ok(table)
}
pub(crate) fn metadata(properties: &BasicProperties) -> PacketMetadata {
    let Some(headers) = properties.headers() else {
        return PacketMetadata::new();
    };
    headers
        .as_ref()
        .iter()
        .filter_map(|(key, value)| match value {
            FieldValue::S(value) => Some((key.to_string(), value.to_string())),
            _ => None,
        })
        .collect()
}
