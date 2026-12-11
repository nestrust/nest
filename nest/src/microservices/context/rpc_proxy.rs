//! Source: nestjs-upstream/packages/microservices/context/rpc-proxy.ts.

use crate::microservices::rpc::{RpcContext, RpcError, RpcExceptionResponse, RpcExceptionsHandler};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcProxyResult<T, E = RpcExceptionResponse> {
    Value(T),
    Stream(Vec<Result<T, E>>),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RpcProxy;

impl RpcProxy {
    pub fn create<T, F>(
        target_callback: F,
        exceptions_handler: RpcExceptionsHandler,
    ) -> impl Fn(Vec<String>) -> Result<RpcProxyResult<T, RpcExceptionResponse>, RpcExceptionResponse>
    where
        F: Fn(Vec<String>) -> Result<RpcProxyResult<T, RpcError>, RpcError>,
        T: Clone,
    {
        move |args| {
            let callback_result: Result<RpcProxyResult<T, RpcError>, RpcError> =
                target_callback(args.clone());
            match callback_result {
                Ok(RpcProxyResult::Value(value)) => Ok(RpcProxyResult::Value(value)),
                Ok(RpcProxyResult::Stream(items)) => {
                    let host = RpcContext::new(args);
                    Ok(RpcProxyResult::Stream(
                        items
                            .into_iter()
                            .map(|item| {
                                item.map_err(|error| exceptions_handler.handle(&error, &host))
                            })
                            .collect(),
                    ))
                }
                Err(error) => {
                    let host = RpcContext::new(args);
                    Err(exceptions_handler.handle(&error, &host))
                }
            }
        }
    }
}
