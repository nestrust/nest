use serde_json::Value;
use std::fmt;

#[derive(Clone, Debug)]
pub struct RpcException(Value);
impl RpcException {
    pub fn new(error: impl Into<Value>) -> Self {
        Self(error.into())
    }
    pub fn getError(&self) -> &Value {
        &self.0
    }
    pub fn intoError(self) -> Value {
        self.0
    }
    pub fn internal() -> Self {
        Self::new("Internal server error")
    }
}
impl fmt::Display for RpcException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(message) = self
            .0
            .as_str()
            .or_else(|| self.0.get("message").and_then(Value::as_str))
        {
            formatter.write_str(message)
        } else {
            write!(formatter, "{}", self.0)
        }
    }
}
impl std::error::Error for RpcException {}
