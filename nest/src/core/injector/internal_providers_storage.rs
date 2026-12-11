//! Source: nestjs-upstream/packages/core/injector/internal-providers-storage.ts.

use crate::core::helpers::HttpAdapterHost;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InternalProvidersStorage<T = String> {
    http_adapter_host: HttpAdapterHost<T>,
    http_adapter: Option<T>,
}

impl<T> Default for InternalProvidersStorage<T> {
    fn default() -> Self {
        Self {
            http_adapter_host: HttpAdapterHost::new(),
            http_adapter: None,
        }
    }
}

impl<T> InternalProvidersStorage<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn http_adapter_host(&self) -> &HttpAdapterHost<T> {
        &self.http_adapter_host
    }

    pub fn http_adapter(&self) -> Option<&T> {
        self.http_adapter.as_ref()
    }
}

impl<T: Clone> InternalProvidersStorage<T> {
    pub fn set_http_adapter(&mut self, http_adapter: T) {
        self.http_adapter = Some(http_adapter.clone());
        self.http_adapter_host.set_http_adapter(http_adapter);
    }
}
