macro_rules! define_transport_skeleton {
    (
        $options:ty,
        $client:ident,
        $server:ident
    ) => {
        #[derive(Debug, Clone, Default, PartialEq, Eq)]
        pub struct $client {
            pub options: $options,
            inner: $crate::microservices::InMemoryClientProxy,
        }

        impl $client {
            pub fn new(options: $options) -> Self {
                Self {
                    options,
                    inner: $crate::microservices::InMemoryClientProxy::new(),
                }
            }

            pub fn is_connected(&self) -> bool {
                self.inner.is_connected()
            }
        }

        impl $crate::microservices::ClientProxy for $client {
            fn connect(&mut self) -> $crate::microservices::ClientResult<()> {
                self.inner.connect()
            }

            fn close(&mut self) -> $crate::microservices::ClientResult<()> {
                self.inner.close()
            }

            fn send(
                &mut self,
                packet: $crate::microservices::ReadPacket<String>,
            ) -> $crate::microservices::ClientResult<$crate::microservices::WritePacket<String>>
            {
                self.inner.send(packet)
            }

            fn emit(
                &mut self,
                packet: $crate::microservices::ReadPacket<String>,
            ) -> $crate::microservices::ClientResult<()> {
                self.inner.emit(packet)
            }
        }

        pub struct $server {
            pub options: $options,
            router: $crate::microservices::server::RoutingServer,
            pub serializer: $crate::microservices::IdentitySerializer,
            pub deserializer: $crate::microservices::IdentityDeserializer,
        }

        impl $server {
            pub fn new(options: $options) -> Self {
                Self {
                    options,
                    router: $crate::microservices::server::RoutingServer::new(),
                    serializer: $crate::microservices::IdentitySerializer,
                    deserializer: $crate::microservices::IdentityDeserializer,
                }
            }

            pub fn serialize<T>(&self, value: T) -> T {
                $crate::microservices::Serializer::serialize(&self.serializer, value, None)
            }

            pub fn deserialize<T>(&self, value: T) -> T {
                $crate::microservices::Deserializer::deserialize(&self.deserializer, value, None)
            }

            pub fn handler_count(&self) -> usize {
                self.router.handler_count()
            }
        }

        impl $crate::microservices::Server for $server {
            fn listen(&mut self) -> Result<(), String> {
                self.router.listen()
            }

            fn close(&mut self) -> Result<(), String> {
                self.router.close()
            }

            fn add_handler(
                &mut self,
                pattern: $crate::microservices::MicroservicePattern,
                handler: $crate::microservices::BoxedMessageHandler,
            ) {
                self.router.add_handler(pattern, handler);
            }

            fn handle(
                &self,
                packet: $crate::microservices::ReadPacket<String>,
            ) -> Option<$crate::microservices::WritePacket<String>> {
                self.router.handle(packet)
            }

            fn state(&self) -> $crate::microservices::ServerState {
                self.router.state()
            }
        }
    };
}

pub(crate) use define_transport_skeleton;
