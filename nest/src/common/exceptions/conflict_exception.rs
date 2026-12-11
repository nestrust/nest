//! Source: nestjs-upstream/packages/common/exceptions/conflict-exception.ts.

use super::http_exception::status_exception;

status_exception!(ConflictException, Conflict, "Conflict");
