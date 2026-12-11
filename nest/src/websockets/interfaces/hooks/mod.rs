//! Port path for upstream `packages/websockets/interfaces/hooks`.

pub mod on_gateway_connection_interface;
pub mod on_gateway_disconnect_interface;
pub mod on_gateway_init_interface;

pub use on_gateway_connection_interface::OnGatewayConnection;
pub use on_gateway_disconnect_interface::OnGatewayDisconnect;
pub use on_gateway_init_interface::OnGatewayInit;
