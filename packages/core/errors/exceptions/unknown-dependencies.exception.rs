use super::runtime_exception::RuntimeException;
use crate::{
    errors::messages::UNKNOWN_DEPENDENCIES_MESSAGE,
    injector::{injector::InjectorDependencyContext, module::Module},
};
#[derive(Clone)]
pub struct UnknownDependenciesException {
    message: RuntimeException,
    pub r#type: String,
    pub context: InjectorDependencyContext,
    pub moduleRef: Option<String>,
    pub metadata: Option<String>,
}
impl UnknownDependenciesException {
    pub fn new(
        ty: &str,
        context: InjectorDependencyContext,
        module: Option<&Module>,
        metadata: Option<String>,
    ) -> Self {
        Self {
            message: RuntimeException::new(UNKNOWN_DEPENDENCIES_MESSAGE(ty, &context, module)),
            r#type: ty.into(),
            context,
            moduleRef: module.map(|m| m.id().to_owned()),
            metadata,
        }
    }
}
impl std::fmt::Debug for UnknownDependenciesException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UnknownDependenciesException")
            .field("message", &self.message)
            .field("type", &self.r#type)
            .field("moduleRef", &self.moduleRef)
            .field("metadata", &self.metadata)
            .finish_non_exhaustive()
    }
}
impl std::fmt::Display for UnknownDependenciesException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message.fmt(f)
    }
}
impl std::error::Error for UnknownDependenciesException {}
