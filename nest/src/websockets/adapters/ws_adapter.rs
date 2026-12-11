//! Transport adapter traits for WebSocket gateways.
//!
//! Source parity:
//! - `packages/websockets/adapters/ws-adapter.ts`
//! - `packages/platform-ws/adapters/ws-adapter.ts`
//! - `packages/platform-socket.io/adapters/io-adapter.ts`

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::websockets::interfaces::gateway_metadata_interface::{
    GatewayMetadata, GatewayNamespace,
};
use crate::websockets::interfaces::ws_response_interface::WsResponse;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsAdapterError {
    pub message: String,
}

impl WsAdapterError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageHandler {
    pub message: String,
    pub callback_name: String,
    pub is_ack_handled_manually: bool,
}

impl MessageHandler {
    pub fn new(message: impl Into<String>, callback_name: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            callback_name: callback_name.into(),
            is_ack_handled_manually: false,
        }
    }

    pub fn with_manual_ack(mut self) -> Self {
        self.is_ack_handled_manually = true;
        self
    }
}

pub trait BaseWsInstance {
    fn on(&mut self, event: &str, callback_name: &str);

    fn close(&mut self) -> Result<(), WsAdapterError>;
}

pub trait WebSocketAdapter {
    type Server: BaseWsInstance;
    type Client: BaseWsInstance;
    type Options;

    fn create(&self, port: u16, options: Option<Self::Options>) -> Self::Server;

    fn bind_client_connect(&self, server: &mut Self::Server, callback_name: &str) {
        server.on("connection", callback_name);
    }

    fn bind_client_disconnect(&self, client: &mut Self::Client, callback_name: &str) {
        client.on("disconnect", callback_name);
    }

    fn bind_message_handlers(
        &self,
        client: &mut Self::Client,
        handlers: &[MessageHandler],
    ) -> Result<(), WsAdapterError>;

    fn close(&self, server: &mut Self::Server) -> Result<(), WsAdapterError> {
        server.close()
    }

    fn dispose(&self) -> Result<(), WsAdapterError> {
        Ok(())
    }
}

pub trait WsAdapter: WebSocketAdapter {}

