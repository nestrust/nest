use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WsResponse {
    pub event: String,
    #[serde(default)]
    pub data: Value,
}
#[derive(Clone, Debug)]
pub enum GatewayReply {
    None,
    Value(Value),
    Event(WsResponse),
}
