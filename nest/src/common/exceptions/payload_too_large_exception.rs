//! Source: nestjs-upstream/packages/common/exceptions/payload-too-large-exception.ts.

use super::http_exception::status_exception;

status_exception!(
    PayloadTooLargeException,
    PayloadTooLarge,
    "Payload Too Large"
);
