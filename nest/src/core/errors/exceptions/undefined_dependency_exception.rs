//! Source: nestjs-upstream/packages/core/errors/exceptions/undefined-dependency.exception.ts.

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndefinedDependencyException {
    inner: RuntimeException,
}

impl UndefinedDependencyException {
    pub fn new(
        type_name: impl AsRef<str>,
        index: usize,
        dependency_context: impl AsRef<str>,
    ) -> Self {
        Self {
            inner: RuntimeException::new(format!(
                "Nest can't resolve dependencies of the {} (?). Please make sure that the argument at index [{}] is available in the {} context.",
                type_name.as_ref(),
                index,
                dependency_context.as_ref()
            )),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
