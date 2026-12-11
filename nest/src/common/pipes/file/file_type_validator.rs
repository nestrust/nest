//! Source: nestjs-upstream/packages/common/pipes/file/file-type.validator.ts.

use super::{FileValidator, FileValidatorContext, IFile};
use regex::Regex;
use std::fmt;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum FileTypeMatcher {
    Pattern(String),
    Regex(Regex),
}

impl FileTypeMatcher {
    pub fn pattern(file_type: impl Into<String>) -> Self {
        Self::Pattern(file_type.into())
    }

    pub fn regex(pattern: &str) -> Result<Self, regex::Error> {
        Regex::new(pattern).map(Self::Regex)
    }

    fn is_match(&self, value: &str) -> bool {
        match self {
            Self::Pattern(pattern) => value.contains(pattern),
            Self::Regex(regex) => regex.is_match(value),
        }
    }
}

impl fmt::Display for FileTypeMatcher {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pattern(pattern) => formatter.write_str(pattern),
            Self::Regex(regex) => formatter.write_str(regex.as_str()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileTypeValidatorConfig {
    pub file_type: FileTypeMatcher,
    pub skip_magic_numbers_validation: bool,
    pub fallback_to_mimetype: bool,
}

#[derive(Clone)]
pub enum FileTypeValidatorErrorMessage {
    Static(String),
    Dynamic(Arc<dyn Fn(FileValidatorContext<FileTypeValidatorConfig>) -> String + Send + Sync>),
}

#[derive(Clone)]
pub struct FileTypeValidatorOptions {
    pub file_type: FileTypeMatcher,
    pub error_message: Option<FileTypeValidatorErrorMessage>,
    pub skip_magic_numbers_validation: bool,
    pub fallback_to_mimetype: bool,
}

impl FileTypeValidatorOptions {
    pub fn new(file_type: impl Into<String>) -> Self {
        Self {
            file_type: FileTypeMatcher::pattern(file_type),
            error_message: None,
            skip_magic_numbers_validation: false,
            fallback_to_mimetype: false,
        }
    }

    pub fn regex(pattern: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            file_type: FileTypeMatcher::regex(pattern)?,
            error_message: None,
            skip_magic_numbers_validation: false,
            fallback_to_mimetype: false,
        })
    }

    pub fn with_error_message(mut self, error_message: impl Into<String>) -> Self {
        self.error_message = Some(FileTypeValidatorErrorMessage::Static(error_message.into()));
        self
    }

    pub fn with_dynamic_error_message(
        mut self,
        error_message: impl Fn(FileValidatorContext<FileTypeValidatorConfig>) -> String
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.error_message = Some(FileTypeValidatorErrorMessage::Dynamic(Arc::new(
            error_message,
        )));
        self
    }

    pub fn skip_magic_numbers_validation(mut self) -> Self {
        self.skip_magic_numbers_validation = true;
        self
    }

    pub fn fallback_to_mimetype(mut self) -> Self {
        self.fallback_to_mimetype = true;
        self
    }

    fn config(&self) -> FileTypeValidatorConfig {
        FileTypeValidatorConfig {
            file_type: self.file_type.clone(),
            skip_magic_numbers_validation: self.skip_magic_numbers_validation,
            fallback_to_mimetype: self.fallback_to_mimetype,
        }
    }
}

#[derive(Clone)]
pub struct FileTypeValidator {
    pub validation_options: FileTypeValidatorOptions,
}

impl FileTypeValidator {
    pub fn new(validation_options: FileTypeValidatorOptions) -> Self {
        Self { validation_options }
    }
}

impl FileValidator for FileTypeValidator {
    fn is_valid(&self, file: Option<&IFile>) -> bool {
        let Some(file) = file else {
            return false;
        };

        if self.validation_options.skip_magic_numbers_validation {
            return self.validation_options.file_type.is_match(&file.mimetype);
        }

        if let Some(buffer) = file.buffer.as_deref() {
            if let Some(detected_mime) = detect_mime_from_buffer(buffer) {
                return self.validation_options.file_type.is_match(detected_mime);
            }
            if self.validation_options.fallback_to_mimetype {
                return self.validation_options.file_type.is_match(&file.mimetype);
            }
            return false;
        }

        self.validation_options.fallback_to_mimetype
            && self.validation_options.file_type.is_match(&file.mimetype)
    }

    fn build_error_message(&self, file: Option<&IFile>) -> String {
        if let Some(error_message) = &self.validation_options.error_message {
            return match error_message {
                FileTypeValidatorErrorMessage::Static(message) => message.clone(),
                FileTypeValidatorErrorMessage::Dynamic(message) => message(FileValidatorContext {
                    file: file.cloned(),
                    config: self.validation_options.config(),
                }),
            };
        }

        if let Some(file) = file
            && !file.mimetype.is_empty()
            && file.buffer.is_none()
            && !self.validation_options.fallback_to_mimetype
            && !self.validation_options.skip_magic_numbers_validation
        {
            return format!(
                "Validation failed (file buffer is not available; file type validation could not be performed; expected type is {})",
                self.validation_options.file_type
            );
        }

        if let Some(file) = file.filter(|file| !file.mimetype.is_empty()) {
            let base_message = format!(
                "Validation failed (current file type is {}, expected type is {})",
                file.mimetype, self.validation_options.file_type
            );

            if self.validation_options.fallback_to_mimetype {
                return format!(
                    "{base_message} - magic number detection failed, used mimetype fallback"
                );
            }

            return base_message;
        }

        format!(
            "Validation failed (expected type is {})",
            self.validation_options.file_type
        )
    }
}

fn detect_mime_from_buffer(buffer: &[u8]) -> Option<&'static str> {
    if buffer.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Some("image/png");
    }
    if buffer.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("image/jpeg");
    }
    if buffer.starts_with(b"GIF87a") || buffer.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if buffer.starts_with(b"%PDF-") {
        return Some("application/pdf");
    }
    if buffer.starts_with(b"PK\x03\x04")
        || buffer.starts_with(b"PK\x05\x06")
        || buffer.starts_with(b"PK\x07\x08")
    {
        return Some("application/zip");
    }
    if buffer.starts_with(&[0x1f, 0x8b, 0x08]) {
        return Some("application/gzip");
    }
    if buffer.starts_with(b"BMP") {
        return Some("image/bmp");
    }
    if buffer.starts_with(b"II*\0") || buffer.starts_with(b"MM\0*") {
        return Some("image/tiff");
    }
    if buffer.len() >= 12 && buffer.starts_with(b"RIFF") && &buffer[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if buffer.len() >= 12 && &buffer[4..8] == b"ftyp" {
        return Some("video/mp4");
    }
    None
}
