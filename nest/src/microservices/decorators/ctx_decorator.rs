//! Source: nestjs-upstream/packages/microservices/decorators/ctx.decorator.ts.

use crate::microservices::enums::RpcParamtype;
use crate::microservices::utils::{RpcParamArgsMetadata, RpcParamMetadata};

pub fn create_rpc_param_decorator_metadata(
    existing: RpcParamArgsMetadata,
    param_type: RpcParamtype,
    index: usize,
    pipes: Vec<String>,
) -> std::collections::BTreeMap<String, RpcParamMetadata> {
    crate::microservices::utils::create_rpc_param_decorator_metadata(
        existing, param_type, index, pipes,
    )
}
