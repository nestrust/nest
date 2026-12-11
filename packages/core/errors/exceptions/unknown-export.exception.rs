use super::runtime_exception::RuntimeException;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownExportException(pub RuntimeException);
impl UnknownExportException {
    pub fn new(token: &str, moduleName: &str) -> Self {
        Self(RuntimeException::new(format!(
            "Nest cannot export a provider/module that is not a part of the currently processed module ({moduleName}). Please verify whether the exported {token} is available in this particular context.\n\nPossible Solutions:\n- Is {token} part of the relevant providers/imports within {moduleName}?\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors\n"
        )))
    }
}
impl std::fmt::Display for UnknownExportException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UnknownExportException {}
