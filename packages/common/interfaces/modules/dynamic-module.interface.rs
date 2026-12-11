use super::{ForwardReference, ModuleMetadata};
use std::sync::Arc;

#[derive(Clone)]
pub enum ModuleDefinition {
    Static(Arc<ModuleMetadata>),
    Dynamic(Arc<ModuleMetadata>),
    Forward(ForwardReference),
}
pub use ModuleDefinition as DynamicModule;

impl ModuleDefinition {
    pub fn static_module(metadata: ModuleMetadata) -> Self {
        Self::Static(Arc::new(metadata))
    }
    pub fn dynamic_module(metadata: ModuleMetadata) -> Self {
        Self::Dynamic(Arc::new(metadata))
    }
}
