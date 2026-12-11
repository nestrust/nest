//! Source: nestjs-upstream/packages/common/exceptions/forbidden-exception.ts.

use super::http_exception::status_exception;

status_exception!(ForbiddenException, Forbidden, "Forbidden");
