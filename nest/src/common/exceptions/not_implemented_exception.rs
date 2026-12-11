//! Source: nestjs-upstream/packages/common/exceptions/not-implemented-exception.ts.

use super::http_exception::status_exception;

status_exception!(NotImplementedException, NotImplemented, "Not Implemented");
