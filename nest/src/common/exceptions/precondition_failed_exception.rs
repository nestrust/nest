//! Source: nestjs-upstream/packages/common/exceptions/precondition-failed-exception.ts.

use super::http_exception::status_exception;

status_exception!(
    PreconditionFailedException,
    PreconditionFailed,
    "Precondition Failed"
);
