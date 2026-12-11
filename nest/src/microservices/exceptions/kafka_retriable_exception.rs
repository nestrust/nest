//! Source: nestjs-upstream/packages/microservices/exceptions/kafka-retriable-exception.ts.

use std::fmt;

use super::rpc_exception::{RpcException, RpcExceptionPayload};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaRetriableException {
    inner: RpcException,
}

impl KafkaRetriableException {
    pub fn new(error: impl Into<RpcExceptionPayload>) -> Self {
        Self {
            inner: RpcException::new(error),
        }
    }

    pub fn get_error(&self) -> &Self {
        self
    }

    pub fn rpc_exception(&self) -> &RpcException {
        &self.inner
    }
}

impl fmt::Display for KafkaRetriableException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(formatter)
    }
}

impl std::error::Error for KafkaRetriableException {}
