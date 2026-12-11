//! Source: nestjs-upstream/packages/common/exceptions/bad-gateway-exception.ts.

use super::http_exception::status_exception;

status_exception!(BadGatewayException, BadGateway, "Bad Gateway");
