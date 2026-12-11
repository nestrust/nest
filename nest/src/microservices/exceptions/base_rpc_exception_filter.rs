//! Source: nestjs-upstream/packages/microservices/exceptions/base-rpc-exception-filter.ts.

use crate::microservices::rpc::{RpcContext, RpcError, RpcExceptionPayload, RpcExceptionResponse};

pub trait RpcExceptionFilter {
    type Output;

    fn catch(&self, exception: &RpcError, context: &RpcContext) -> Self::Output;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BaseRpcExceptionFilter;

impl RpcExceptionFilter for BaseRpcExceptionFilter {
    type Output = RpcExceptionResponse;

    fn catch(&self, exception: &RpcError, _context: &RpcContext) -> Self::Output {
        match exception {
            RpcError::Rpc(exception) => match exception.get_error() {
                RpcExceptionPayload::String(message) => RpcExceptionResponse::message(message),
                RpcExceptionPayload::Object(values) => RpcExceptionResponse::Object(values.clone()),
            },
            RpcError::Unknown(_) | RpcError::Custom { .. } => {
                RpcExceptionResponse::message("Internal server error")
            }
        }
    }
}
