use serde_json::Value;
use std::sync::Arc;
pub const DEFAULT_REDACT_CENSOR: &str = "[REDACTED]";
pub type Redactor = Arc<dyn Fn(&mut Value) + Send + Sync>;
#[derive(Clone)]
pub struct RedactOptions {
    pub paths: Vec<String>,
    pub censor: Value,
    pub remove: bool,
}
impl Default for RedactOptions {
    fn default() -> Self {
        Self {
            paths: Vec::new(),
            censor: Value::from(DEFAULT_REDACT_CENSOR),
            remove: false,
        }
    }
}

pub fn createRedactor(options: RedactOptions) -> Redactor {
    let paths: Vec<_> = options
        .paths
        .iter()
        .filter_map(|path| {
            let normalized = path.replace('[', ".").replace(']', "");
            let parts: Vec<_> = normalized
                .split('.')
                .map(|part| part.trim_matches(['\'', '"']).to_owned())
                .filter(|part| !part.is_empty())
                .collect();
            (!parts.is_empty()).then_some(parts)
        })
        .collect();
    Arc::new(move |value| {
        for path in &paths {
            redactPath(value, path, &options);
        }
    })
}

fn redactPath(value: &mut Value, path: &[String], options: &RedactOptions) {
    let Some((key, rest)) = path.split_first() else {
        return;
    };
    let wildcard = key == "*";
    match value {
        Value::Object(values) if rest.is_empty() && options.remove => {
            if wildcard {
                values.clear();
            } else {
                values.remove(key);
            }
        }
        Value::Object(values) if wildcard => {
            for child in values.values_mut() {
                redactChild(child, rest, options);
            }
        }
        Value::Object(values) => {
            if let Some(child) = values.get_mut(key) {
                redactChild(child, rest, options);
            }
        }
        Value::Array(values) if wildcard => {
            for child in values {
                redactChild(child, rest, options);
            }
        }
        Value::Array(values) => {
            if let Some(child) = key
                .parse::<usize>()
                .ok()
                .and_then(|index| values.get_mut(index))
            {
                redactChild(child, rest, options);
            }
        }
        _ => {}
    }
}
fn redactChild(child: &mut Value, path: &[String], options: &RedactOptions) {
    if path.is_empty() {
        *child = if options.remove {
            Value::Null
        } else {
            options.censor.clone()
        };
    } else {
        redactPath(child, path, options);
    }
}
