//! Source: nestjs-upstream/packages/microservices/decorators/payload.decorator.ts.

use crate::microservices::enums::RpcParamtype;
use crate::microservices::utils::{RpcParamArgsMetadata, RpcParamDecoratorInput, RpcParamMetadata};

pub fn create_pipes_rpc_param_decorator_metadata(
    existing: RpcParamArgsMetadata,
    param_type: RpcParamtype,
    index: usize,
    data_or_pipe: Option<RpcParamDecoratorInput>,
    pipes: Vec<String>,
) -> std::collections::BTreeMap<String, RpcParamMetadata> {
    crate::microservices::utils::create_pipes_rpc_param_decorator_metadata(
        existing,
        param_type,
        index,
        data_or_pipe,
        pipes,
    )
}
