//! Source: nestjs-upstream/packages/common/exceptions/unsupported-media-type-exception.ts.

use super::http_exception::status_exception;

status_exception!(
    UnsupportedMediaTypeException,
    UnsupportedMediaType,
    "Unsupported Media Type"
);
