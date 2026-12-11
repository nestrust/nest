//! Port map for upstream `lib/utils/raw.util.ts`.

use serde_json::{Map, Value};

use crate::mongoose_constants::RAW_OBJECT_DEFINITION;

pub fn raw(mut definition: Map<String, Value>) -> Map<String, Value> {
    definition.insert(RAW_OBJECT_DEFINITION.to_string(), Value::Bool(true));
    definition
}
