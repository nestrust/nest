//! Source: nestjs-upstream/packages/websockets/sockets-container.ts.

use std::collections::HashMap;

use crate::websockets::decorators::socket_gateway_decorator::WebSocketGatewayMetadata;
use crate::websockets::interfaces::gateway_metadata_interface::{
    GatewayMetadata, GatewayNamespace, SocketIoCompatibility, WebSocketTransport,
};
use crate::websockets::interfaces::server_and_event_streams_host_interface::ServerAndEventStreamsHost;

pub trait SocketContainerOptions {
    fn socket_container_token(&self) -> String;
}

impl SocketContainerOptions for GatewayMetadata {
    fn socket_container_token(&self) -> String {
        let namespace = match &self.namespace {
            Some(GatewayNamespace::Exact(value)) => format!("exact:{value}"),
            Some(GatewayNamespace::Pattern(value)) => format!("pattern:{value}"),
            None => "none".to_owned(),
        };
        let transports = self
            .transports
            .iter()
            .map(|transport| match transport {
                WebSocketTransport::Polling => "polling",
                WebSocketTransport::WebSocket => "websocket",
            })
            .collect::<Vec<_>>()
            .join(",");

        [
            format!("namespace={namespace}"),
            format!("path={}", option_str_token(self.path.as_deref())),
            format!("serveClient={}", option_bool_token(self.serve_client)),
            format!(
                "connectTimeout={}",
                option_u64_token(self.connect_timeout_ms)
            ),
            format!("pingTimeout={}", option_u64_token(self.ping_timeout_ms)),
            format!("pingInterval={}", option_u64_token(self.ping_interval_ms)),
            format!(
                "upgradeTimeout={}",
                option_u64_token(self.upgrade_timeout_ms)
            ),
            format!(
                "maxHttpBufferSize={}",
                self.max_http_buffer_size
                    .map_or_else(|| "none".to_owned(), |value| value.to_string())
            ),
            format!("transports=[{transports}]"),
            format!("allowUpgrades={}", option_bool_token(self.allow_upgrades)),
            format!(
                "perMessageDeflate={}",
                option_bool_token(self.per_message_deflate)
            ),
            format!(
                "httpCompression={}",
                option_bool_token(self.http_compression)
            ),
            format!(
                "allowEIO3={}",
                self.socket_io_compatibility == SocketIoCompatibility::AllowEngineIo3
            ),
            format!("destroyUpgrade={}", option_bool_token(self.destroy_upgrade)),
            format!(
                "destroyUpgradeTimeout={}",
                option_u64_token(self.destroy_upgrade_timeout_ms)
            ),
        ]
        .join(";")
    }
}

impl SocketContainerOptions for WebSocketGatewayMetadata {
    fn socket_container_token(&self) -> String {
        format!(
            "port={};{}",
            self.port,
            self.options.socket_container_token()
        )
    }
}

fn option_str_token(value: Option<&str>) -> String {
    value.map_or_else(|| "none".to_owned(), |value| format!("str:{value}"))
}

fn option_bool_token(value: Option<bool>) -> String {
    value.map_or_else(|| "none".to_owned(), |value| value.to_string())
}

fn option_u64_token(value: Option<u64>) -> String {
    value.map_or_else(|| "none".to_owned(), |value| value.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketsContainer<TServer, TOptions = GatewayMetadata>
where
    TOptions: SocketContainerOptions,
{
    server_and_event_streams_hosts: HashMap<String, ServerAndEventStreamsHost<TServer>>,
    _options: std::marker::PhantomData<TOptions>,
}

impl<TServer, TOptions> Default for SocketsContainer<TServer, TOptions>
where
    TOptions: SocketContainerOptions,
{
    fn default() -> Self {
        Self {
            server_and_event_streams_hosts: HashMap::new(),
            _options: std::marker::PhantomData,
        }
    }
}

impl<TServer, TOptions> SocketsContainer<TServer, TOptions>
where
    TOptions: SocketContainerOptions,
{
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_all(&self) -> &HashMap<String, ServerAndEventStreamsHost<TServer>> {
        &self.server_and_event_streams_hosts
    }

    pub fn get_all_mut(&mut self) -> &mut HashMap<String, ServerAndEventStreamsHost<TServer>> {
        &mut self.server_and_event_streams_hosts
    }

    pub fn get_one_by_config(
        &self,
        options: &TOptions,
    ) -> Option<&ServerAndEventStreamsHost<TServer>> {
        let unique_token = self.generate_hash_by_options(options);
        self.server_and_event_streams_hosts.get(&unique_token)
    }

    pub fn add_one(&mut self, options: &TOptions, host: ServerAndEventStreamsHost<TServer>) {
        let unique_token = self.generate_hash_by_options(options);
        self.server_and_event_streams_hosts
            .insert(unique_token, host);
    }

    pub fn clear(&mut self) {
        self.server_and_event_streams_hosts.clear();
    }

    pub fn generate_hash_by_options(&self, options: &TOptions) -> String {
        options.socket_container_token()
    }
}
