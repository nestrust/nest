use crate::helpers::http_adapter_host::HttpAdapterHost;
use crate::injector::instance_wrapper::Instance;
use std::sync::Arc;
#[derive(Default)]
pub struct InternalProvidersStorage {
    httpAdapterHost: Arc<HttpAdapterHost>,
}
impl InternalProvidersStorage {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn httpAdapterHost(&self) -> Arc<HttpAdapterHost> {
        self.httpAdapterHost.clone()
    }
    pub fn httpAdapter(&self) -> Option<Instance> {
        self.httpAdapterHost.httpAdapter()
    }
    pub fn set_httpAdapter(&self, adapter: Instance) {
        self.httpAdapterHost.set_httpAdapter(adapter);
    }
}
