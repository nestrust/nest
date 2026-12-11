//! Source: nestjs-upstream/packages/microservices/factories/rpc-params-factory.ts.

use crate::microservices::enums::RpcParamtype;
use crate::microservices::rpc::{RpcContext, RpcParamValue};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RpcParamsFactory;

impl RpcParamsFactory {
    pub fn exchange_key_for_value<'a, T>(
        &self,
        param_type: RpcParamtype,
        context: &'a RpcContext<T>,
    ) -> Option<&'a T> {
        match param_type {
            RpcParamtype::Payload => context.payload(),
            RpcParamtype::Context => context.transport_context(),
            RpcParamtype::GrpcCall => context.grpc_call(),
        }
    }

    pub fn exchange_key_for_value_with_data<'a>(
        &self,
        param_type: RpcParamtype,
        data: Option<&str>,
        context: &'a RpcContext<RpcParamValue>,
    ) -> Option<&'a RpcParamValue> {
        match param_type {
            RpcParamtype::Payload => {
                let payload = context.payload()?;
                match data.filter(|key| !key.is_empty()) {
                    Some(key) => payload.get(key),
                    None => Some(payload),
                }
            }
            RpcParamtype::Context => context.transport_context(),
            RpcParamtype::GrpcCall => context.grpc_call(),
        }
    }
}
