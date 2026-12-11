//! Port of upstream `errors/invalid-proto-definition.exception.ts`.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidProtoDefinitionException {
    pub path: String,
    pub message: String,
}

impl InvalidProtoDefinitionException {
    pub fn new(path: impl Into<String>) -> Self {
        let path = path.into();
        Self {
            message: format!("The invalid .proto definition (file at \"{path}\" not found)"),
            path,
        }
    }
}

impl fmt::Display for InvalidProtoDefinitionException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidProtoDefinitionException {}
