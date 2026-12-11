//! Source: nestjs-upstream/packages/microservices/server/server-grpc.ts.

use super::server::{BoxedMessageHandler, RoutingServer, Server, ServerState};
use crate::microservices::{
    GrpcOptions, IdentityDeserializer, IdentitySerializer, MicroservicePattern, ReadPacket,
    WritePacket,
};

pub struct GrpcServer {
    pub options: GrpcOptions,
    router: RoutingServer,
    pub serializer: IdentitySerializer,
    pub deserializer: IdentityDeserializer,
}

impl GrpcServer {
    pub fn new(options: GrpcOptions) -> Self {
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

impl Server for GrpcServer {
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
