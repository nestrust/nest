//! Port path for upstream `packages/common/interfaces/http/message-event.interface`.

use serde_json::Value as JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageEvent<T = JsonValue> {
    pub data: T,
    pub id: Option<String>,
    pub event: Option<String>,
    pub retry: Option<u64>,
}
