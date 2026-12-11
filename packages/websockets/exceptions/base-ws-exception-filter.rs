use crate::{WsException, WsResponse};
use serde_json::{Value, json};

pub struct BaseWsExceptionFilter {
    pub includeCause: bool,
}
impl Default for BaseWsExceptionFilter {
    fn default() -> Self {
        Self { includeCause: true }
    }
}
impl BaseWsExceptionFilter {
    pub fn handleError(&self, error: &WsException, cause: Option<(&str, &Value)>) -> WsResponse {
        let value = error.getError();
        let data = if value.is_object() || value.is_array() {
            value.clone()
        } else if let Some((pattern, data)) = cause.filter(|_| self.includeCause) {
            json!({ "status": "error", "message": value, "cause": { "pattern": pattern, "data": data } })
        } else {
            json!({ "status": "error", "message": value })
        };
        WsResponse {
            event: "exception".into(),
            data,
        }
    }
}
