//! Transport adapter aggregate module.

pub mod ws_adapter;

pub use crate::websockets::errors::invalid_socket_port_exception::InvalidSocketPortException;
pub use crate::websockets::interfaces::ws_response_interface::WsResponse;
pub use crate::websockets::socket_server_provider::{
    SocketServerAdapter, SocketServerConfig, SocketServerProvider,
};
pub use ws_adapter::{
    BaseWsInstance, MessageHandler, ParsedWsMessage, PlatformHttpServer, PlatformWsAdapter,
    PlatformWsClient, PlatformWsCreateOptions, PlatformWsHandlerInvocation,
    PlatformWsMessageParser, PlatformWsReadyState, PlatformWsServer, SocketIoAdapter,
    SocketIoCreateOptions, SocketIoHandlerResult, SocketIoMappedPayload, SocketIoServer,
    SocketIoSocket, SocketIoValue, WebSocketAdapter, WsAdapter, WsAdapterError, WsAdapterSkeleton,
};
