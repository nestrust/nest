use serde_json::Value;
use thiserror::Error;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AxiosResponseError {
    pub status: u16,
    pub statusText: String,
    pub data: Option<Value>,
}

#[derive(Clone, Debug, Error, PartialEq)]
#[error("{message}")]
pub struct AxiosError {
    pub message: String,
    pub code: Option<String>,
    pub request: Option<Value>,
    pub response: Option<AxiosResponseError>,
    pub isAxiosError: bool,
    pub status: Option<String>,
}

impl AxiosError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: None,
            request: None,
            response: None,
            isAxiosError: true,
            status: None,
        }
    }

    pub fn toJSON(&self) -> Value {
        serde_json::json!({
            "message": self.message,
            "code": self.code,
            "isAxiosError": self.isAxiosError,
            "status": self.status,
        })
    }
}
