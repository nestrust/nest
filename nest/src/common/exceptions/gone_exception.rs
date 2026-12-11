//! Source: nestjs-upstream/packages/common/exceptions/gone-exception.ts.

use super::http_exception::status_exception;

status_exception!(GoneException, Gone, "Gone");
