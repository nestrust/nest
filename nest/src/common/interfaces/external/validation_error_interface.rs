//! Port path for upstream `packages/common/interfaces/external/validation-error.interface`.

use serde_json::Value as JsonValue;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationError {
    pub target: Option<JsonValue>,
    pub property: String,
    pub value: Option<JsonValue>,
    pub constraints: BTreeMap<String, String>,
    pub children: Vec<ValidationError>,
}
