//! Source: nestjs-upstream/packages/common/exceptions/http-version-not-supported-exception.ts.

use super::http_exception::status_exception;

status_exception!(
    HttpVersionNotSupportedException,
    HttpVersionNotSupported,
    "HTTP Version Not Supported"
);
