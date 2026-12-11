//! Source: nestjs-upstream/packages/common/exceptions/gateway-timeout-exception.ts.

use super::http_exception::status_exception;

status_exception!(GatewayTimeoutException, GatewayTimeout, "Gateway Timeout");
