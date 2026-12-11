//! Client proxy abstraction and module registration metadata.

pub mod client_grpc;
pub mod client_kafka;
pub mod client_mqtt;
pub mod client_nats;
pub mod client_proxy;
pub mod client_proxy_factory;
pub mod client_redis;
pub mod client_rmq;
pub mod client_tcp;

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};

use super::packets::{InvalidMessageException, PacketId, ReadPacket, WritePacket};
use super::{
    ClientOptions, ClientsAsyncProviderKind, ClientsDynamicModule, ClientsModuleAsyncOptions,
    ClientsModuleOptions, ClientsProviderAsyncOptions, ClientsProviderMetadata,
    CustomClientOptions,
};
use super::{
    GrpcClientProxy, KafkaClientProxy, MqttClientProxy, NatsClientProxy, RedisClientProxy,
    RmqClientProxy, TcpClientProxy,
};

pub type ClientResult<T> = Result<T, String>;

static NEXT_PACKET_ID: AtomicU64 = AtomicU64::new(1);

pub trait ClientProxy {
    fn connect(&mut self) -> ClientResult<()>;
    fn close(&mut self) -> ClientResult<()>;
    fn send(&mut self, packet: ReadPacket<String>) -> ClientResult<WritePacket<String>>;
    fn emit(&mut self, packet: ReadPacket<String>) -> ClientResult<()>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientObserverSignal<T, E = T> {
    Next(Option<T>),
    Error(E),
    Complete,
}

pub fn create_observer_events<T, E>(packet: WritePacket<T, E>) -> Vec<ClientObserverSignal<T, E>> {
    match packet {
        WritePacket { err: Some(err), .. } => vec![ClientObserverSignal::Error(err)],
        WritePacket {
            response,
            is_disposed: true,
            ..
        } => {
            let mut events = Vec::new();
            if response.is_some() {
                events.push(ClientObserverSignal::Next(response));
            }
            events.push(ClientObserverSignal::Complete);
            events
        }
        WritePacket { response, .. } => vec![ClientObserverSignal::Next(response)],
    }
}

pub fn assign_packet_id<T, P>(mut packet: ReadPacket<T, P>) -> ReadPacket<T, P> {
    let id = NEXT_PACKET_ID.fetch_add(1, Ordering::Relaxed);
    packet.id = Some(PacketId::new(format!("{id:x}")));
    packet
}

pub fn read_packet_from_parts<T, P>(
    pattern: Option<P>,
    data: Option<T>,
) -> Result<ReadPacket<T, P>, InvalidMessageException> {
    match (pattern, data) {
        (Some(pattern), Some(data)) => Ok(ReadPacket::new(pattern, data)),
        _ => Err(InvalidMessageException::new()),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DistinctStatusReplay<S> {
    last: Option<S>,
    emitted: Vec<S>,
}

impl<S> DistinctStatusReplay<S>
where
    S: Clone + PartialEq,
{
    pub fn new() -> Self {
        Self {
            last: None,
            emitted: Vec::new(),
        }
    }

    pub fn next(&mut self, status: S) {
        if self.last.as_ref() == Some(&status) {
            return;
        }
        self.last = Some(status.clone());
        self.emitted.push(status);
    }

    pub fn latest(&self) -> Option<&S> {
        self.last.as_ref()
    }

    pub fn emitted(&self) -> &[S] {
        &self.emitted
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryClientProxy {
    connected: bool,
    sent: Vec<ReadPacket<String>>,
    emitted: Vec<ReadPacket<String>>,
    status: DistinctStatusReplay<String>,
}

impl InMemoryClientProxy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }

    pub fn sent(&self) -> &[ReadPacket<String>] {
        &self.sent
    }

    pub fn emitted(&self) -> &[ReadPacket<String>] {
        &self.emitted
    }

    pub fn status(&self) -> &DistinctStatusReplay<String> {
        &self.status
    }
}

impl ClientProxy for InMemoryClientProxy {
    fn connect(&mut self) -> ClientResult<()> {
        self.connected = true;
        self.status.next("connected".to_owned());
        Ok(())
    }

    fn close(&mut self) -> ClientResult<()> {
        self.connected = false;
        self.status.next("closed".to_owned());
        Ok(())
    }

    fn send(&mut self, packet: ReadPacket<String>) -> ClientResult<WritePacket<String>> {
        if !self.connected {
            return Err("client proxy is not connected".to_owned());
        }

        self.sent.push(packet);
        Ok(WritePacket::response("ack".to_owned()))
    }

    fn emit(&mut self, packet: ReadPacket<String>) -> ClientResult<()> {
        if !self.connected {
            return Err("client proxy is not connected".to_owned());
        }

        self.emitted.push(packet);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomClientProxy {
    pub custom_class: String,
    pub options: std::collections::BTreeMap<String, String>,
    inner: InMemoryClientProxy,
}

impl CustomClientProxy {
    pub fn new(options: CustomClientOptions) -> Self {
        Self {
            custom_class: options.custom_class,
            options: options.options,
            inner: InMemoryClientProxy::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }
}

impl ClientProxy for CustomClientProxy {
    fn connect(&mut self) -> ClientResult<()> {
        self.inner.connect()
    }

    fn close(&mut self) -> ClientResult<()> {
        self.inner.close()
    }

    fn send(&mut self, packet: ReadPacket<String>) -> ClientResult<WritePacket<String>> {
        self.inner.send(packet)
    }

    fn emit(&mut self, packet: ReadPacket<String>) -> ClientResult<()> {
        self.inner.emit(packet)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientProxyInstance {
    Tcp(TcpClientProxy),
    Redis(RedisClientProxy),
    Nats(NatsClientProxy),
    Mqtt(MqttClientProxy),
    Grpc(GrpcClientProxy),
    Rmq(RmqClientProxy),
    Kafka(KafkaClientProxy),
    Custom(CustomClientProxy),
}

impl ClientProxyInstance {
    pub fn transport(&self) -> Option<super::Transport> {
        match self {
            Self::Tcp(_) => Some(super::Transport::Tcp),
            Self::Redis(_) => Some(super::Transport::Redis),
            Self::Nats(_) => Some(super::Transport::Nats),
            Self::Mqtt(_) => Some(super::Transport::Mqtt),
            Self::Grpc(_) => Some(super::Transport::Grpc),
            Self::Rmq(_) => Some(super::Transport::Rmq),
            Self::Kafka(_) => Some(super::Transport::Kafka),
            Self::Custom(_) => None,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Tcp(_) => "tcp",
            Self::Redis(_) => "redis",
            Self::Nats(_) => "nats",
            Self::Mqtt(_) => "mqtt",
            Self::Grpc(_) => "grpc",
            Self::Rmq(_) => "rmq",
            Self::Kafka(_) => "kafka",
            Self::Custom(_) => "custom",
        }
    }
}

impl ClientProxy for ClientProxyInstance {
    fn connect(&mut self) -> ClientResult<()> {
        match self {
            Self::Tcp(client) => client.connect(),
            Self::Redis(client) => client.connect(),
            Self::Nats(client) => client.connect(),
            Self::Mqtt(client) => client.connect(),
            Self::Grpc(client) => client.connect(),
            Self::Rmq(client) => client.connect(),
            Self::Kafka(client) => client.connect(),
            Self::Custom(client) => client.connect(),
        }
    }

    fn close(&mut self) -> ClientResult<()> {
        match self {
            Self::Tcp(client) => client.close(),
            Self::Redis(client) => client.close(),
            Self::Nats(client) => client.close(),
            Self::Mqtt(client) => client.close(),
            Self::Grpc(client) => client.close(),
            Self::Rmq(client) => client.close(),
            Self::Kafka(client) => client.close(),
            Self::Custom(client) => client.close(),
        }
    }

    fn send(&mut self, packet: ReadPacket<String>) -> ClientResult<WritePacket<String>> {
        match self {
            Self::Tcp(client) => client.send(packet),
            Self::Redis(client) => client.send(packet),
            Self::Nats(client) => client.send(packet),
            Self::Mqtt(client) => client.send(packet),
            Self::Grpc(client) => client.send(packet),
            Self::Rmq(client) => client.send(packet),
            Self::Kafka(client) => client.send(packet),
            Self::Custom(client) => client.send(packet),
        }
    }

    fn emit(&mut self, packet: ReadPacket<String>) -> ClientResult<()> {
        match self {
            Self::Tcp(client) => client.emit(packet),
            Self::Redis(client) => client.emit(packet),
            Self::Nats(client) => client.emit(packet),
            Self::Mqtt(client) => client.emit(packet),
            Self::Grpc(client) => client.emit(packet),
            Self::Rmq(client) => client.emit(packet),
            Self::Kafka(client) => client.emit(packet),
            Self::Custom(client) => client.emit(packet),
        }
    }
}

pub struct ClientProxyFactory;

impl ClientProxyFactory {
    pub fn create(client_options: ClientOptions) -> ClientProxyInstance {
        match client_options {
            ClientOptions::Tcp(options) => ClientProxyInstance::Tcp(TcpClientProxy::new(options)),
            ClientOptions::Redis(options) => {
                ClientProxyInstance::Redis(RedisClientProxy::new(options))
            }
            ClientOptions::Nats(options) => {
                ClientProxyInstance::Nats(NatsClientProxy::new(options))
            }
            ClientOptions::Mqtt(options) => {
                ClientProxyInstance::Mqtt(MqttClientProxy::new(options))
            }
            ClientOptions::Grpc(options) => {
                ClientProxyInstance::Grpc(GrpcClientProxy::new(options))
            }
            ClientOptions::Rmq(options) => ClientProxyInstance::Rmq(RmqClientProxy::new(options)),
            ClientOptions::Kafka(options) => {
                ClientProxyInstance::Kafka(KafkaClientProxy::new(options))
            }
            ClientOptions::Custom(options) => {
                ClientProxyInstance::Custom(CustomClientProxy::new(options))
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientsContainer {
    clients: Vec<ClientProxyInstance>,
}

impl ClientsContainer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_all_clients(&self) -> &[ClientProxyInstance] {
        &self.clients
    }

    pub fn add_client(&mut self, client: ClientProxyInstance) {
        self.clients.push(client);
    }

    pub fn clear(&mut self) {
        self.clients.clear();
    }
}

pub struct ClientsModule;

impl ClientsModule {
    pub fn register(options: ClientsModuleOptions) -> ClientsDynamicModule {
        let providers: Vec<_> = options
            .clients()
            .iter()
            .map(|item| {
                let client = ClientProxyFactory::create(item.options.clone());
                Self::assign_on_app_shutdown_hook(item.name.clone(), client)
            })
            .collect();

        ClientsDynamicModule {
            module: "ClientsModule",
            global: options.is_global(),
            imports: Vec::new(),
            exports: providers.clone(),
            providers,
        }
    }

    pub fn register_async(options: ClientsModuleAsyncOptions) -> ClientsDynamicModule {
        let mut providers = Vec::new();
        let mut imports = Vec::new();
        let mut seen_imports = HashSet::new();

        for item in options.clients() {
            providers.extend(Self::create_async_providers(item));
            providers.extend(item.extra_providers.clone());

            for module in &item.imports {
                if seen_imports.insert(module.clone()) {
                    imports.push(module.clone());
                }
            }
        }

        ClientsDynamicModule {
            module: "ClientsModule",
            global: options.is_global(),
            imports,
            exports: providers.clone(),
            providers,
        }
    }

    fn create_async_providers(
        options: &ClientsProviderAsyncOptions,
    ) -> Vec<ClientsProviderMetadata> {
        if options.use_existing.is_some() || options.use_factory {
            return vec![Self::create_async_options_provider(options)];
        }

        let use_class = options.use_class.clone().expect(
            "ClientsProviderAsyncOptions::use_class is required without use_factory/use_existing",
        );

        vec![
            Self::create_async_options_provider(options),
            ClientsProviderMetadata::class(use_class.clone(), use_class),
        ]
    }

    fn create_async_options_provider(
        options: &ClientsProviderAsyncOptions,
    ) -> ClientsProviderMetadata {
        if options.use_factory {
            return ClientsProviderMetadata::factory(
                options.name.clone(),
                options.inject.clone(),
                ClientsAsyncProviderKind::Factory,
            );
        }

        let injected_options_factory = options
            .use_existing
            .clone()
            .or_else(|| options.use_class.clone())
            .expect("ClientsProviderAsyncOptions requires use_existing, use_class, or use_factory");

        ClientsProviderMetadata::factory(
            options.name.clone(),
            vec![injected_options_factory],
            options.provider_kind(),
        )
    }

    fn assign_on_app_shutdown_hook(
        provide: crate::core::InjectionToken,
        client: ClientProxyInstance,
    ) -> ClientsProviderMetadata {
        ClientsProviderMetadata::value(provide, client.transport(), true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::InjectionToken;
    use crate::microservices::patterns::MicroservicePattern;
    use crate::microservices::{
        ClientProviderOptions, ClientsModuleAsyncOptionsConfig, ClientsModuleOptionsConfig,
        ClientsProviderAsyncOptions, CustomClientOptions, GrpcOptions, KafkaOptions, MqttOptions,
        NatsOptions, RedisOptions, RmqOptions, Transport,
    };

    #[test]
    fn client_proxy_requires_connect_before_send_or_emit() {
        let mut client = InMemoryClientProxy::new();
        let packet = ReadPacket::new(MicroservicePattern::from("sum"), "1,2".to_owned());

        assert!(client.send(packet.clone()).is_err());
        client.connect().unwrap();
        assert!(client.send(packet.clone()).is_ok());
        assert!(client.emit(packet).is_ok());
        assert_eq!(client.sent().len(), 1);
        assert_eq!(client.emitted().len(), 1);
    }

    #[test]
    fn client_observer_events_match_upstream_create_observer_packet_flow() {
        assert_eq!(
            create_observer_events(WritePacket::<String, _>::error("boom".to_owned())),
            vec![ClientObserverSignal::Error("boom".to_owned())]
        );
        assert_eq!(
            create_observer_events(WritePacket::<_, String>::response("value".to_owned())),
            vec![ClientObserverSignal::Next(Some("value".to_owned()))]
        );
        assert_eq!(
            create_observer_events(
                WritePacket::<_, String>::response("value".to_owned()).disposed()
            ),
            vec![
                ClientObserverSignal::Next(Some("value".to_owned())),
                ClientObserverSignal::Complete,
            ]
        );
        assert_eq!(
            create_observer_events(WritePacket::<String, String> {
                err: None,
                response: None,
                is_disposed: true,
                status: None,
                id: None,
            }),
            vec![ClientObserverSignal::Complete]
        );
    }

    #[test]
    fn client_proxy_validates_nil_pattern_or_data_like_send_and_emit() {
        assert_eq!(
            read_packet_from_parts::<String, MicroservicePattern>(None, Some("data".to_owned()))
                .unwrap_err()
                .to_string(),
            "The invalid data or message pattern (undefined/null)"
        );
        assert_eq!(
            read_packet_from_parts(
                Some(MicroservicePattern::from("sum")),
                Some("data".to_owned())
            )
            .unwrap(),
            ReadPacket::new(MicroservicePattern::from("sum"), "data".to_owned())
        );
    }

    #[test]
    fn client_status_replay_is_distinct_and_keeps_latest() {
        let mut client = InMemoryClientProxy::new();

        client.connect().unwrap();
        client.connect().unwrap();
        client.close().unwrap();

        assert_eq!(
            client.status().emitted(),
            &["connected".to_owned(), "closed".to_owned()]
        );
        assert_eq!(client.status().latest(), Some(&"closed".to_owned()));
    }

    #[test]
    fn assign_packet_id_adds_unique_packet_ids() {
        let first = assign_packet_id(ReadPacket::new(MicroservicePattern::from("sum"), "1"));
        let second = assign_packet_id(ReadPacket::new(MicroservicePattern::from("sum"), "2"));

        assert!(first.id.is_some());
        assert!(second.id.is_some());
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn client_proxy_factory_selects_transport_clients_and_defaults_to_tcp() {
        assert!(matches!(
            ClientProxyFactory::create(ClientOptions::default()),
            ClientProxyInstance::Tcp(_)
        ));
        assert!(matches!(
            ClientProxyFactory::create(ClientOptions::Redis(RedisOptions::default())),
            ClientProxyInstance::Redis(_)
        ));
        assert!(matches!(
            ClientProxyFactory::create(ClientOptions::Nats(NatsOptions::default())),
            ClientProxyInstance::Nats(_)
        ));
        assert!(matches!(
            ClientProxyFactory::create(ClientOptions::Mqtt(MqttOptions::default())),
            ClientProxyInstance::Mqtt(_)
        ));
        assert!(matches!(
            ClientProxyFactory::create(ClientOptions::Grpc(GrpcOptions::default())),
            ClientProxyInstance::Grpc(_)
        ));
        assert!(matches!(
            ClientProxyFactory::create(ClientOptions::Rmq(RmqOptions::default())),
            ClientProxyInstance::Rmq(_)
        ));
        assert!(matches!(
            ClientProxyFactory::create(ClientOptions::Kafka(KafkaOptions::default())),
            ClientProxyInstance::Kafka(_)
        ));
    }

    #[test]
    fn client_proxy_factory_preserves_custom_client_options() {
        let proxy = ClientProxyFactory::create(ClientOptions::Custom(
            CustomClientOptions::new("MyClient").with_option("url", "memory://test"),
        ));

        match proxy {
            ClientProxyInstance::Custom(client) => {
                assert_eq!(client.custom_class, "MyClient");
                assert_eq!(
                    client.options.get("url").map(String::as_str),
                    Some("memory://test")
                );
            }
            other => panic!("expected custom client, got {}", other.kind()),
        }
    }

    #[test]
    fn clients_container_adds_lists_and_clears_clients() {
        let mut container = ClientsContainer::new();
        container.add_client(ClientProxyFactory::create(ClientOptions::default()));
        container.add_client(ClientProxyFactory::create(ClientOptions::Redis(
            RedisOptions::default(),
        )));

        assert_eq!(container.get_all_clients().len(), 2);
        assert_eq!(
            container.get_all_clients()[0].transport(),
            Some(Transport::Tcp)
        );
        container.clear();
        assert!(container.get_all_clients().is_empty());
    }

    #[test]
    fn clients_module_register_returns_value_providers_and_exports() {
        let dynamic_module =
            ClientsModule::register(ClientsModuleOptions::Config(ClientsModuleOptionsConfig {
                clients: vec![
                    ClientProviderOptions::new("tcp", ClientOptions::default()),
                    ClientProviderOptions::new(
                        "kafka",
                        ClientOptions::Kafka(KafkaOptions::default()),
                    ),
                ],
                is_global: true,
            }));

        assert_eq!(dynamic_module.module, "ClientsModule");
        assert!(dynamic_module.global);
        assert_eq!(dynamic_module.providers, dynamic_module.exports);
        assert_eq!(dynamic_module.providers.len(), 2);
        assert!(matches!(
            &dynamic_module.providers[0],
            ClientsProviderMetadata::Value {
                provide,
                client_transport: Some(Transport::Tcp),
                shutdown_hook_assigned: true,
            } if provide == &InjectionToken::named("tcp")
        ));
        assert!(matches!(
            &dynamic_module.providers[1],
            ClientsProviderMetadata::Value {
                provide,
                client_transport: Some(Transport::Kafka),
                shutdown_hook_assigned: true,
            } if provide == &InjectionToken::named("kafka")
        ));
    }

    #[test]
    fn clients_module_register_async_models_factory_class_existing_and_import_dedup() {
        let extra = ClientsProviderMetadata::class(
            InjectionToken::named("Extra"),
            InjectionToken::named("Extra"),
        );
        let async_options = ClientsModuleAsyncOptions::Config(ClientsModuleAsyncOptionsConfig {
            clients: vec![
                ClientsProviderAsyncOptions::use_factory("factory")
                    .with_import("ConfigModule")
                    .with_inject(InjectionToken::named("ConfigService"))
                    .with_extra_provider(extra.clone()),
                ClientsProviderAsyncOptions::use_class(
                    "class",
                    InjectionToken::named("OptionsFactory"),
                )
                .with_import("ConfigModule"),
                ClientsProviderAsyncOptions::use_existing(
                    "existing",
                    InjectionToken::named("ExistingFactory"),
                )
                .with_import("SharedModule"),
            ],
            is_global: false,
        });

        let dynamic_module = ClientsModule::register_async(async_options);

        assert_eq!(
            dynamic_module.imports,
            vec!["ConfigModule".to_owned(), "SharedModule".to_owned()]
        );
        assert_eq!(dynamic_module.exports, dynamic_module.providers);
        assert_eq!(dynamic_module.providers.len(), 5);
        assert!(dynamic_module.providers.contains(&extra));
        assert!(matches!(
            &dynamic_module.providers[0],
            ClientsProviderMetadata::Factory {
                provide,
                inject,
                source: ClientsAsyncProviderKind::Factory,
                shutdown_hook_assigned: true,
            } if provide == &InjectionToken::named("factory")
                && inject == &vec![InjectionToken::named("ConfigService")]
        ));
        assert!(matches!(
            &dynamic_module.providers[2],
            ClientsProviderMetadata::Factory {
                provide,
                inject,
                source: ClientsAsyncProviderKind::Class,
                shutdown_hook_assigned: true,
            } if provide == &InjectionToken::named("class")
                && inject == &vec![InjectionToken::named("OptionsFactory")]
        ));
        assert!(matches!(
            &dynamic_module.providers[3],
            ClientsProviderMetadata::Class { provide, use_class }
                if provide == &InjectionToken::named("OptionsFactory")
                    && use_class == &InjectionToken::named("OptionsFactory")
        ));
        assert!(matches!(
            &dynamic_module.providers[4],
            ClientsProviderMetadata::Factory {
                provide,
                inject,
                source: ClientsAsyncProviderKind::Existing,
                shutdown_hook_assigned: true,
            } if provide == &InjectionToken::named("existing")
                && inject == &vec![InjectionToken::named("ExistingFactory")]
        ));
    }
}
