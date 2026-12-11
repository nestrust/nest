//! Pipe pipeline ported from upstream `packages/core/pipes`.

pub mod params_token_factory;
pub mod pipes_consumer;
pub mod pipes_context_creator;

pub use params_token_factory::ParamsTokenFactory;
pub use pipes_consumer::{
    PipeArgumentMetadata, PipeTransform, PipeTransformMetadata, PipesConsumer, StringPipeTransform,
};
pub use pipes_context_creator::{
    PipeInstanceMetadata, PipeInstanceWrapper, PipeProviderMetadata, PipesContextCreator,
};
