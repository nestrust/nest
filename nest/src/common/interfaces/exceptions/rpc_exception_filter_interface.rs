//! Port path for upstream `packages/common/interfaces/exceptions/rpc-exception-filter.interface`.

use super::ExceptionFilter;
use serde_json::Value as JsonValue;

pub trait RpcExceptionFilter<T = JsonValue>: ExceptionFilter<T> {}
