//! Source: nestjs-upstream/packages/common/utils/http-error-by-code.util.ts.

use crate::common::enums::HttpStatus;
use crate::common::exceptions::HttpException;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpErrorByCodeEntry {
    pub status: HttpStatus,
    pub exception_name: &'static str,
    pub default_message: &'static str,
}

impl HttpErrorByCodeEntry {
    pub fn exception(self, message: Option<impl Into<String>>) -> HttpException {
        HttpException::new(
            self.status,
            message
                .map(Into::into)
                .unwrap_or_else(|| self.default_message.to_owned()),
        )
    }
}

pub const HTTP_ERROR_BY_CODE: [HttpErrorByCodeEntry; 19] = [
    HttpErrorByCodeEntry {
        status: HttpStatus::BadGateway,
        exception_name: "BadGatewayException",
        default_message: "Bad Gateway",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::BadRequest,
        exception_name: "BadRequestException",
        default_message: "Bad Request",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::Conflict,
        exception_name: "ConflictException",
        default_message: "Conflict",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::Forbidden,
        exception_name: "ForbiddenException",
        default_message: "Forbidden",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::GatewayTimeout,
        exception_name: "GatewayTimeoutException",
        default_message: "Gateway Timeout",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::Gone,
        exception_name: "GoneException",
        default_message: "Gone",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::ImATeapot,
        exception_name: "ImATeapotException",
        default_message: "I'm a teapot",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::InternalServerError,
        exception_name: "InternalServerErrorException",
        default_message: "Internal Server Error",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::MethodNotAllowed,
        exception_name: "MethodNotAllowedException",
        default_message: "Method Not Allowed",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::NotAcceptable,
        exception_name: "NotAcceptableException",
        default_message: "Not Acceptable",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::NotFound,
        exception_name: "NotFoundException",
        default_message: "Not Found",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::NotImplemented,
        exception_name: "NotImplementedException",
        default_message: "Not Implemented",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::PayloadTooLarge,
        exception_name: "PayloadTooLargeException",
        default_message: "Payload Too Large",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::PreconditionFailed,
        exception_name: "PreconditionFailedException",
        default_message: "Precondition Failed",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::RequestTimeout,
        exception_name: "RequestTimeoutException",
        default_message: "Request Timeout",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::ServiceUnavailable,
        exception_name: "ServiceUnavailableException",
        default_message: "Service Unavailable",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::Unauthorized,
        exception_name: "UnauthorizedException",
        default_message: "Unauthorized",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::UnprocessableEntity,
        exception_name: "UnprocessableEntityException",
        default_message: "Unprocessable Entity",
    },
    HttpErrorByCodeEntry {
        status: HttpStatus::UnsupportedMediaType,
        exception_name: "UnsupportedMediaTypeException",
        default_message: "Unsupported Media Type",
    },
];

pub fn http_error_by_code(status: HttpStatus) -> Option<HttpErrorByCodeEntry> {
    HTTP_ERROR_BY_CODE
        .iter()
        .copied()
        .find(|entry| entry.status == status)
}
