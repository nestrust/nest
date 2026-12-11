//! TCP transport skeleton for upstream `client-tcp.ts` and `server-tcp.ts`.

use std::fmt;

use super::client::{ClientProxy, ClientResult, InMemoryClientProxy};
use super::enums::Transport;
use super::packets::{ReadPacket, WritePacket};
use super::server::{BoxedMessageHandler, RoutingServer, Server, ServerState};
use super::{
    Deserializer, IdentityDeserializer, IdentitySerializer, MicroservicePattern, Serializer,
};

pub const DEFAULT_MAX_BUFFER_SIZE: usize = (512 * 1024 * 1024) / 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcpOptions {
    pub host: String,
    pub port: u16,
    pub retry_attempts: Option<u32>,
    pub retry_delay_ms: Option<u64>,
    pub max_buffer_size: Option<usize>,
    pub transport: Transport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TcpStatus {
    Disconnected,
    Connected,
}

impl TcpStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Connected => "connected",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TcpEventsMap {
    Error,
    Connect,
    End,
    Close,
    Timeout,
    Drain,
    Lookup,
    Listening,
}

impl TcpEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Connect => "connect",
            Self::End => "end",
            Self::Close => "close",
            Self::Timeout => "timeout",
            Self::Drain => "drain",
            Self::Lookup => "lookup",
            Self::Listening => "listening",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcpContext<Socket> {
    args: (Socket, String),
}

impl<Socket> TcpContext<Socket> {
    pub fn new(socket_ref: Socket, pattern: impl Into<String>) -> Self {
        Self {
            args: (socket_ref, pattern.into()),
        }
    }

    pub fn get_socket_ref(&self) -> &Socket {
        &self.args.0
    }

    pub fn get_pattern(&self) -> &str {
        &self.args.1
    }

    pub fn get_args(&self) -> &(Socket, String) {
        &self.args
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetSocketClosedException;

impl fmt::Display for NetSocketClosedException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The net socket is closed.")
    }
}

impl std::error::Error for NetSocketClosedException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidJsonFormatException {
    pub source_message: String,
    pub data: String,
}

impl InvalidJsonFormatException {
    pub fn new(source_message: impl Into<String>, data: impl Into<String>) -> Self {
        Self {
            source_message: source_message.into(),
            data: data.into(),
        }
    }
}

impl fmt::Display for InvalidJsonFormatException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Could not parse JSON: {}\nRequest data: {}",
            self.source_message, self.data
        )
    }
}

impl std::error::Error for InvalidJsonFormatException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorruptedPacketLengthException {
    pub raw_content_length: String,
}

impl CorruptedPacketLengthException {
    pub fn new(raw_content_length: impl Into<String>) -> Self {
        Self {
            raw_content_length: raw_content_length.into(),
        }
    }
}

impl fmt::Display for CorruptedPacketLengthException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Corrupted length value \"{}\" supplied in a packet",
            self.raw_content_length
        )
    }
}

impl std::error::Error for CorruptedPacketLengthException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaxPacketLengthExceededException {
    pub length: usize,
}

impl MaxPacketLengthExceededException {
    pub fn new(length: usize) -> Self {
        Self { length }
    }
}

impl fmt::Display for MaxPacketLengthExceededException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The packet length ({}) exceeds the maximum allowed length",
            self.length
        )
    }
}

impl std::error::Error for MaxPacketLengthExceededException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidTcpDataReceptionException {
    pub message: String,
}

impl InvalidTcpDataReceptionException {
    pub fn new(error: impl ToString) -> Self {
        let message = if error.to_string().contains("Corrupted length value") {
            "Corrupted length value of the received data supplied in a packet"
        } else {
            "The invalid received message from tcp server"
        };

        Self {
            message: message.to_owned(),
        }
    }
}

impl fmt::Display for InvalidTcpDataReceptionException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidTcpDataReceptionException {}

impl Default for TcpOptions {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 3000,
            retry_attempts: None,
            retry_delay_ms: None,
            max_buffer_size: Some(DEFAULT_MAX_BUFFER_SIZE),
            transport: Transport::Tcp,
        }
    }
}

