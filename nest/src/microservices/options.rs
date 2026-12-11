//! Typed transport option records from upstream microservice option interfaces.

use std::collections::BTreeMap;

use crate::core::InjectionToken;

use super::enums::Transport;
use super::tcp::TcpOptions;

pub const REQUEST_TOKEN: &str = "REQUEST";
pub const CONTEXT_TOKEN: &str = REQUEST_TOKEN;

pub fn context_token() -> InjectionToken {
    InjectionToken::named(CONTEXT_TOKEN)
}

/// Redis transport options; network clients can be wired in when dependencies are allowed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RedisOptions {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub retry_attempts: Option<u32>,
    pub retry_delay_ms: Option<u64>,
    pub wildcards: bool,
    pub extra: BTreeMap<String, String>,
}

impl RedisOptions {
    pub const TRANSPORT: Transport = Transport::Redis;
}

/// NATS transport options; network clients can be wired in when dependencies are allowed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NatsOptions {
    pub servers: Vec<String>,
    pub queue: Option<String>,
    pub headers: BTreeMap<String, String>,
    pub graceful_shutdown: bool,
    pub extra: BTreeMap<String, String>,
}

impl NatsOptions {
    pub const TRANSPORT: Transport = Transport::Nats;
}

/// MQTT transport options; network clients can be wired in when dependencies are allowed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MqttOptions {
    pub url: Option<String>,
    pub qos: Option<u8>,
    pub user_properties: BTreeMap<String, Vec<String>>,
    pub extra: BTreeMap<String, String>,
}

impl MqttOptions {
    pub const TRANSPORT: Transport = Transport::Mqtt;
}

/// Kafka transport options; producer/consumer clients can be wired in later.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KafkaOptions {
    pub postfix_id: Option<String>,
    pub client_id: Option<String>,
    pub brokers: Vec<String>,
    pub group_id: Option<String>,
    pub producer_only_mode: bool,
    pub extra: BTreeMap<String, String>,
}

impl KafkaOptions {
    pub const TRANSPORT: Transport = Transport::Kafka;
}

/// RabbitMQ transport options; AMQP clients can be wired in when dependencies are allowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmqOptions {
    pub urls: Vec<String>,
    pub queue: Option<String>,
    pub prefetch_count: Option<u16>,
    pub no_ack: bool,
    pub reply_queue: String,
    pub persistent: bool,
    pub headers: BTreeMap<String, String>,
    pub wildcards: bool,
    pub extra: BTreeMap<String, String>,
}

impl Default for RmqOptions {
    fn default() -> Self {
        Self {
            urls: Vec::new(),
            queue: None,
            prefetch_count: None,
            no_ack: false,
            reply_queue: "amq.rabbitmq.reply-to".to_owned(),
            persistent: false,
            headers: BTreeMap::new(),
            wildcards: false,
            extra: BTreeMap::new(),
        }
    }
}

impl RmqOptions {
    pub const TRANSPORT: Transport = Transport::Rmq;
}

/// gRPC transport options; tonic/prost integration can be wired in later.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrpcOptions {
    pub url: Option<String>,
    pub package: Vec<String>,
    pub proto_path: Vec<String>,
    pub graceful_shutdown: bool,
    pub max_send_message_length: Option<usize>,
    pub max_receive_message_length: Option<usize>,
    pub extra: BTreeMap<String, String>,
}

impl GrpcOptions {
    pub const TRANSPORT: Transport = Transport::Grpc;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CustomClientOptions {
    pub custom_class: String,
    pub options: BTreeMap<String, String>,
}

impl CustomClientOptions {
    pub fn new(custom_class: impl Into<String>) -> Self {
        Self {
            custom_class: custom_class.into(),
            options: BTreeMap::new(),
        }
    }

