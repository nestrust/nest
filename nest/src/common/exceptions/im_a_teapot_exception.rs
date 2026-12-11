//! Source: nestjs-upstream/packages/common/exceptions/im-a-teapot-exception.ts.

use super::http_exception::status_exception;

status_exception!(ImATeapotException, ImATeapot, "I'm a teapot");
