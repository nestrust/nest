#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeException {
    message: String,
}
impl RuntimeException {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
    pub fn what(&self) -> &str {
        &self.message
    }
}
impl Default for RuntimeException {
    fn default() -> Self {
        Self::new("")
    }
}
impl std::fmt::Display for RuntimeException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.what())
    }
}
impl std::error::Error for RuntimeException {}
