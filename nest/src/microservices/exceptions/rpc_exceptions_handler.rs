//! Source: nestjs-upstream/packages/microservices/exceptions/rpc-exceptions-handler.ts.

use std::any::{Any, TypeId};

use crate::microservices::rpc::{
    BaseRpcExceptionFilter, RpcContext, RpcError, RpcException, RpcExceptionFilter,
    RpcExceptionResponse as InnerRpcExceptionResponse,
};

pub type RpcExceptionResponse = InnerRpcExceptionResponse;

type RpcFilterFn = dyn Fn(&RpcError, &RpcContext) -> RpcExceptionResponse;

pub struct RpcExceptionFilterMetadata {
    exception_metatypes: Vec<TypeId>,
    func: Box<RpcFilterFn>,
}

impl RpcExceptionFilterMetadata {
    pub fn for_type<T: Any>(
        func: impl Fn(&RpcError, &RpcContext) -> RpcExceptionResponse + 'static,
    ) -> Self {
        Self {
            exception_metatypes: vec![TypeId::of::<T>()],
            func: Box::new(func),
        }
    }

    pub fn catch_all(
        func: impl Fn(&RpcError, &RpcContext) -> RpcExceptionResponse + 'static,
    ) -> Self {
        Self {
            exception_metatypes: Vec::new(),
            func: Box::new(func),
        }
    }

    fn matches(&self, exception: &RpcError) -> bool {
        self.exception_metatypes.is_empty()
            || self.exception_metatypes.iter().any(|type_id| {
                *type_id
                    == match exception {
                        RpcError::Rpc(_) => TypeId::of::<RpcException>(),
                        RpcError::Unknown(_) => TypeId::of::<()>(),
                        RpcError::Custom { type_id, .. } => *type_id,
                    }
            })
    }
}

#[derive(Default)]
pub struct RpcExceptionsHandler {
    filters: Vec<RpcExceptionFilterMetadata>,
    base_filter: BaseRpcExceptionFilter,
}

impl RpcExceptionsHandler {
    pub fn handle(&self, exception: &RpcError, host: &RpcContext) -> RpcExceptionResponse {
        self.invoke_custom_filters(exception, host)
            .unwrap_or_else(|| self.base_filter.catch(exception, host))
    }

    pub fn set_custom_filters(&mut self, filters: Vec<RpcExceptionFilterMetadata>) {
        self.filters = filters;
    }

    pub fn invoke_custom_filters(
        &self,
        exception: &RpcError,
        host: &RpcContext,
    ) -> Option<RpcExceptionResponse> {
        self.filters
            .iter()
            .find(|filter| filter.matches(exception))
            .map(|filter| (filter.func)(exception, host))
    }
}
