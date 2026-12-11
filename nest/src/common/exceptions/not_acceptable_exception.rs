//! Source: nestjs-upstream/packages/common/exceptions/not-acceptable-exception.ts.

use super::http_exception::status_exception;

status_exception!(NotAcceptableException, NotAcceptable, "Not Acceptable");
