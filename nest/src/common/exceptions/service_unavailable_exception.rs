//! Source: nestjs-upstream/packages/common/exceptions/service-unavailable-exception.ts.

use super::http_exception::status_exception;

status_exception!(
    ServiceUnavailableException,
    ServiceUnavailable,
    "Service Unavailable"
);