impl TcpOptions {
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
            ..Self::default()
        }
    }

    pub fn with_retry(mut self, attempts: u32, delay_ms: u64) -> Self {
        self.retry_attempts = Some(attempts);
        self.retry_delay_ms = Some(delay_ms);
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TcpClientProxy {
    pub options: TcpOptions,
    inner: InMemoryClientProxy,
}

impl TcpClientProxy {
    pub fn new(options: TcpOptions) -> Self {
        Self {
            options,
            inner: InMemoryClientProxy::new(),
        }
    }
}

impl ClientProxy for TcpClientProxy {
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
pub struct JsonSocketOptions {
    pub max_buffer_size: usize,
}

impl Default for JsonSocketOptions {
    fn default() -> Self {
        Self {
            max_buffer_size: DEFAULT_MAX_BUFFER_SIZE,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonSocketError {
    InvalidJson(InvalidJsonFormatException),
    CorruptedPacketLength(CorruptedPacketLengthException),
    MaxPacketLengthExceeded(MaxPacketLengthExceededException),
}

impl fmt::Display for JsonSocketError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(error) => error.fmt(formatter),
            Self::CorruptedPacketLength(error) => error.fmt(formatter),
            Self::MaxPacketLengthExceeded(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for JsonSocketError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonSocket {
    content_length: Option<usize>,
    buffer: String,
    utf8_buffer: Vec<u8>,
    max_buffer_size: usize,
}

impl Default for JsonSocket {
    fn default() -> Self {
        Self::new(JsonSocketOptions::default())
    }
}

impl JsonSocket {
    pub fn new(options: JsonSocketOptions) -> Self {
        Self {
            content_length: None,
            buffer: String::new(),
            utf8_buffer: Vec::new(),
            max_buffer_size: options.max_buffer_size,
        }
    }

    pub fn max_buffer_size(&self) -> usize {
        self.max_buffer_size
    }

    pub fn buffered_data(&self) -> &str {
        &self.buffer
    }

    pub fn format_message_data(message: &serde_json::Value) -> String {
        let message_data = serde_json::to_string(message).expect("serde_json::Value serializes");
        format!("{}#{}", message_data.chars().count(), message_data)
    }

    pub fn handle_bytes(
        &mut self,
        data: impl AsRef<[u8]>,
    ) -> Result<Vec<serde_json::Value>, JsonSocketError> {
        self.utf8_buffer.extend_from_slice(data.as_ref());
        let decoded = match std::str::from_utf8(&self.utf8_buffer) {
            Ok(text) => {
                let decoded = text.to_owned();
                self.utf8_buffer.clear();
                decoded
            }
            Err(error) if error.error_len().is_none() => {
                let valid_up_to = error.valid_up_to();
                let decoded =
                    String::from_utf8(self.utf8_buffer[..valid_up_to].to_vec()).unwrap_or_default();
                self.utf8_buffer.drain(..valid_up_to);
                decoded
            }
            Err(_) => {
                let decoded = String::from_utf8_lossy(&self.utf8_buffer).into_owned();
                self.utf8_buffer.clear();
                decoded
            }
        };

        self.handle_data(decoded)
    }

    pub fn handle_data(
        &mut self,
        data: impl AsRef<str>,
    ) -> Result<Vec<serde_json::Value>, JsonSocketError> {
        self.buffer.push_str(data.as_ref());
        let mut messages = Vec::new();

        loop {
            let buffer_length = self.buffer.chars().count();
            if buffer_length > self.max_buffer_size {
                self.buffer.clear();
                self.content_length = None;
                return Err(JsonSocketError::MaxPacketLengthExceeded(
                    MaxPacketLengthExceededException::new(buffer_length),
                ));
            }

            if self.content_length.is_none() {
                let Some(delimiter_index) = self.buffer.find('#') else {
                    break;
                };
                let raw_content_length = self.buffer[..delimiter_index].to_owned();
                let content_length = raw_content_length.parse::<usize>().map_err(|_| {
                    self.buffer.clear();
                    self.content_length = None;
                    JsonSocketError::CorruptedPacketLength(CorruptedPacketLengthException::new(
                        raw_content_length,
                    ))
                })?;
                self.content_length = Some(content_length);
                self.buffer = self.buffer[delimiter_index + 1..].to_owned();
            }

            if let Some(content_length) = self.content_length {
                let length = self.buffer.chars().count();
                if length == content_length {
                    let message = std::mem::take(&mut self.buffer);
                    messages.push(Self::parse_message(&message)?);
                    self.content_length = None;
                } else if length > content_length {
                    let (message, rest) = split_at_char_count(&self.buffer, content_length);
                    messages.push(Self::parse_message(&message)?);
                    self.content_length = None;
                    self.buffer = rest;
                    continue;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        Ok(messages)
    }

    fn parse_message(message: &str) -> Result<serde_json::Value, JsonSocketError> {
        let parsed = serde_json::from_str::<serde_json::Value>(message).map_err(|error| {
            JsonSocketError::InvalidJson(InvalidJsonFormatException::new(
                error.to_string(),
                message,
            ))
        })?;

        Ok(if is_json_falsy(&parsed) {
            serde_json::json!({})
        } else {
            parsed
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TcpSocketState {
    is_closed: bool,
}

impl TcpSocketState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_closed(&self) -> bool {
        self.is_closed
    }

    pub fn on_connect(&mut self) {
        self.is_closed = false;
    }

    pub fn on_close(&mut self) {
        self.is_closed = true;
    }

    pub fn on_error(&mut self) {
        self.is_closed = true;
    }

    pub fn send_message<T>(
        &self,
        message: T,
        formatter: impl FnOnce(T) -> String,
    ) -> Result<String, NetSocketClosedException> {
        if self.is_closed {
            Err(NetSocketClosedException)
        } else {
            Ok(formatter(message))
        }
    }
}

fn split_at_char_count(value: &str, count: usize) -> (String, String) {
    let byte_index = value
        .char_indices()
        .nth(count)
        .map(|(index, _)| index)
        .unwrap_or(value.len());
    (
        value[..byte_index].to_owned(),
        value[byte_index..].to_owned(),
    )
}

fn is_json_falsy(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Null | serde_json::Value::Bool(false) => true,
        serde_json::Value::Number(number) => number.as_f64() == Some(0.0),
        serde_json::Value::String(value) => value.is_empty(),
        _ => false,
    }
}

pub struct TcpServer {
    pub options: TcpOptions,
    router: RoutingServer,
    pub serializer: IdentitySerializer,
    pub deserializer: IdentityDeserializer,
}

impl TcpServer {
    pub fn new(options: TcpOptions) -> Self {
        Self {
            options,
            router: RoutingServer::new(),
            serializer: IdentitySerializer,
            deserializer: IdentityDeserializer,
        }
    }

    pub fn serialize<T>(&self, value: T) -> T {
        self.serializer.serialize(value, None)
    }

    pub fn deserialize<T>(&self, value: T) -> T {
        self.deserializer.deserialize(value, None)
    }
}

impl Server for TcpServer {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcp_options_capture_nest_defaults_and_retry_config() {
        let options = TcpOptions::new("0.0.0.0", 4100).with_retry(3, 50);

        assert_eq!(options.transport, Transport::Tcp);
        assert_eq!(options.host, "0.0.0.0");
        assert_eq!(options.port, 4100);
        assert_eq!(options.retry_attempts, Some(3));
        assert_eq!(TcpOptions::default().max_buffer_size, Some(134_217_728));
    }

    #[test]
    fn tcp_server_uses_server_abstraction() {
        let mut server = TcpServer::new(TcpOptions::default());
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

        assert!(server.state().is_listening());
        assert_eq!(response.response, Some("pong".to_owned()));
    }

    #[test]
    fn tcp_status_and_event_values_match_upstream() {
        assert_eq!(TcpStatus::Disconnected.as_str(), "disconnected");
        assert_eq!(TcpStatus::Connected.as_str(), "connected");
        assert_eq!(TcpEventsMap::Error.as_str(), "error");
        assert_eq!(TcpEventsMap::Connect.as_str(), "connect");
        assert_eq!(TcpEventsMap::End.as_str(), "end");
        assert_eq!(TcpEventsMap::Close.as_str(), "close");
        assert_eq!(TcpEventsMap::Timeout.as_str(), "timeout");
        assert_eq!(TcpEventsMap::Drain.as_str(), "drain");
        assert_eq!(TcpEventsMap::Lookup.as_str(), "lookup");
        assert_eq!(TcpEventsMap::Listening.as_str(), "listening");
    }

    #[test]
    fn tcp_context_accessors_match_tuple_positions() {
        let context = TcpContext::new("socket", "pattern");

        assert_eq!(context.get_socket_ref(), &"socket");
        assert_eq!(context.get_pattern(), "pattern");
    }

    #[test]
    fn tcp_error_messages_match_upstream_errors() {
        assert_eq!(
            NetSocketClosedException.to_string(),
            "The net socket is closed."
        );
        assert_eq!(
            InvalidJsonFormatException::new("Unexpected token", "{bad").to_string(),
            "Could not parse JSON: Unexpected token\nRequest data: {bad"
        );
        assert_eq!(
            CorruptedPacketLengthException::new("abc").to_string(),
            "Corrupted length value \"abc\" supplied in a packet"
        );
        assert_eq!(
            MaxPacketLengthExceededException::new(42).to_string(),
            "The packet length (42) exceeds the maximum allowed length"
        );
        assert_eq!(
            InvalidTcpDataReceptionException::new(
                "Corrupted length value \"abc\" supplied in a packet"
            )
            .to_string(),
            "Corrupted length value of the received data supplied in a packet"
        );
        assert_eq!(
            InvalidTcpDataReceptionException::new("bad").to_string(),
            "The invalid received message from tcp server"
        );
    }

    #[test]
    fn json_socket_formats_messages_with_json_length_delimiter() {
        assert_eq!(
            JsonSocket::format_message_data(&serde_json::json!({"hello":"world"})),
            "17#{\"hello\":\"world\"}"
        );
    }

    #[test]
    fn json_socket_emits_single_partial_and_pipelined_messages() {
        let mut socket = JsonSocket::default();
        let first = JsonSocket::format_message_data(&serde_json::json!({"a":1}));
        let second = JsonSocket::format_message_data(&serde_json::json!({"b":2}));
        let combined = format!("{first}{second}");
        let split = first.len() - 1;

        assert!(socket.handle_data(&combined[..split]).unwrap().is_empty());
        assert_eq!(
            socket.handle_data(&combined[split..]).unwrap(),
            vec![serde_json::json!({"a":1}), serde_json::json!({"b":2})]
        );
        assert_eq!(socket.buffered_data(), "");
    }

    #[test]
    fn json_socket_processes_many_pipelined_frames_iteratively() {
        let mut socket = JsonSocket::default();
        let frame = JsonSocket::format_message_data(&serde_json::json!({}));
        let payload = frame.repeat(12_000);

        assert_eq!(socket.handle_data(payload).unwrap().len(), 12_000);
    }

    #[test]
    fn json_socket_parses_primitives_and_falsy_values_like_tcp_socket_emit_message() {
        let mut socket = JsonSocket::default();

        assert_eq!(
            socket.handle_data("13#\"Hello there\"").unwrap(),
            vec![serde_json::json!("Hello there")]
        );
        assert_eq!(
            socket.handle_data("5#12.34").unwrap(),
            vec![serde_json::json!(12.34)]
        );
        assert_eq!(
            socket.handle_data("4#true").unwrap(),
            vec![serde_json::json!(true)]
        );
        assert_eq!(
            socket.handle_data("4#null").unwrap(),
            vec![serde_json::json!({})]
        );
    }

    #[test]
    fn json_socket_handles_chunked_utf8_bytes_like_string_decoder() {
        let mut socket = JsonSocket::default();

        assert!(
            socket
                .handle_bytes([0x33, 0x23, 0x22, 0xd8])
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            socket.handle_bytes([0xa9, 0x22]).unwrap(),
            vec![serde_json::json!("ة")]
        );
    }

    #[test]
    fn json_socket_rejects_corrupted_packet_length_and_resets_state() {
        let mut socket = JsonSocket::default();

        assert!(matches!(
            socket.handle_data("abc#{}"),
            Err(JsonSocketError::CorruptedPacketLength(_))
        ));
        assert_eq!(
            socket
                .handle_data(JsonSocket::format_message_data(
                    &serde_json::json!({"ok":true})
                ))
                .unwrap(),
            vec![serde_json::json!({"ok":true})]
        );
    }

    #[test]
    fn json_socket_rejects_invalid_json_and_clears_completed_frame() {
        let mut socket = JsonSocket::default();

        let error = socket.handle_data("4#\"Hel").unwrap_err();

        assert!(matches!(error, JsonSocketError::InvalidJson(_)));
        assert_eq!(socket.buffered_data(), "");
    }

    #[test]
    fn json_socket_enforces_max_buffer_size_and_clears_buffer() {
        let mut socket = JsonSocket::new(JsonSocketOptions { max_buffer_size: 5 });

        let error = socket.handle_data("123456#").unwrap_err();

        assert!(matches!(error, JsonSocketError::MaxPacketLengthExceeded(_)));
        assert_eq!(socket.buffered_data(), "");
    }

    #[test]
    fn tcp_socket_state_tracks_closed_socket_send_semantics() {
        let mut socket = TcpSocketState::new();

        assert_eq!(
            socket.send_message(serde_json::json!({"x":1}), |message| {
                JsonSocket::format_message_data(&message)
            }),
            Ok("7#{\"x\":1}".to_owned())
        );
        socket.on_close();
        assert_eq!(
            socket.send_message(serde_json::json!({}), |message| {
                JsonSocket::format_message_data(&message)
            }),
            Err(NetSocketClosedException)
        );
        socket.on_connect();
        assert!(!socket.is_closed());
    }
}
