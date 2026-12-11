//! WebSockets package scaffold.
//!
//! This module mirrors the public shape of `@nestjs/websockets` without
//! committing to a concrete transport crate yet.

pub mod adapters;
pub mod context;
pub mod decorators;
pub mod enums;
pub mod errors;
pub mod exceptions;
pub mod factories;
pub mod gateway_metadata_explorer;
pub mod interfaces;
pub mod metadata;
pub mod params;
pub mod socket_module;
pub mod socket_server_provider;
pub mod sockets_container;
pub mod utils;
pub mod web_sockets_controller;

pub use adapters::{
    BaseWsInstance, InvalidSocketPortException, MessageHandler, ParsedWsMessage,
    PlatformHttpServer, PlatformWsAdapter, PlatformWsClient, PlatformWsCreateOptions,
    PlatformWsHandlerInvocation, PlatformWsMessageParser, PlatformWsReadyState, PlatformWsServer,
    SocketIoAdapter, SocketIoCreateOptions, SocketIoHandlerResult, SocketIoMappedPayload,
    SocketIoServer, SocketIoSocket, SocketIoValue, SocketServerAdapter, SocketServerConfig,
    SocketServerProvider, WebSocketAdapter, WsAdapter, WsAdapterError, WsAdapterSkeleton,
    WsResponse,
};
pub use context::{
    CallbackMetadata, ExceptionFiltersContext, GatewayProvider, PipeTransformPlan, SocketModule,
    SocketModuleOptions, WebSocketsController, WebsocketEntrypointDefinition, WsContext,
    WsContextCreator, WsGuard, WsGuardsFn, WsHandlerContext, WsParamProperties, WsPipesFn, WsProxy,
    WsProxyResult, default_callback_metadata,
};
pub use exceptions::{
    BaseWsExceptionFilter, ErrorPayload, ExceptionFilterMetadata, WsArgumentsHost, WsException,
    WsExceptionError, WsExceptionFilter, WsExceptionsHandler,
};
pub use interfaces::{WebSocketServerOptions, WebsocketEntrypointMetadata};
pub use metadata::{
    GatewayMetadata, GatewayMetadataRegistry, GatewayNamespace, HandlerId, SocketIoCompatibility,
    SubscribeMessageMetadata, WebSocketGatewayMetadata, WebSocketServerMetadata,
    WebSocketTransport, subscribe_message, websocket_gateway, websocket_server,
};
pub use params::{
    WsParamDecoratorMetadata, WsParamMetadata, WsParamValue, WsParamsFactory, WsParamtype, ack,
    connected_socket, message_body,
};
pub use utils::compare_element_at;
