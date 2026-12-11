#[path = "gateway-client.interface.rs"]
pub mod gateway_client;
#[path = "ws-response.interface.rs"]
pub mod ws_response;
pub use gateway_client::{GatewayClient, GatewayContext};
pub use ws_response::{GatewayReply, WsResponse};
