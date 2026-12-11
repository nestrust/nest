use super::params_metadata_interface::ParamMetadata;
use std::any::TypeId;
/// Immutable parameter descriptors; native callers may supply explicit extraction
/// metadata rather than requiring a JavaScript Reflect metadata runtime.
#[derive(Clone, Default)]
pub struct ExternalHandlerMetadata {
    pub argsLength: usize,
    pub paramtypes: Vec<Option<TypeId>>,
    pub params: Vec<ParamMetadata>,
}
impl ExternalHandlerMetadata {
    pub fn getParamsMetadata(&self) -> Vec<ParamMetadata> {
        self.params.clone()
    }
}
