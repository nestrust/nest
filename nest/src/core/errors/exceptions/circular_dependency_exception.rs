//! Source: nestjs-upstream/packages/core/errors/exceptions/circular-dependency.exception.ts.

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CircularDependencyException {
    inner: RuntimeException,
}

impl CircularDependencyException {
    pub fn new(context: Option<&str>) -> Self {
        let ctx = context
            .map(|value| format!(" inside {value}"))
            .unwrap_or_default();
        Self {
            inner: RuntimeException::new(format!(
                "A circular dependency has been detected{ctx}. Please, make sure that each side of a bidirectional relationships are decorated with \"forwardRef()\". Note that circular relationships between custom providers (e.g., factories) are not supported since functions cannot be called more than once."
            )),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
