//! Source: nestjs-upstream/packages/microservices/server/server-redis.ts.

use super::server::{BoxedMessageHandler, RoutingServer, Server, ServerState};
use crate::microservices::{
    IdentityDeserializer, IdentitySerializer, MicroservicePattern, ReadPacket, RedisOptions,
    WritePacket,
};

pub struct RedisServer {
    pub options: RedisOptions,
    router: RoutingServer,
    pub serializer: IdentitySerializer,
    pub deserializer: IdentityDeserializer,
}

impl RedisServer {
    pub fn new(options: RedisOptions) -> Self {
        Self {
            options,
            router: RoutingServer::new(),
            serializer: IdentitySerializer,
            deserializer: IdentityDeserializer,
        }
    }

    pub fn serialize<T>(&self, value: T) -> T {
        crate::microservices::Serializer::serialize(&self.serializer, value, None)
    }

    pub fn deserialize<T>(&self, value: T) -> T {
        crate::microservices::Deserializer::deserialize(&self.deserializer, value, None)
    }

    pub fn handler_count(&self) -> usize {
        self.router.handler_count()
    }
}

impl Server for RedisServer {
    fn listen(&mut self) -> Result<(), String> {
        self.router.listen()
    }

    fn close(&mut self) -> Result<(), String> {
        self.router.close()
    }

    fn add_handler(&mut self, pattern: MicroservicePattern, handler: BoxedMessageHandler) {
        self.router.add_handler(pattern, handler);
    }

    fn handle(&self, packet: ReadPacket<String>) -> Option<WritePacket<String>> {
        self.router.handle(packet)
    }

    fn state(&self) -> ServerState {
        self.router.state()
    }
}
