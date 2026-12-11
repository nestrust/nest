//! Source: nestjs-upstream/packages/core/errors/exception-handler.ts.

use crate::core::exceptions::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionHandler {
    pub handled: Vec<String>,
}

impl ExceptionHandler {
    pub fn new() -> Self {
        Self {
            handled: Vec::new(),
        }
    }

    pub fn handle(&mut self, exception: &RuntimeException) {
        self.handled.push(exception.what().to_string());
    }
}

impl Default for ExceptionHandler {
    fn default() -> Self {
        Self::new()
    }
}
