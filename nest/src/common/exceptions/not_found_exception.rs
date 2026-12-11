//! Source: nestjs-upstream/packages/common/exceptions/not-found-exception.ts.

use super::http_exception::status_exception;

status_exception!(NotFoundException, NotFound, "Not Found");
