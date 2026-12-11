//! Source: nestjs-upstream/packages/common/exceptions/misdirected-exception.ts.

use super::http_exception::status_exception;

status_exception!(MisdirectedException, Misdirected, "Misdirected");
