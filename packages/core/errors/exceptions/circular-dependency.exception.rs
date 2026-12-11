use super::runtime_exception::RuntimeException;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CircularDependencyException(pub RuntimeException);
impl CircularDependencyException {
    pub fn new(context: Option<&str>) -> Self {
        let ctx = context
            .filter(|s| !s.is_empty())
            .map(|s| format!(" inside {s}"))
            .unwrap_or_default();
        Self(RuntimeException::new(format!(
            "A circular dependency has been detected{ctx}. Please, make sure that each side of a bidirectional relationships are decorated with \"forwardRef()\". Note that circular relationships between custom providers (e.g., factories) are not supported since functions cannot be called more than once."
        )))
    }
}
impl std::fmt::Display for CircularDependencyException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for CircularDependencyException {}
