//! Source: nestjs-upstream/packages/microservices/context/rpc-context-creator.ts.

use crate::microservices::rpc::{RpcContext, RpcParamValue};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RpcContextCreator;

impl RpcContextCreator {
    pub fn create(args: Vec<RpcParamValue>) -> RpcContext<RpcParamValue> {
        RpcContext::new(args)
    }
}
