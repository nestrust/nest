//! Source: nestjs-upstream/packages/common/exceptions/request-timeout-exception.ts.

use super::http_exception::status_exception;

status_exception!(RequestTimeoutException, RequestTimeout, "Request Timeout");
