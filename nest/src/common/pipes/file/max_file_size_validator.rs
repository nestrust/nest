//! Source: nestjs-upstream/packages/common/pipes/file/max-file-size.validator.ts.

use super::{FileValidator, FileValidatorContext, IFile};
use std::sync::Arc;

#[derive(Clone)]
pub enum MaxFileSizeValidatorMessage {
    Static(String),
    Dynamic(Arc<dyn Fn(u64) -> String + Send + Sync>),
}

#[derive(Clone)]
pub enum MaxFileSizeValidatorErrorMessage {
    Static(String),
    Dynamic(Arc<dyn Fn(FileValidatorContext<MaxFileSizeValidatorConfig>) -> String + Send + Sync>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaxFileSizeValidatorConfig {
    pub max_size: u64,
}

#[derive(Clone, Default)]
pub struct MaxFileSizeValidatorOptions {
    pub max_size: u64,
    pub message: Option<MaxFileSizeValidatorMessage>,
    pub error_message: Option<MaxFileSizeValidatorErrorMessage>,
}

impl MaxFileSizeValidatorOptions {
    pub fn new(max_size: u64) -> Self {
        Self {
            max_size,
            message: None,
            error_message: None,
        }
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(MaxFileSizeValidatorMessage::Static(message.into()));
        self
    }

    pub fn with_dynamic_message(
        mut self,
        message: impl Fn(u64) -> String + Send + Sync + 'static,
    ) -> Self {
        self.message = Some(MaxFileSizeValidatorMessage::Dynamic(Arc::new(message)));
        self
    }

    pub fn with_error_message(mut self, error_message: impl Into<String>) -> Self {
        self.error_message = Some(MaxFileSizeValidatorErrorMessage::Static(
            error_message.into(),
        ));
        self
    }

    pub fn with_dynamic_error_message(
        mut self,
        error_message: impl Fn(FileValidatorContext<MaxFileSizeValidatorConfig>) -> String
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.error_message = Some(MaxFileSizeValidatorErrorMessage::Dynamic(Arc::new(
            error_message,
        )));
        self
    }
}

#[derive(Clone)]
pub struct MaxFileSizeValidator {
    pub validation_options: MaxFileSizeValidatorOptions,
}

impl MaxFileSizeValidator {
    pub fn new(validation_options: MaxFileSizeValidatorOptions) -> Self {
        Self { validation_options }
    }
}

impl FileValidator for MaxFileSizeValidator {
    fn is_valid(&self, file: Option<&IFile>) -> bool {
        file.is_none_or(|file| file.size < self.validation_options.max_size)
    }

    fn build_error_message(&self, file: Option<&IFile>) -> String {
        if let Some(error_message) = &self.validation_options.error_message {
            return match error_message {
                MaxFileSizeValidatorErrorMessage::Static(message) => message.clone(),
                MaxFileSizeValidatorErrorMessage::Dynamic(message) => {
                    message(FileValidatorContext {
                        file: file.cloned(),
                        config: MaxFileSizeValidatorConfig {
                            max_size: self.validation_options.max_size,
                        },
                    })
                }
            };
        }

        if let Some(message) = &self.validation_options.message {
            return match message {
                MaxFileSizeValidatorMessage::Static(message) => message.clone(),
                MaxFileSizeValidatorMessage::Dynamic(message) => {
                    message(self.validation_options.max_size)
                }
            };
        }

        if let Some(file) = file.filter(|file| file.size != 0) {
            return format!(
                "Validation failed (current file size is {}, expected size is less than {})",
                file.size, self.validation_options.max_size
            );
        }
        format!(
            "Validation failed (expected size is less than {})",
            self.validation_options.max_size
        )
    }
}
