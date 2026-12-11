//! Port of upstream `packages/microservices/utils/param.utils.ts`.

use std::collections::BTreeMap;

use crate::microservices::context::{
    DEFAULT_CALLBACK_METADATA_KEY, DEFAULT_GRPC_CALL_METADATA_KEY,
    DEFAULT_GRPC_CONTEXT_METADATA_KEY,
};
use crate::microservices::enums::RpcParamtype;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcParamMetadata {
    pub index: usize,
    pub data: Option<String>,
    pub pipes: Vec<String>,
}

impl RpcParamMetadata {
    pub fn new(index: usize, data: Option<String>, pipes: Vec<String>) -> Self {
        Self { index, data, pipes }
    }
}

pub type RpcParamArgsMetadata = BTreeMap<String, RpcParamMetadata>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcParamDecoratorInput {
    Data(String),
    Pipe(String),
}

impl RpcParamDecoratorInput {
    pub fn data(value: impl Into<String>) -> Self {
        Self::Data(value.into())
    }

    pub fn pipe(value: impl Into<String>) -> Self {
        Self::Pipe(value.into())
    }
}

pub fn rpc_param_metadata_key(param_type: RpcParamtype, index: usize) -> String {
    format!("{}:{index}", param_type as u8)
}

pub fn assign_rpc_param_metadata(
    mut args: RpcParamArgsMetadata,
    param_type: RpcParamtype,
    index: usize,
    data: Option<String>,
    pipes: Vec<String>,
) -> RpcParamArgsMetadata {
    args.insert(
        rpc_param_metadata_key(param_type, index),
        RpcParamMetadata::new(index, data, pipes),
    );
    args
}

/// Rust analogue of upstream `createRpcParamDecorator`.
pub fn create_rpc_param_decorator_metadata(
    args: RpcParamArgsMetadata,
    param_type: RpcParamtype,
    index: usize,
    pipes: Vec<String>,
) -> RpcParamArgsMetadata {
    assign_rpc_param_metadata(args, param_type, index, None, pipes)
}

/// Rust analogue of upstream `createPipesRpcParamDecorator`.
pub fn create_pipes_rpc_param_decorator_metadata(
    args: RpcParamArgsMetadata,
    param_type: RpcParamtype,
    index: usize,
    data_or_pipe: Option<RpcParamDecoratorInput>,
    mut pipes: Vec<String>,
) -> RpcParamArgsMetadata {
    let data = match data_or_pipe {
        Some(RpcParamDecoratorInput::Data(data)) => Some(data),
        Some(RpcParamDecoratorInput::Pipe(pipe)) => {
            pipes.insert(0, pipe);
            None
        }
        None => None,
    };

    assign_rpc_param_metadata(args, param_type, index, data, pipes)
}

pub fn default_callback_metadata() -> RpcParamArgsMetadata {
    BTreeMap::from([(
        DEFAULT_CALLBACK_METADATA_KEY.to_owned(),
        RpcParamMetadata::new(0, None, Vec::new()),
    )])
}

pub fn default_grpc_callback_metadata() -> RpcParamArgsMetadata {
    let mut metadata = default_callback_metadata();
    metadata.insert(
        DEFAULT_GRPC_CONTEXT_METADATA_KEY.to_owned(),
        RpcParamMetadata::new(1, None, Vec::new()),
    );
    metadata.insert(
        DEFAULT_GRPC_CALL_METADATA_KEY.to_owned(),
        RpcParamMetadata::new(2, None, Vec::new()),
    );
    metadata
}
