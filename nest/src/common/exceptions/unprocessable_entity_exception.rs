//! Source: nestjs-upstream/packages/common/exceptions/unprocessable-entity-exception.ts.

use super::http_exception::status_exception;

status_exception!(
    UnprocessableEntityException,
    UnprocessableEntity,
    "Unprocessable Entity"
);
