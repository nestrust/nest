//! Source: nestjs-upstream/packages/common/exceptions/internal-server-error-exception.ts.

use super::http_exception::status_exception;

status_exception!(
    InternalServerErrorException,
    InternalServerError,
    "Internal Server Error"
);
