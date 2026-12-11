//! Source: nestjs-upstream/packages/microservices/context/exception-filters-context.ts.

use crate::microservices::rpc::{
    RpcExceptionFilterMetadata as InnerRpcExceptionFilterMetadata,
    RpcExceptionsHandler as InnerRpcExceptionsHandler, RpcParamsFactory,
};

pub type RpcExceptionFilterMetadata = InnerRpcExceptionFilterMetadata;
pub type RpcExceptionsHandler = InnerRpcExceptionsHandler;

#[derive(Default)]
pub struct ExceptionFiltersContext {
    filters: InnerRpcExceptionsHandler,
    params_factory: RpcParamsFactory,
}

impl ExceptionFiltersContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_custom_filters(&mut self, filters: Vec<RpcExceptionFilterMetadata>) {
        self.filters.set_custom_filters(filters);
    }

    pub fn filters(&self) -> &RpcExceptionsHandler {
        &self.filters
    }

    pub fn params_factory(&self) -> &RpcParamsFactory {
        &self.params_factory
    }
}
