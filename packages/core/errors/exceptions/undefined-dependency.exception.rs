use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndefinedDependencyException(pub RuntimeException);
impl UndefinedDependencyException {
    pub fn new(
        ty: &str,
        context: &crate::injector::injector::InjectorDependencyContext,
        module: Option<&crate::injector::module::Module>,
    ) -> Self {
        Self(RuntimeException::new(UNKNOWN_DEPENDENCIES_MESSAGE(
            ty, context, module,
        )))
    }
}
impl std::fmt::Display for UndefinedDependencyException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UndefinedDependencyException {}
