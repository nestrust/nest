use crate::HttpValue;
use serde_json::Value;

const PROTO_KEYS: [&str; 3] = ["__proto__", "prototype", "constructor"];

pub fn stripProtoKeys(value: &mut Value) {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        match value {
            Value::Object(properties) => {
                for key in PROTO_KEYS {
                    properties.remove(key);
                }
                pending.extend(properties.values_mut());
            }
            Value::Array(values) => pending.extend(values.iter_mut()),
            _ => {}
        }
    }
}

pub(crate) fn stripHttpProtoKeys(value: &mut HttpValue) {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        match value {
            HttpValue::Object(properties) => {
                for key in PROTO_KEYS {
                    properties.remove(key);
                }
                pending.extend(properties.values_mut());
            }
            HttpValue::Array(values) => pending.extend(values.iter_mut()),
            _ => {}
        }
    }
}
