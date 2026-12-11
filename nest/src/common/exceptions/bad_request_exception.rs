//! Source: nestjs-upstream/packages/common/exceptions/bad-request-exception.ts.

use super::http_exception::status_exception;

status_exception!(BadRequestException, BadRequest, "Bad Request");
