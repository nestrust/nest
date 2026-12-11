use serde_json::Value;
use std::fmt;

#[derive(Clone, Debug)]
pub struct WsException(Value);
impl WsException {
    pub fn new(error: impl Into<Value>) -> Self {
        Self(error.into())
    }
    pub fn getError(&self) -> &Value {
        &self.0
    }
    pub fn internal() -> Self {
        Self::new("Internal server error")
    }
}
impl fmt::Display for WsException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.as_str() {
            Some(message) => formatter.write_str(message),
            None => write!(formatter, "{}", self.0),
        }
    }
}
impl std::error::Error for WsException {}
