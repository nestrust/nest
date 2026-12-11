//! Source: nestjs-upstream/packages/microservices/context/request-context-host.ts.

use crate::microservices::rpc::RpcContext;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestContextHost<TData, TContext = RpcContext> {
    pattern: String,
    data: TData,
    context: TContext,
}

impl<TData, TContext> RequestContextHost<TData, TContext> {
    pub fn new(pattern: impl Into<String>, data: TData, context: TContext) -> Self {
        Self {
            pattern: pattern.into(),
            data,
            context,
        }
    }

    pub fn create(pattern: impl Into<String>, data: TData, context: TContext) -> Self {
        Self::new(pattern, data, context)
    }

    pub fn get_data(&self) -> &TData {
        &self.data
    }

    pub fn get_pattern(&self) -> &str {
        &self.pattern
    }

    pub fn get_context(&self) -> &TContext {
        &self.context
    }
}
