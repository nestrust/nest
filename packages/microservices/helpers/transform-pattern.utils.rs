use serde_json::Value;
pub fn transformPatternToRoute(pattern: &Value) -> String {
    fn sorted(value: &Value) -> Value {
        match value {
            Value::Object(fields) => {
                let ordered: std::collections::BTreeMap<_, _> = fields
                    .iter()
                    .map(|(key, value)| (key.clone(), sorted(value)))
                    .collect();
                Value::Object(ordered.into_iter().collect())
            }
            Value::Array(values) => Value::Array(values.iter().map(sorted).collect()),
            value => value.clone(),
        }
    }
    match pattern {
        Value::String(pattern) => pattern.clone(),
        pattern => sorted(pattern).to_string(),
    }
}
