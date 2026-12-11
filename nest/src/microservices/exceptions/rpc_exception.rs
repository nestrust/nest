//! Source: nestjs-upstream/packages/microservices/exceptions/rpc-exception.ts.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcException {
    error: RpcExceptionPayload,
    pub message: String,
}

impl RpcException {
    pub fn new(error: impl Into<RpcExceptionPayload>) -> Self {
        let error = error.into();
        let message = match &error {
            RpcExceptionPayload::String(message) => message.clone(),
            RpcExceptionPayload::Object(values) => values
                .get("message")
                .cloned()
                .unwrap_or_else(|| "Rpc Exception".to_owned()),
        };

        Self { error, message }
    }

    pub fn get_error(&self) -> &RpcExceptionPayload {
        &self.error
    }
}

impl fmt::Display for RpcException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for RpcException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcExceptionPayload {
    String(String),
    Object(BTreeMap<String, String>),
}

impl From<&str> for RpcExceptionPayload {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for RpcExceptionPayload {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<BTreeMap<String, String>> for RpcExceptionPayload {
    fn from(value: BTreeMap<String, String>) -> Self {
        Self::Object(value)
    }
}
