//! Port path for upstream `packages/common/interfaces/features/pipe-transform.interface`.

use serde_json::Value as JsonValue;

pub trait PipeTransform<I = JsonValue, O = JsonValue> {
    fn transform(&self, value: I) -> O;
}
