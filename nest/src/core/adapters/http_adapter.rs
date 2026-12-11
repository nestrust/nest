//! Source: nestjs-upstream/packages/core/adapters/http-adapter.ts.

use crate::core::metadata::RouteMetadata;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpAdapterError {
    pub message: String,
}

impl HttpAdapterError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

pub trait HttpAdapter {
    fn name(&self) -> &str {
        "http-adapter"
    }

    fn register_route(&mut self, _route: &RouteMetadata) -> Result<(), HttpAdapterError> {
        Ok(())
    }

    fn listen(&mut self, address: &str) -> Result<(), HttpAdapterError>;

    fn close(&mut self) -> Result<(), HttpAdapterError> {
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HttpAdapterHost {
    adapter_name: Option<String>,
}

impl HttpAdapterHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn adapter_name(&self) -> Option<&str> {
        self.adapter_name.as_deref()
    }

    pub fn set_adapter_name(&mut self, name: impl Into<String>) {
        self.adapter_name = Some(name.into());
    }
}
