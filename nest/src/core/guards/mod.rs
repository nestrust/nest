//! Guard pipeline ported from upstream `packages/core/guards`.

pub mod constants;
pub mod guards_consumer;
pub mod guards_context_creator;

pub use constants::FORBIDDEN_MESSAGE;
pub use guards_consumer::{
    CanActivate, GuardActivationError, GuardActivationResult, GuardsConsumer,
};
pub use guards_context_creator::{
    GuardInstanceMetadata, GuardInstanceWrapper, GuardProviderMetadata, GuardsContextCreator,
};
