//! Source: nestjs-upstream/packages/common/exceptions/http.exception.ts.

use crate::common::enums::HttpStatus;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpException {
    pub status: HttpStatus,
    pub message: String,
    pub error: Option<String>,
}

impl HttpException {
    pub fn new(status: HttpStatus, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            error: None,
        }
    }

    pub fn with_error(
        status: HttpStatus,
        message: impl Into<String>,
        error: impl Into<String>,
    ) -> Self {
        Self {
            status,
            message: message.into(),
            error: Some(error.into()),
        }
    }

    pub const fn get_status(&self) -> HttpStatus {
        self.status
    }

    pub fn get_response(&self) -> HttpExceptionBody<'_> {
        HttpExceptionBody {
            status_code: self.status.as_u16(),
            message: &self.message,
            error: self.error.as_deref(),
        }
    }
}

impl fmt::Display for HttpException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "HttpException: {}", self.message)
    }
}

impl std::error::Error for HttpException {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpExceptionBody<'a> {
    pub status_code: u16,
    pub message: &'a str,
    pub error: Option<&'a str>,
}

macro_rules! status_exception {
    ($name:ident, $status:ident, $message:literal) => {
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name(pub $crate::common::exceptions::HttpException);

        impl Default for $name {
            fn default() -> Self {
                Self($crate::common::exceptions::HttpException::new(
                    $crate::common::enums::HttpStatus::$status,
                    $message,
                ))
            }
        }

        impl $name {
            pub fn new(message: impl Into<String>) -> Self {
                Self($crate::common::exceptions::HttpException::new(
                    $crate::common::enums::HttpStatus::$status,
                    message,
                ))
            }

            pub fn with_error(message: impl Into<String>, error: impl Into<String>) -> Self {
                Self($crate::common::exceptions::HttpException::with_error(
                    $crate::common::enums::HttpStatus::$status,
                    message,
                    error,
                ))
            }

            pub const fn get_status(&self) -> $crate::common::enums::HttpStatus {
                self.0.get_status()
            }

            pub fn get_response(&self) -> $crate::common::exceptions::HttpExceptionBody<'_> {
                self.0.get_response()
            }
        }

        impl From<$name> for $crate::common::exceptions::HttpException {
            fn from(exception: $name) -> Self {
                exception.0
            }
        }

        impl std::ops::Deref for $name {
            type Target = $crate::common::exceptions::HttpException;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }
    };
}

pub(crate) use status_exception;
