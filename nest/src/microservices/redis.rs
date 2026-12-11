//! Redis transport skeleton for upstream `client-redis.ts` and `server-redis.ts`.
//!
//! A future networked adapter can map this surface onto a Redis client such as
//! `redis` once external dependencies are allowed.

use super::options::RedisOptions;
use super::transport_skeleton::define_transport_skeleton;

define_transport_skeleton!(RedisOptions, RedisClientProxy, RedisServer);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RedisClientRole {
    Pub,
    Sub,
}

impl RedisClientRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pub => "pub",
            Self::Sub => "sub",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RedisStatus {
    Disconnected,
    Reconnecting,
    Connected,
}

impl RedisStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Reconnecting => "reconnecting",
            Self::Connected => "connected",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RedisEventsMap {
    Connect,
    Ready,
    Error,
    Close,
    Reconnecting,
    End,
    Warning,
}

impl RedisEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "connect",
            Self::Ready => "ready",
            Self::Error => "error",
            Self::Close => "close",
            Self::Reconnecting => "reconnecting",
            Self::End => "end",
            Self::Warning => "warning",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedisContext {
    args: (String,),
}

impl RedisContext {
    pub fn new(channel: impl Into<String>) -> Self {
        Self {
            args: (channel.into(),),
        }
    }

    pub fn get_channel(&self) -> &str {
        &self.args.0
    }

    pub fn get_args(&self) -> &(String,) {
        &self.args
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::microservices::{
        ClientProxy, MicroservicePattern, ReadPacket, Server, Transport, WritePacket,
    };

    #[test]
    fn redis_client_and_server_use_typed_options_and_shared_contracts() {
        let options = RedisOptions {
            host: Some("localhost".to_owned()),
            port: Some(6379),
            ..RedisOptions::default()
        };
        let mut client = RedisClientProxy::new(options.clone());
        let mut server = RedisServer::new(options);

        assert_eq!(RedisOptions::TRANSPORT, Transport::Redis);
        assert!(
            client
                .send(ReadPacket::new("ping".into(), "data".to_owned()))
                .is_err()
        );
        client.connect().unwrap();
        assert!(client.is_connected());

        server.add_handler(
            MicroservicePattern::from("ping"),
            Box::new(|_| WritePacket::response("pong".to_owned())),
        );
        server.listen().unwrap();

        let response = server
            .handle(ReadPacket::new(
                MicroservicePattern::from("ping"),
                String::new(),
            ))
            .unwrap();

        assert_eq!(server.handler_count(), 1);
        assert_eq!(response.response, Some("pong".to_owned()));
    }

    #[test]
    fn redis_status_event_and_client_role_values_match_upstream() {
        assert_eq!(RedisClientRole::Pub.as_str(), "pub");
        assert_eq!(RedisClientRole::Sub.as_str(), "sub");
        assert_eq!(RedisStatus::Disconnected.as_str(), "disconnected");
        assert_eq!(RedisStatus::Reconnecting.as_str(), "reconnecting");
        assert_eq!(RedisStatus::Connected.as_str(), "connected");
        assert_eq!(RedisEventsMap::Connect.as_str(), "connect");
        assert_eq!(RedisEventsMap::Ready.as_str(), "ready");
        assert_eq!(RedisEventsMap::Error.as_str(), "error");
        assert_eq!(RedisEventsMap::Close.as_str(), "close");
        assert_eq!(RedisEventsMap::Reconnecting.as_str(), "reconnecting");
        assert_eq!(RedisEventsMap::End.as_str(), "end");
        assert_eq!(RedisEventsMap::Warning.as_str(), "warning");
    }

    #[test]
    fn redis_context_accessors_match_tuple_positions() {
        let context = RedisContext::new("channel");

        assert_eq!(context.get_channel(), "channel");
    }
}
