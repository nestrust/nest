//! Source: nestjs-upstream/packages/common/exceptions/unauthorized-exception.ts.

use super::http_exception::status_exception;

status_exception!(UnauthorizedException, Unauthorized, "Unauthorized");
