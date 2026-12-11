use super::runtime_exception::RuntimeException;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownElementException(pub RuntimeException);
impl UnknownElementException {
    pub fn new(name: Option<&str>) -> Self {
        let name = name.filter(|s| !s.is_empty()).unwrap_or("given");
        Self(RuntimeException::new(format!(
            "Nest could not find {name} element (this provider does not exist in the current context)"
        )))
    }
}
impl std::fmt::Display for UnknownElementException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UnknownElementException {}
