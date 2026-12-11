//! Source: nestjs-upstream/packages/common/exceptions/method-not-allowed-exception.ts.

use super::http_exception::status_exception;

status_exception!(
    MethodNotAllowedException,
    MethodNotAllowed,
    "Method Not Allowed"
);
