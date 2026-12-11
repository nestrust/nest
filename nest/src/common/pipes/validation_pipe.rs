//! Source: nestjs-upstream/packages/common/pipes/validation.pipe.ts.

use super::ParsePipeError;

pub trait Validatable {
    fn validate(&self) -> Result<(), Vec<String>>;
}

pub struct ValidationPipe {
    pub transform: bool,
    pub disable_error_messages: bool,
}

impl ValidationPipe {
    pub fn new() -> Self {
        Self {
            transform: false,
            disable_error_messages: false,
        }
    }

    pub fn transform_enabled(mut self) -> Self {
        self.transform = true;
        self
    }

    pub fn disable_error_messages(mut self) -> Self {
        self.disable_error_messages = true;
        self
    }

    pub fn validate<T>(&self, value: T) -> Result<T, ParsePipeError>
    where
        T: Validatable,
    {
        value.validate().map_err(|errors| {
            let message = if self.disable_error_messages || errors.is_empty() {
                "Validation failed"
            } else {
                "Validation failed (constraints violated)"
            };
            ParsePipeError::new("ValidationPipe", errors.join(", "), message)
        })?;
        Ok(value)
    }
}

impl Default for ValidationPipe {
    fn default() -> Self {
        Self::new()
    }
}
