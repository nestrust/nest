//! Port path for upstream `packages/common/interfaces/exceptions/exception-filter.interface`.

use serde_json::Value as JsonValue;

pub trait ExceptionFilter<T = JsonValue> {
    fn catch(&self, _exception: T) {}
}