    pub fn with_option(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.insert(key.into(), value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientOptions {
    Tcp(TcpOptions),
    Redis(RedisOptions),
    Nats(NatsOptions),
    Mqtt(MqttOptions),
    Grpc(GrpcOptions),
    Rmq(RmqOptions),
    Kafka(KafkaOptions),
    Custom(CustomClientOptions),
}

impl Default for ClientOptions {
    fn default() -> Self {
        Self::Tcp(TcpOptions::default())
    }
}

impl ClientOptions {
    pub fn transport(&self) -> Option<Transport> {
        match self {
            Self::Tcp(_) => Some(Transport::Tcp),
            Self::Redis(_) => Some(Transport::Redis),
            Self::Nats(_) => Some(Transport::Nats),
            Self::Mqtt(_) => Some(Transport::Mqtt),
            Self::Grpc(_) => Some(Transport::Grpc),
            Self::Rmq(_) => Some(Transport::Rmq),
            Self::Kafka(_) => Some(Transport::Kafka),
            Self::Custom(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MicroserviceOptions {
    Tcp(TcpOptions),
    Redis(RedisOptions),
    Nats(NatsOptions),
    Mqtt(MqttOptions),
    Grpc(GrpcOptions),
    Rmq(RmqOptions),
    Kafka(KafkaOptions),
}

impl Default for MicroserviceOptions {
    fn default() -> Self {
        Self::Tcp(TcpOptions::default())
    }
}

impl MicroserviceOptions {
    pub fn transport(&self) -> Transport {
        match self {
            Self::Tcp(_) => Transport::Tcp,
            Self::Redis(_) => Transport::Redis,
            Self::Nats(_) => Transport::Nats,
            Self::Mqtt(_) => Transport::Mqtt,
            Self::Grpc(_) => Transport::Grpc,
            Self::Rmq(_) => Transport::Rmq,
            Self::Kafka(_) => Transport::Kafka,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientProviderOptions {
    pub name: InjectionToken,
    pub options: ClientOptions,
}

impl ClientProviderOptions {
    pub fn new(name: impl Into<String>, options: ClientOptions) -> Self {
        Self {
            name: InjectionToken::named(name),
            options,
        }
    }

    pub fn with_token(name: InjectionToken, options: ClientOptions) -> Self {
        Self { name, options }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientsModuleOptionsConfig {
    pub clients: Vec<ClientProviderOptions>,
    pub is_global: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientsModuleOptions {
    Clients(Vec<ClientProviderOptions>),
    Config(ClientsModuleOptionsConfig),
}

impl ClientsModuleOptions {
    pub fn clients(&self) -> &[ClientProviderOptions] {
        match self {
            Self::Clients(clients) => clients,
            Self::Config(config) => &config.clients,
        }
    }

    pub fn is_global(&self) -> bool {
        matches!(self, Self::Config(config) if config.is_global)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientsAsyncProviderKind {
    Factory,
    Existing,
    Class,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientsProviderAsyncOptions {
    pub name: InjectionToken,
    pub imports: Vec<String>,
    pub use_existing: Option<InjectionToken>,
    pub use_class: Option<InjectionToken>,
    pub use_factory: bool,
    pub inject: Vec<InjectionToken>,
    pub extra_providers: Vec<ClientsProviderMetadata>,
}

impl ClientsProviderAsyncOptions {
    pub fn use_factory(name: impl Into<String>) -> Self {
        Self {
            name: InjectionToken::named(name),
            imports: Vec::new(),
            use_existing: None,
            use_class: None,
            use_factory: true,
            inject: Vec::new(),
            extra_providers: Vec::new(),
        }
    }

    pub fn use_existing(name: impl Into<String>, existing: InjectionToken) -> Self {
        Self {
            name: InjectionToken::named(name),
            imports: Vec::new(),
            use_existing: Some(existing),
            use_class: None,
            use_factory: false,
            inject: Vec::new(),
            extra_providers: Vec::new(),
        }
    }

    pub fn use_class(name: impl Into<String>, class: InjectionToken) -> Self {
        Self {
            name: InjectionToken::named(name),
            imports: Vec::new(),
            use_existing: None,
            use_class: Some(class),
            use_factory: false,
            inject: Vec::new(),
            extra_providers: Vec::new(),
        }
    }

    pub fn with_import(mut self, module: impl Into<String>) -> Self {
        self.imports.push(module.into());
        self
    }

    pub fn with_inject(mut self, token: InjectionToken) -> Self {
        self.inject.push(token);
        self
    }

    pub fn with_extra_provider(mut self, provider: ClientsProviderMetadata) -> Self {
        self.extra_providers.push(provider);
        self
    }

    pub fn provider_kind(&self) -> ClientsAsyncProviderKind {
        if self.use_factory {
            ClientsAsyncProviderKind::Factory
        } else if self.use_existing.is_some() {
            ClientsAsyncProviderKind::Existing
        } else {
            ClientsAsyncProviderKind::Class
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientsModuleAsyncOptionsConfig {
    pub clients: Vec<ClientsProviderAsyncOptions>,
    pub is_global: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientsModuleAsyncOptions {
    Clients(Vec<ClientsProviderAsyncOptions>),
    Config(ClientsModuleAsyncOptionsConfig),
}

impl ClientsModuleAsyncOptions {
    pub fn clients(&self) -> &[ClientsProviderAsyncOptions] {
        match self {
            Self::Clients(clients) => clients,
            Self::Config(config) => &config.clients,
        }
    }

    pub fn is_global(&self) -> bool {
        matches!(self, Self::Config(config) if config.is_global)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientsProviderMetadata {
    Value {
        provide: InjectionToken,
        client_transport: Option<Transport>,
        shutdown_hook_assigned: bool,
    },
    Factory {
        provide: InjectionToken,
        inject: Vec<InjectionToken>,
        source: ClientsAsyncProviderKind,
        shutdown_hook_assigned: bool,
    },
    Class {
        provide: InjectionToken,
        use_class: InjectionToken,
    },
}

impl ClientsProviderMetadata {
    pub fn token(&self) -> &InjectionToken {
        match self {
            Self::Value { provide, .. } => provide,
            Self::Factory { provide, .. } => provide,
            Self::Class { provide, .. } => provide,
        }
    }

    pub fn value(
        provide: InjectionToken,
        client_transport: Option<Transport>,
        shutdown_hook_assigned: bool,
    ) -> Self {
        Self::Value {
            provide,
            client_transport,
            shutdown_hook_assigned,
        }
    }

    pub fn factory(
        provide: InjectionToken,
        inject: Vec<InjectionToken>,
        source: ClientsAsyncProviderKind,
    ) -> Self {
        Self::Factory {
            provide,
            inject,
            source,
            shutdown_hook_assigned: true,
        }
    }

    pub fn class(provide: InjectionToken, use_class: InjectionToken) -> Self {
        Self::Class { provide, use_class }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientsDynamicModule {
    pub module: &'static str,
    pub global: bool,
    pub imports: Vec<String>,
    pub providers: Vec<ClientsProviderMetadata>,
    pub exports: Vec<ClientsProviderMetadata>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_options_expose_transport_identity() {
        assert_eq!(RedisOptions::TRANSPORT, Transport::Redis);
        assert_eq!(NatsOptions::TRANSPORT, Transport::Nats);
        assert_eq!(MqttOptions::TRANSPORT, Transport::Mqtt);
        assert_eq!(KafkaOptions::TRANSPORT, Transport::Kafka);
        assert_eq!(RmqOptions::TRANSPORT, Transport::Rmq);
        assert_eq!(GrpcOptions::TRANSPORT, Transport::Grpc);
    }

    #[test]
    fn rmq_default_reply_queue_matches_upstream_default() {
        assert_eq!(RmqOptions::default().reply_queue, "amq.rabbitmq.reply-to");
    }

    #[test]
    fn client_options_default_to_tcp_and_expose_transport() {
        assert_eq!(ClientOptions::default().transport(), Some(Transport::Tcp));
        assert_eq!(
            ClientOptions::Redis(RedisOptions::default()).transport(),
            Some(Transport::Redis)
        );
        assert_eq!(
            ClientOptions::Custom(CustomClientOptions::new("Custom")).transport(),
            None
        );
    }

    #[test]
    fn microservice_options_default_to_tcp_and_expose_transport() {
        assert_eq!(MicroserviceOptions::default().transport(), Transport::Tcp);
        assert_eq!(
            MicroserviceOptions::Kafka(KafkaOptions::default()).transport(),
            Transport::Kafka
        );
        assert_eq!(
            MicroserviceOptions::Grpc(GrpcOptions::default()).transport(),
            Transport::Grpc
        );
    }

    #[test]
    fn clients_module_option_shapes_match_upstream_array_or_config_forms() {
        let client = ClientProviderOptions::new("math", ClientOptions::default());
        let array = ClientsModuleOptions::Clients(vec![client.clone()]);
        let config = ClientsModuleOptions::Config(ClientsModuleOptionsConfig {
            clients: vec![client],
            is_global: true,
        });

        assert_eq!(array.clients().len(), 1);
        assert!(!array.is_global());
        assert_eq!(config.clients().len(), 1);
        assert!(config.is_global());
    }

    #[test]
    fn context_token_aliases_core_request_token() {
        assert_eq!(CONTEXT_TOKEN, "REQUEST");
        assert_eq!(context_token(), InjectionToken::named("REQUEST"));
    }
}
