//! WebSocket execution context aggregate module.

pub mod exception_filters_context;
pub mod ws_context_creator;
pub mod ws_metadata_constants;
pub mod ws_proxy;

pub use crate::websockets::socket_module::{GatewayProvider, SocketModule, SocketModuleOptions};
pub use crate::websockets::web_sockets_controller::{
    WebSocketsController, WebsocketEntrypointDefinition,
};
pub use exception_filters_context::ExceptionFiltersContext;
pub use ws_context_creator::{
    PipeTransformPlan, WsContext, WsContextCreator, WsGuard, WsGuardsFn, WsHandlerContext,
    WsParamProperties, WsPipesFn,
};
pub use ws_metadata_constants::{CallbackMetadata, default_callback_metadata};
pub use ws_proxy::{WsProxy, WsProxyResult};
