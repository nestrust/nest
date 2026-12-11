use super::runtime_exception::RuntimeException;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownModuleException(pub RuntimeException);
impl UnknownModuleException {
    pub fn new(moduleName: Option<&str>) -> Self {
        let name = moduleName
            .filter(|s| !s.is_empty())
            .map(|s| format!("\"{s}\""))
            .unwrap_or_else(|| "it".into());
        Self(RuntimeException::new(format!(
            "Nest could not select the given module ({name} does not exist in current context)."
        )))
    }
}
impl std::fmt::Display for UnknownModuleException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UnknownModuleException {}