impl<T> WsAdapter for T where T: WebSocketAdapter {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WsAdapterSkeleton {
    pub force_close_connections: bool,
}

impl WsAdapterSkeleton {
    pub fn new() -> Self {
        Self::default()
    }
}

const UNDERLYING_HTTP_SERVER_PORT: u16 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformWsReadyState {
    Connecting = 0,
    Open = 1,
    Closing = 2,
    Closed = 3,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformWsClient {
    pub ready_state: PlatformWsReadyState,
    pub events: Vec<(String, String)>,
    pub sent_messages: Vec<String>,
    pub terminated: bool,
}

impl Default for PlatformWsClient {
    fn default() -> Self {
        Self {
            ready_state: PlatformWsReadyState::Open,
            events: Vec::new(),
            sent_messages: Vec::new(),
            terminated: false,
        }
    }
}

impl PlatformWsClient {
    pub fn send_json_response(&mut self, response: &serde_json::Value) {
        if self.ready_state == PlatformWsReadyState::Open {
            self.sent_messages.push(response.to_string());
        }
    }

    pub fn terminate(&mut self) {
        self.terminated = true;
        self.ready_state = PlatformWsReadyState::Closed;
    }
}

impl BaseWsInstance for PlatformWsClient {
    fn on(&mut self, event: &str, callback_name: &str) {
        self.events
            .push((event.to_owned(), callback_name.to_owned()));
    }

    fn close(&mut self) -> Result<(), WsAdapterError> {
        self.ready_state = PlatformWsReadyState::Closed;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformWsServer {
    pub port: u16,
    pub path: Option<String>,
    pub namespace: Option<GatewayNamespace>,
    pub no_server: bool,
    pub events: Vec<(String, String)>,
    pub clients: Vec<PlatformWsClient>,
    pub closed: bool,
    pub error_handler_bound: bool,
}

impl Default for PlatformWsServer {
    fn default() -> Self {
        Self {
            port: UNDERLYING_HTTP_SERVER_PORT,
            path: None,
            namespace: None,
            no_server: false,
            events: Vec::new(),
            clients: Vec::new(),
            closed: false,
            error_handler_bound: false,
        }
    }
}

impl PlatformWsServer {
    pub fn with_client(mut self, client: PlatformWsClient) -> Self {
        self.clients.push(client);
        self
    }
}

impl BaseWsInstance for PlatformWsServer {
    fn on(&mut self, event: &str, callback_name: &str) {
        self.events
            .push((event.to_owned(), callback_name.to_owned()));
    }

    fn close(&mut self) -> Result<(), WsAdapterError> {
        self.closed = true;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformHttpServer {
    pub port: u16,
    pub listening: bool,
    pub closed: bool,
}

impl PlatformHttpServer {
    fn new(port: u16, listening: bool) -> Self {
        Self {
            port,
            listening,
            closed: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedWsMessage {
    pub event: String,
    pub data: serde_json::Value,
}

pub type PlatformWsMessageParser = fn(&[u8]) -> Result<Option<ParsedWsMessage>, WsAdapterError>;

#[derive(Debug, Clone)]
pub struct PlatformWsCreateOptions {
    pub namespace: Option<GatewayNamespace>,
    pub server: Option<PlatformWsServer>,
    pub path: Option<String>,
}

impl PlatformWsCreateOptions {
    pub fn from_gateway_metadata(metadata: GatewayMetadata) -> Self {
        Self {
            namespace: metadata.namespace,
            server: None,
            path: metadata.path,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlatformWsHandlerInvocation {
    pub callback_name: String,
    pub event: String,
    pub data: serde_json::Value,
}

#[derive(Debug)]
pub struct PlatformWsAdapter {
    force_close_connections: Cell<bool>,
    http_servers_registry: RefCell<HashMap<u16, PlatformHttpServer>>,
    ws_servers_registry: RefCell<HashMap<u16, Vec<PlatformWsServer>>>,
    message_parser: Cell<PlatformWsMessageParser>,
}

impl Default for PlatformWsAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformWsAdapter {
    pub fn new() -> Self {
        Self {
            force_close_connections: Cell::new(false),
            http_servers_registry: RefCell::new(HashMap::new()),
            ws_servers_registry: RefCell::new(HashMap::new()),
            message_parser: Cell::new(default_ws_message_parser),
        }
    }

    pub fn force_close_connections(&self) -> bool {
        self.force_close_connections.get()
    }

    pub fn set_force_close_connections(&self, value: bool) {
        self.force_close_connections.set(value);
    }

    pub fn set_message_parser(&self, parser: PlatformWsMessageParser) {
        self.message_parser.set(parser);
    }

    pub fn http_servers_registry(&self) -> HashMap<u16, PlatformHttpServer> {
        self.http_servers_registry.borrow().clone()
    }

    pub fn ws_servers_registry(&self) -> HashMap<u16, Vec<PlatformWsServer>> {
        self.ws_servers_registry.borrow().clone()
    }

    pub fn create_platform_ws(
        &self,
        port: u16,
        options: Option<PlatformWsCreateOptions>,
    ) -> Result<PlatformWsServer, WsAdapterError> {
        let options = options.unwrap_or(PlatformWsCreateOptions {
            namespace: None,
            server: None,
            path: None,
        });

        if options.namespace.is_some() {
            return Err(WsAdapterError::new(
                "\"WsAdapter\" does not support namespaces. If you need namespaces in your project, consider using the \"@nestjs/platform-socket.io\" package instead.",
            ));
        }

        if port == UNDERLYING_HTTP_SERVER_PORT {
            self.ensure_http_server_exists(port, false);
            let mut ws_server = self.bind_error_handler(PlatformWsServer {
                port,
                path: options.path.clone(),
                no_server: true,
                ..PlatformWsServer::default()
            });
            if let Some(path) = options.path {
                self.add_ws_server_to_registry(&mut ws_server, port, &path);
            }
            return Ok(ws_server);
        }

        if let Some(server) = options.server {
            return Ok(server);
        }

        if let Some(path) = options.path {
            self.ensure_http_server_exists(port, true);
            let mut ws_server = self.bind_error_handler(PlatformWsServer {
                port,
                path: Some(path.clone()),
                no_server: true,
                ..PlatformWsServer::default()
            });
            self.add_ws_server_to_registry(&mut ws_server, port, &path);
            return Ok(ws_server);
        }

        Ok(self.bind_error_handler(PlatformWsServer {
            port,
            ..PlatformWsServer::default()
        }))
    }

    pub fn bind_message_handler(
        &self,
        data: &[u8],
        handlers: &[MessageHandler],
    ) -> Option<PlatformWsHandlerInvocation> {
        let message = (self.message_parser.get())(data).ok().flatten()?;
        let handler = handlers
            .iter()
            .find(|handler| handler.message == message.event)?;

        Some(PlatformWsHandlerInvocation {
            callback_name: handler.callback_name.clone(),
            event: message.event,
            data: message.data,
        })
    }

    pub fn select_ws_server_for_upgrade(
        &self,
        port: u16,
        request_url: &str,
        host: &str,
    ) -> Result<Option<PlatformWsServer>, WsAdapterError> {
        let pathname = parse_upgrade_pathname(request_url, host)?;
        let registry = self.ws_servers_registry.borrow();
        let Some(ws_servers_collection) = registry.get(&port) else {
            return Ok(None);
        };

        Ok(ws_servers_collection
            .iter()
            .find(|server| server.path.as_deref() == Some(pathname.as_str()))
            .cloned())
    }

    pub fn bind_error_handler(&self, mut server: PlatformWsServer) -> PlatformWsServer {
        server.error_handler_bound = true;
        server
    }

    fn ensure_http_server_exists(&self, port: u16, listening: bool) {
        let mut registry = self.http_servers_registry.borrow_mut();
        registry
            .entry(port)
            .or_insert_with(|| PlatformHttpServer::new(port, listening));
    }

    fn add_ws_server_to_registry(&self, ws_server: &mut PlatformWsServer, port: u16, path: &str) {
        ws_server.path = Some(normalize_path(path));
        self.ws_servers_registry
            .borrow_mut()
            .entry(port)
            .or_default()
            .push(ws_server.clone());
    }
}

impl WebSocketAdapter for PlatformWsAdapter {
    type Server = PlatformWsServer;
    type Client = PlatformWsClient;
    type Options = GatewayMetadata;

    fn create(&self, port: u16, options: Option<Self::Options>) -> Self::Server {
        let options = options.map(PlatformWsCreateOptions::from_gateway_metadata);
        self.create_platform_ws(port, options)
            .unwrap_or_else(|error| panic!("{}", error.message))
    }

    fn bind_message_handlers(
        &self,
        client: &mut Self::Client,
        handlers: &[MessageHandler],
    ) -> Result<(), WsAdapterError> {
        for handler in handlers {
            client.on("message", &handler.callback_name);
        }
        Ok(())
    }

    fn bind_client_disconnect(&self, client: &mut Self::Client, callback_name: &str) {
        client.on("close", callback_name);
    }

    fn close(&self, server: &mut Self::Server) -> Result<(), WsAdapterError> {
        for client in &mut server.clients {
            client.terminate();
        }
        server.close()
    }

    fn dispose(&self) -> Result<(), WsAdapterError> {
        for (port, server) in self.http_servers_registry.borrow_mut().iter_mut() {
            if *port != UNDERLYING_HTTP_SERVER_PORT {
                server.closed = true;
            }
        }
        self.http_servers_registry.borrow_mut().clear();
        self.ws_servers_registry.borrow_mut().clear();
        Ok(())
    }
}

fn default_ws_message_parser(data: &[u8]) -> Result<Option<ParsedWsMessage>, WsAdapterError> {
    let value = serde_json::from_slice::<serde_json::Value>(data)
        .map_err(|error| WsAdapterError::new(error.to_string()))?;
    let Some(event) = value.get("event").and_then(serde_json::Value::as_str) else {
        return Ok(None);
    };
    let data = value
        .get("data")
        .cloned()
        .unwrap_or(serde_json::Value::Null);

    Ok(Some(ParsedWsMessage {
        event: event.to_owned(),
        data,
    }))
}

fn normalize_path(path: &str) -> String {
    if path.is_empty() {
        return "/".to_owned();
    }

    let trimmed = path.trim_end_matches('/');
    let with_leading = if trimmed.starts_with('/') {
        trimmed.to_owned()
    } else {
        format!("/{trimmed}")
    };
    let mut normalized = String::new();
    let mut previous_was_slash = false;
    for ch in with_leading.chars() {
        if ch == '/' {
            if !previous_was_slash {
                normalized.push(ch);
            }
            previous_was_slash = true;
        } else {
            normalized.push(ch);
            previous_was_slash = false;
        }
    }

    if normalized.is_empty() {
        "/".to_owned()
    } else {
        normalized
    }
}

fn parse_upgrade_pathname(request_url: &str, host: &str) -> Result<String, WsAdapterError> {
    if host.is_empty() {
        return Err(WsAdapterError::new("Invalid WebSocket upgrade host"));
    }

    let path_start = if let Some((_, rest)) = request_url.split_once("://") {
        rest.find('/')
            .map(|index| request_url.len() - rest.len() + index)
    } else {
        Some(0)
    };
    let pathname = path_start.map(|index| &request_url[index..]).unwrap_or("/");
    let pathname = pathname
        .split(['?', '#'])
        .next()
        .filter(|value| !value.is_empty())
        .unwrap_or("/");

    Ok(normalize_path(pathname))
}

#[derive(Debug, Clone, PartialEq)]
pub enum SocketIoValue {
    Null,
    Bool(bool),
    Number(i64),
    String(String),
    Object(BTreeMap<String, SocketIoValue>),
    Array(Vec<SocketIoValue>),
    Function(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SocketIoMappedPayload {
    pub data: Option<SocketIoValue>,
    pub ack: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SocketIoHandlerResult {
    Event(WsResponse<SocketIoValue>),
    Value(SocketIoValue),
    Nil,
}

impl SocketIoHandlerResult {
    pub fn event(event: impl Into<String>, data: SocketIoValue) -> Self {
        Self::Event(WsResponse::new(event, data))
    }

    pub fn value(value: SocketIoValue) -> Self {
        Self::Value(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketIoServer {
    pub port: u16,
    pub namespace: Option<GatewayNamespace>,
    pub http_server_id: Option<String>,
    pub supports_namespace: bool,
    pub closed: bool,
}

impl Default for SocketIoServer {
    fn default() -> Self {
        Self {
            port: 0,
            namespace: None,
            http_server_id: None,
            supports_namespace: true,
            closed: false,
        }
    }
}

impl BaseWsInstance for SocketIoServer {
    fn on(&mut self, _event: &str, _callback_name: &str) {}

    fn close(&mut self) -> Result<(), WsAdapterError> {
        self.closed = true;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketIoSocket {
    pub id: String,
    pub events: Vec<(String, String)>,
    pub emitted: Vec<(String, String)>,
    pub acknowledgements: Vec<String>,
    pub closed: bool,
}

impl SocketIoSocket {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            events: Vec::new(),
            emitted: Vec::new(),
            acknowledgements: Vec::new(),
            closed: false,
        }
    }
}

impl BaseWsInstance for SocketIoSocket {
    fn on(&mut self, event: &str, callback_name: &str) {
        self.events
            .push((event.to_owned(), callback_name.to_owned()));
    }

    fn close(&mut self) -> Result<(), WsAdapterError> {
        self.closed = true;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct SocketIoCreateOptions {
    pub namespace: Option<GatewayNamespace>,
    pub server: Option<SocketIoServer>,
}

impl SocketIoCreateOptions {
    pub fn from_gateway_metadata(metadata: GatewayMetadata) -> Self {
        Self {
            namespace: metadata.namespace,
            server: None,
        }
    }
}

#[derive(Debug)]
pub struct SocketIoAdapter {
    force_close_connections: Cell<bool>,
    http_server_id: Option<String>,
    disconnect_map: RefCell<HashSet<String>>,
}

impl Default for SocketIoAdapter {
    fn default() -> Self {
        Self::new(None)
    }
}

impl SocketIoAdapter {
    pub fn new(http_server_id: Option<String>) -> Self {
        Self {
            force_close_connections: Cell::new(false),
            http_server_id,
            disconnect_map: RefCell::new(HashSet::new()),
        }
    }

    pub fn set_force_close_connections(&self, value: bool) {
        self.force_close_connections.set(value);
    }

    pub fn create_socket_io(
        &self,
        port: u16,
        options: Option<SocketIoCreateOptions>,
    ) -> SocketIoServer {
        let Some(options) = options else {
            return self.create_io_server(port, None);
        };

        if let Some(server) = options.server {
            if server.supports_namespace {
                return SocketIoServer {
                    namespace: options.namespace,
                    ..server
                };
            }
            return server;
        }

        if let Some(namespace) = options.namespace {
            return SocketIoServer {
                namespace: Some(namespace),
                ..self.create_io_server(port, None)
            };
        }

        self.create_io_server(port, None)
    }

    pub fn create_io_server(&self, port: u16, _options: Option<GatewayMetadata>) -> SocketIoServer {
        SocketIoServer {
            port,
            http_server_id: (port == 0).then(|| self.http_server_id.clone()).flatten(),
            ..SocketIoServer::default()
        }
    }

    pub fn map_payload(payload: SocketIoValue) -> SocketIoMappedPayload {
        match payload {
            SocketIoValue::Function(name) => SocketIoMappedPayload {
                data: None,
                ack: Some(name),
            },
            SocketIoValue::Array(values) => {
                let mut values = values;
                match values.pop() {
                    Some(SocketIoValue::Function(name)) => {
                        let data = match values.len() {
                            0 => Some(SocketIoValue::Array(Vec::new())),
                            1 => values.pop(),
                            _ => Some(SocketIoValue::Array(values)),
                        };
                        SocketIoMappedPayload {
                            data,
                            ack: Some(name),
                        }
                    }
                    Some(last) => {
                        values.push(last);
                        SocketIoMappedPayload {
                            data: Some(SocketIoValue::Array(values)),
                            ack: None,
                        }
                    }
                    None => SocketIoMappedPayload {
                        data: Some(SocketIoValue::Array(Vec::new())),
                        ack: None,
                    },
                }
            }
            value => SocketIoMappedPayload {
                data: Some(value),
                ack: None,
            },
        }
    }

    pub fn dispatch_response(
        socket: &mut SocketIoSocket,
        response: SocketIoHandlerResult,
        ack: Option<&str>,
        is_ack_handled_manually: bool,
    ) {
        match response {
            SocketIoHandlerResult::Nil => {}
            SocketIoHandlerResult::Event(response) if !response.event.is_empty() => {
                socket
                    .emitted
                    .push((response.event, socket_io_value_to_string(&response.data)));
            }
            SocketIoHandlerResult::Event(response) => {
                if !is_ack_handled_manually {
                    Self::ack_response(
                        socket,
                        ack,
                        &SocketIoValue::Object(BTreeMap::from([
                            ("event".to_owned(), SocketIoValue::String(response.event)),
                            ("data".to_owned(), response.data),
                        ])),
                    );
                }
            }
            SocketIoHandlerResult::Value(value) => {
                if !is_ack_handled_manually {
                    Self::ack_response(socket, ack, &value);
                }
            }
        }
    }

    fn ack_response(socket: &mut SocketIoSocket, ack: Option<&str>, response: &SocketIoValue) {
        if let Some(ack) = ack {
            socket
                .acknowledgements
                .push(format!("{ack}:{}", socket_io_value_to_string(response)));
        }
    }
}

fn socket_io_value_to_string(value: &SocketIoValue) -> String {
    socket_io_value_to_json(value).to_string()
}

fn socket_io_value_to_json(value: &SocketIoValue) -> serde_json::Value {
    match value {
        SocketIoValue::Null => serde_json::Value::Null,
        SocketIoValue::Bool(value) => serde_json::Value::Bool(*value),
        SocketIoValue::Number(value) => serde_json::Value::Number((*value).into()),
        SocketIoValue::String(value) => serde_json::Value::String(value.clone()),
        SocketIoValue::Object(entries) => serde_json::Value::Object(
            entries
                .iter()
                .map(|(key, value)| (key.clone(), socket_io_value_to_json(value)))
                .collect(),
        ),
        SocketIoValue::Array(values) => {
            serde_json::Value::Array(values.iter().map(socket_io_value_to_json).collect())
        }
        SocketIoValue::Function(name) => serde_json::Value::String(format!("[Function: {name}]")),
    }
}

impl WebSocketAdapter for SocketIoAdapter {
    type Server = SocketIoServer;
    type Client = SocketIoSocket;
    type Options = GatewayMetadata;

    fn create(&self, port: u16, options: Option<Self::Options>) -> Self::Server {
        self.create_socket_io(
            port,
            options.map(SocketIoCreateOptions::from_gateway_metadata),
        )
    }

    fn bind_client_disconnect(&self, client: &mut Self::Client, callback_name: &str) {
        if self.disconnect_map.borrow_mut().insert(client.id.clone()) {
            client.on("disconnect", callback_name);
        }
    }

    fn bind_message_handlers(
        &self,
        socket: &mut Self::Client,
        handlers: &[MessageHandler],
    ) -> Result<(), WsAdapterError> {
        self.bind_client_disconnect(socket, "disconnect");
        for handler in handlers {
            socket.on(&handler.message, &handler.callback_name);
        }
        Ok(())
    }

    fn close(&self, server: &mut Self::Server) -> Result<(), WsAdapterError> {
        if self.force_close_connections.get() && server.http_server_id == self.http_server_id {
            return Ok(());
        }

        server.close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::websockets::errors::InvalidSocketPortException;
    use crate::websockets::socket_server_provider::{SocketServerConfig, SocketServerProvider};

    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    struct FakeInstance {
        events: Vec<(String, String)>,
        closed: bool,
    }

    impl BaseWsInstance for FakeInstance {
        fn on(&mut self, event: &str, callback_name: &str) {
            self.events
                .push((event.to_owned(), callback_name.to_owned()));
        }

        fn close(&mut self) -> Result<(), WsAdapterError> {
            self.closed = true;
            Ok(())
        }
    }

    struct FakeAdapter;

    impl WebSocketAdapter for FakeAdapter {
        type Server = FakeInstance;
        type Client = FakeInstance;
        type Options = GatewayMetadata;

        fn create(&self, port: u16, options: Option<Self::Options>) -> Self::Server {
            if let Some(options) = options {
                let namespace = match options.namespace {
                    Some(GatewayNamespace::Exact(value)) => value,
                    Some(GatewayNamespace::Pattern(value)) => value,
                    None => String::new(),
                };
                let server = options.server.unwrap_or_default();
                return FakeInstance {
                    events: vec![(format!("create:{port}:{namespace}:{server}"), String::new())],
                    closed: false,
                };
            }
            FakeInstance::default()
        }

        fn bind_message_handlers(
            &self,
            client: &mut Self::Client,
            handlers: &[MessageHandler],
        ) -> Result<(), WsAdapterError> {
            for handler in handlers {
                client.on(&handler.message, &handler.callback_name);
            }
            Ok(())
        }
    }

    #[test]
    fn adapter_binds_nest_connection_events() {
        let adapter = FakeAdapter;
        let mut server = adapter.create(0, None);
        let mut client = FakeInstance::default();

        adapter.bind_client_connect(&mut server, "on_connect");
        adapter.bind_client_disconnect(&mut client, "on_disconnect");

        assert_eq!(
            server.events,
            vec![("connection".to_owned(), "on_connect".to_owned())]
        );
        assert_eq!(
            client.events,
            vec![("disconnect".to_owned(), "on_disconnect".to_owned())]
        );
    }

    #[test]
    fn adapter_close_delegates_to_instance() {
        let adapter = FakeAdapter;
        let mut server = adapter.create(0, None);

        adapter.close(&mut server).unwrap();

        assert!(server.closed);
    }

    #[test]
    fn adapter_message_handlers_bind_by_pattern() {
        let adapter = FakeAdapter;
        let mut client = FakeInstance::default();

        adapter
            .bind_message_handlers(&mut client, &[MessageHandler::new("events", "find_all")])
            .unwrap();

        assert_eq!(
            client.events,
            vec![("events".to_owned(), "find_all".to_owned())]
        );
    }

    #[test]
    fn invalid_socket_port_exception_preserves_upstream_message() {
        let error = InvalidSocketPortException::new("test", "InvalidGateway");

        assert_eq!(
            error.to_string(),
            "Invalid port (test) in gateway InvalidGateway"
        );
    }

    #[test]
    fn ws_response_carries_event_and_data() {
        let response = WsResponse::new("events", "payload");

        assert_eq!(response.event, "events");
        assert_eq!(response.data, "payload");
    }

    #[test]
    fn message_handler_preserves_manual_ack_flag() {
        let handler = MessageHandler::new("events", "find_all").with_manual_ack();

        assert_eq!(handler.message, "events");
        assert_eq!(handler.callback_name, "find_all");
        assert!(handler.is_ack_handled_manually);
    }

    #[test]
    fn socket_server_provider_returns_stored_root_server() {
        let mut provider = SocketServerProvider::new(FakeAdapter);

        let first = provider.scan_for_socket_server(GatewayMetadata::default(), 30);
        let second = provider.scan_for_socket_server(GatewayMetadata::default(), 30);

        assert_eq!(first, second);
        assert_eq!(provider.sockets_container().get_all().len(), 1);
    }

    #[test]
    fn socket_server_provider_creates_and_stores_namespaced_server() {
        let mut provider = SocketServerProvider::new(FakeAdapter);
        let options = GatewayMetadata::default()
            .with_namespace(GatewayNamespace::exact("random"))
            .with_path("localhost:3030");

        let host = provider.scan_for_socket_server(options.clone(), 30);

        assert_eq!(provider.sockets_container().get_all().len(), 2);
        assert_eq!(
            provider
                .sockets_container()
                .get_one_by_config(&SocketServerConfig::namespaced(30, &options)),
            Some(&host)
        );
        assert_eq!(
            host.server.events[0].0,
            "create:30:/random:FakeInstance { events: [(\"create:30::\", \"\")], closed: false }"
        );
    }

    #[test]
    fn socket_io_disconnect_listener_is_registered_once_per_client() {
        let adapter = SocketIoAdapter::default();
        let mut socket = SocketIoSocket::new("client-1");
        let handlers = [MessageHandler::new("test-event", "handleTestEvent")];

        adapter
            .bind_message_handlers(&mut socket, &handlers)
            .unwrap();
        adapter
            .bind_message_handlers(&mut socket, &handlers)
            .unwrap();

        assert_eq!(
            socket
                .events
                .iter()
                .filter(|(event, _)| event.as_str() == "disconnect")
                .count(),
            1
        );
        assert_eq!(
            socket
                .events
                .iter()
                .filter(|(event, _)| event.as_str() == "test-event")
                .count(),
            2
        );
    }

    #[test]
    fn platform_ws_adapter_rejects_namespaces_like_upstream_ws_adapter() {
        let adapter = PlatformWsAdapter::new();
        let error = adapter
            .create_platform_ws(
                3000,
                Some(PlatformWsCreateOptions {
                    namespace: Some(GatewayNamespace::exact("/events")),
                    server: None,
                    path: None,
                }),
            )
            .unwrap_err();

        assert!(error.message.contains("does not support namespaces"));
    }

    #[test]
    fn platform_ws_adapter_parses_messages_and_returns_empty_for_invalid_input() {
        let adapter = PlatformWsAdapter::new();
        let handlers = [MessageHandler::new("events", "handle_events")];

        let invocation = adapter
            .bind_message_handler(br#"{"event":"events","data":{"ok":true}}"#, &handlers)
            .unwrap();

        assert_eq!(invocation.callback_name, "handle_events");
        assert_eq!(invocation.event, "events");
        assert_eq!(invocation.data, serde_json::json!({"ok": true}));
        assert_eq!(adapter.bind_message_handler(b"not json", &handlers), None);
        assert_eq!(
            adapter.bind_message_handler(br#"{"event":"missing","data":1}"#, &handlers),
            None
        );
    }

    #[test]
    fn platform_ws_adapter_uses_close_event_for_disconnect_hook() {
        let adapter = PlatformWsAdapter::new();
        let mut client = PlatformWsClient::default();

        adapter.bind_client_disconnect(&mut client, "on_close");

        assert_eq!(
            client.events,
            vec![("close".to_owned(), "on_close".to_owned())]
        );
    }

    #[test]
    fn platform_ws_adapter_registers_path_servers_and_disposes_non_underlying_http_servers() {
        let adapter = PlatformWsAdapter::new();

        let server = adapter
            .create_platform_ws(
                3030,
                Some(PlatformWsCreateOptions {
                    namespace: None,
                    server: None,
                    path: Some("events///".to_owned()),
                }),
            )
            .unwrap();
        adapter
            .create_platform_ws(
                0,
                Some(PlatformWsCreateOptions {
                    namespace: None,
                    server: None,
                    path: Some("/root".to_owned()),
                }),
            )
            .unwrap();

        assert!(server.no_server);
        assert_eq!(
            adapter.ws_servers_registry()[&3030][0].path.as_deref(),
            Some("/events")
        );
        assert!(adapter.http_servers_registry()[&3030].listening);

        adapter.dispose().unwrap();

        assert!(adapter.http_servers_registry().is_empty());
        assert!(adapter.ws_servers_registry().is_empty());
    }

    #[test]
    fn platform_ws_adapter_selects_registered_path_server_for_upgrade() {
        let adapter = PlatformWsAdapter::new();

        adapter
            .create_platform_ws(
                3030,
                Some(PlatformWsCreateOptions {
                    namespace: None,
                    server: None,
                    path: Some("events///".to_owned()),
                }),
            )
            .unwrap();

        let matched = adapter
            .select_ws_server_for_upgrade(3030, "/events?token=1", "localhost:3030")
            .unwrap()
            .unwrap();
        let absolute = adapter
            .select_ws_server_for_upgrade(
                3030,
                "ws://localhost:3030/events#fragment",
                "localhost:3030",
            )
            .unwrap()
            .unwrap();
        let missing = adapter
            .select_ws_server_for_upgrade(3030, "/other", "localhost:3030")
            .unwrap();

        assert_eq!(matched.path.as_deref(), Some("/events"));
        assert_eq!(absolute.path.as_deref(), Some("/events"));
        assert!(missing.is_none());
    }

    #[test]
    fn platform_ws_adapter_close_terminates_clients_before_closing_server() {
        let adapter = PlatformWsAdapter::new();
        let mut server = PlatformWsServer::default().with_client(PlatformWsClient::default());

        adapter.close(&mut server).unwrap();

        assert!(server.closed);
        assert!(server.clients[0].terminated);
        assert_eq!(server.clients[0].ready_state, PlatformWsReadyState::Closed);
    }

    #[test]
    fn platform_ws_client_only_sends_when_open() {
        let mut client = PlatformWsClient::default();

        client.send_json_response(&serde_json::json!({"event": "events"}));
        client.ready_state = PlatformWsReadyState::Closed;
        client.send_json_response(&serde_json::json!({"event": "late"}));

        assert_eq!(client.sent_messages, vec![r#"{"event":"events"}"#]);
    }

    #[test]
    fn socket_io_adapter_maps_payload_ack_semantics() {
        let function_only = SocketIoAdapter::map_payload(SocketIoValue::Function("ack".to_owned()));
        let single_with_ack = SocketIoAdapter::map_payload(SocketIoValue::Array(vec![
            SocketIoValue::String("body".to_owned()),
            SocketIoValue::Function("ack".to_owned()),
        ]));
        let multi_with_ack = SocketIoAdapter::map_payload(SocketIoValue::Array(vec![
            SocketIoValue::String("one".to_owned()),
            SocketIoValue::String("two".to_owned()),
            SocketIoValue::Function("ack".to_owned()),
        ]));

        assert_eq!(
            function_only,
            SocketIoMappedPayload {
                data: None,
                ack: Some("ack".to_owned())
            }
        );
        assert_eq!(
            single_with_ack.data,
            Some(SocketIoValue::String("body".to_owned()))
        );
        assert_eq!(single_with_ack.ack.as_deref(), Some("ack"));
        assert_eq!(
            multi_with_ack.data,
            Some(SocketIoValue::Array(vec![
                SocketIoValue::String("one".to_owned()),
                SocketIoValue::String("two".to_owned())
            ]))
        );
    }

    #[test]
    fn socket_io_adapter_dispatches_event_responses_before_ack_callbacks() {
        let mut socket = SocketIoSocket::new("client-1");

        SocketIoAdapter::dispatch_response(
            &mut socket,
            SocketIoHandlerResult::event("result", SocketIoValue::String("ok".to_owned())),
            Some("ack"),
            false,
        );

        assert_eq!(
            socket.emitted,
            vec![("result".to_owned(), r#""ok""#.to_owned())]
        );
        assert!(socket.acknowledgements.is_empty());
    }

    #[test]
    fn socket_io_adapter_acks_plain_responses_unless_manually_handled() {
        let mut socket = SocketIoSocket::new("client-1");

        SocketIoAdapter::dispatch_response(
            &mut socket,
            SocketIoHandlerResult::value(SocketIoValue::String("ok".to_owned())),
            Some("ack"),
            false,
        );
        SocketIoAdapter::dispatch_response(
            &mut socket,
            SocketIoHandlerResult::value(SocketIoValue::String("manual".to_owned())),
            Some("ack"),
            true,
        );
        SocketIoAdapter::dispatch_response(
            &mut socket,
            SocketIoHandlerResult::Nil,
            Some("ack"),
            false,
        );

        assert_eq!(socket.acknowledgements, vec![r#"ack:"ok""#.to_owned()]);
        assert!(socket.emitted.is_empty());
    }

    #[test]
    fn socket_io_adapter_skips_close_for_shared_http_server_when_forced() {
        let adapter = SocketIoAdapter::new(Some("http".to_owned()));
        adapter.set_force_close_connections(true);
        let mut shared = SocketIoServer {
            http_server_id: Some("http".to_owned()),
            ..SocketIoServer::default()
        };
        let mut standalone = SocketIoServer {
            http_server_id: Some("other".to_owned()),
            ..SocketIoServer::default()
        };

        adapter.close(&mut shared).unwrap();
        adapter.close(&mut standalone).unwrap();

        assert!(!shared.closed);
        assert!(standalone.closed);
    }
}
