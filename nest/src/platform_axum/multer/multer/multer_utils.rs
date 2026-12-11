//! Port path for upstream `packages/platform-express/multer/multer/multer.utils.ts`.

use super::multer_constants::{
    BUSBOY_MULTIPART_BOUNDARY_NOT_FOUND, BUSBOY_MULTIPART_MALFORMED_PART_HEADER,
    BUSBOY_MULTIPART_UNEXPECTED_END_OF_FILE, BUSBOY_MULTIPART_UNEXPECTED_END_OF_FORM,
    MULTER_LIMIT_FIELD_COUNT, MULTER_LIMIT_FIELD_KEY, MULTER_LIMIT_FIELD_VALUE,
    MULTER_LIMIT_FILE_COUNT, MULTER_LIMIT_FILE_SIZE, MULTER_LIMIT_PART_COUNT,
    MULTER_LIMIT_UNEXPECTED_FILE, MULTER_MISSING_FIELD_NAME,
};
use crate::common::enums::HttpStatus;
use crate::common::exceptions::HttpException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MulterError {
    pub message: String,
    pub field: Option<String>,
}

impl MulterError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            field: None,
        }
    }

    pub fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MulterException {
    Raw(MulterError),
    Http(HttpException),
}

pub fn transform_multer_exception(error: Option<MulterException>) -> Option<MulterException> {
    match error {
        None => None,
        Some(MulterException::Http(error)) => Some(MulterException::Http(error)),
        Some(MulterException::Raw(error)) if is_known_multer_transform_message(&error.message) => {
            Some(MulterException::Http(transform_multer_error(error)))
        }
        Some(error) => Some(error),
    }
}

pub fn transform_multer_error(error: MulterError) -> HttpException {
    match error.message.as_str() {
        MULTER_LIMIT_FILE_SIZE => HttpException::new(HttpStatus::PayloadTooLarge, error.message),
        MULTER_LIMIT_FILE_COUNT
        | MULTER_LIMIT_FIELD_KEY
        | MULTER_LIMIT_FIELD_VALUE
        | MULTER_LIMIT_FIELD_COUNT
        | MULTER_LIMIT_UNEXPECTED_FILE
        | MULTER_LIMIT_PART_COUNT
        | MULTER_MISSING_FIELD_NAME => {
            let message = match error.field {
                Some(field) => format!("{} - {}", error.message, field),
                None => error.message,
            };
            HttpException::new(HttpStatus::BadRequest, message)
        }
        BUSBOY_MULTIPART_BOUNDARY_NOT_FOUND => {
            HttpException::new(HttpStatus::BadRequest, error.message)
        }
        BUSBOY_MULTIPART_MALFORMED_PART_HEADER
        | BUSBOY_MULTIPART_UNEXPECTED_END_OF_FORM
        | BUSBOY_MULTIPART_UNEXPECTED_END_OF_FILE => HttpException::new(
            HttpStatus::BadRequest,
            format!("Multipart: {}", error.message),
        ),
        _ => HttpException::new(HttpStatus::InternalServerError, error.message),
    }
}

fn is_known_multer_transform_message(message: &str) -> bool {
    matches!(
        message,
        MULTER_LIMIT_FILE_SIZE
            | MULTER_LIMIT_FILE_COUNT
            | MULTER_LIMIT_FIELD_KEY
            | MULTER_LIMIT_FIELD_VALUE
            | MULTER_LIMIT_FIELD_COUNT
            | MULTER_LIMIT_UNEXPECTED_FILE
            | MULTER_LIMIT_PART_COUNT
            | MULTER_MISSING_FIELD_NAME
            | BUSBOY_MULTIPART_BOUNDARY_NOT_FOUND
            | BUSBOY_MULTIPART_MALFORMED_PART_HEADER
            | BUSBOY_MULTIPART_UNEXPECTED_END_OF_FORM
            | BUSBOY_MULTIPART_UNEXPECTED_END_OF_FILE
    )
}
