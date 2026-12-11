//! Source: nestjs-upstream/packages/websockets/errors/ws-exception.ts.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsException {
    error: WsExceptionError,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WsExceptionError {
    String(String),
    Object(BTreeMap<String, String>),
}

impl WsException {
    pub fn new(error: impl Into<String>) -> Self {
        let error = error.into();
        Self {
            message: error.clone(),
            error: WsExceptionError::String(error),
        }
    }

    pub fn from_object(
        entries: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let error = entries
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect::<BTreeMap<_, _>>();
        let message = error
            .get("message")
            .cloned()
            .unwrap_or_else(|| "Ws Exception".to_owned());

        Self {
            error: WsExceptionError::Object(error),
            message,
        }
    }

    pub fn get_error(&self) -> &WsExceptionError {
        &self.error
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn error(&self) -> &str {
        self.message()
    }
}
