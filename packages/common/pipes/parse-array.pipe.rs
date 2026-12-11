use super::{
    PipeOptions, StandardSchema,
    native_pipe::{NativePipe, TransformFuture, asHttpValue, native_pipe},
    parse_float_pipe::parseFinite,
};
use crate::{
    HttpError, HttpValue, Instance,
    contracts::json_value::{from_json, to_json},
    contracts::pipe::PipeArgumentMetadata,
};
use crate::{HttpStatus, httpErrorByCode};
use std::sync::Arc;

const EXPECTED: &str = "Validation failed (parsable array expected)";
#[derive(Clone, Default)]
pub enum ArrayItemType {
    #[default]
    Any,
    String,
    Number,
    Boolean,
    Schema(StandardSchema),
}

#[derive(Clone, Default)]
pub struct ParseArrayOptions {
    pub items: ArrayItemType,
    pub separator: Option<String>,
    pub stopAtFirstError: Option<bool>,
    pub pipe: PipeOptions,
}
#[derive(Clone, Default)]
pub struct ParseArrayPipe {
    options: ParseArrayOptions,
}
impl ParseArrayPipe {
    pub fn new(options: ParseArrayOptions) -> Self {
        Self { options }
    }
    pub async fn transform(&self, value: &HttpValue) -> Result<HttpValue, HttpError> {
        if self.options.pipe.optionalNull(value) {
            return Ok(value.clone());
        }
        let mut values = match value {
            HttpValue::Array(values) => values.clone(),
            HttpValue::String(value) if !value.trim().is_empty() => {
                let separator = self
                    .options
                    .separator
                    .as_deref()
                    .filter(|value| !value.is_empty())
                    .unwrap_or(",");
                value
                    .trim()
                    .split(separator)
                    .map(|item| HttpValue::String(item.to_owned()))
                    .collect()
            }
            _ => return Err(self.options.pipe.error(EXPECTED)),
        };
        let mut errors = Vec::new();
        for (index, value) in values.iter_mut().enumerate() {
            match self.validateItem(value).await {
                Ok(item) => *value = item,
                Err(error) => {
                    let message = format!("[{index}] {error}");
                    if self.options.stopAtFirstError != Some(false) {
                        return Err(self.options.pipe.error(message));
                    }
                    errors.push(message);
                }
            }
        }
        if errors.is_empty() {
            return Ok(HttpValue::Array(values));
        }
        if let Some(factory) = &self.options.pipe.exceptionFactory {
            Err(factory(errors.join(", ")))
        } else {
            Err(httpErrorByCode(
                self.options
                    .pipe
                    .errorHttpStatusCode
                    .unwrap_or(HttpStatus::BAD_REQUEST),
                errors,
            ))
        }
    }

    async fn validateItem(&self, item: &HttpValue) -> Result<HttpValue, String> {
        let parsed = if let HttpValue::String(value) = item {
            if matches!(
                &self.options.items,
                ArrayItemType::String | ArrayItemType::Any
            ) {
                item.clone()
            } else {
                serde_json::from_str(value)
                    .ok()
                    .and_then(|value| from_json(value).ok())
                    .unwrap_or_else(|| item.clone())
            }
        } else {
            item.clone()
        };
        match &self.options.items {
            ArrayItemType::Any => Ok(parsed),
            ArrayItemType::String => match parsed {
                HttpValue::String(_) => Ok(parsed),
                _ => Ok(HttpValue::String(to_json(&parsed)?.to_string())),
            },
            ArrayItemType::Number => {
                let number = if let HttpValue::String(value) = &parsed {
                    parseFinite(&HttpValue::String(value.trim().into()))
                } else {
                    parseFinite(&parsed)
                };
                number
                    .map(HttpValue::Number)
                    .ok_or_else(|| "item must be a number".into())
            }
            ArrayItemType::Boolean => match parsed {
                HttpValue::Bool(_) => Ok(parsed),
                _ => Err("item must be a boolean value".into()),
            },
            ArrayItemType::Schema(schema) => {
                let value = schema
                    .validate(Arc::new(parsed), None)
                    .await
                    .map_err(|issues| {
                        issues
                            .into_iter()
                            .map(|issue| issue.formatMessage())
                            .collect::<Vec<_>>()
                            .join(", ")
                    })?;
                asHttpValue(&value)
                    .ok_or_else(|| "schema returned an unsupported array item".into())
            }
        }
    }
}
impl NativePipe for ParseArrayPipe {
    fn run(self: Arc<Self>, value: Instance, _: PipeArgumentMetadata) -> TransformFuture {
        Box::pin(async move {
            let value = asHttpValue(&value).ok_or_else(|| self.options.pipe.error(EXPECTED))?;
            Ok(Arc::new(self.transform(&value).await?) as Instance)
        })
    }
}
native_pipe!(ParseArrayPipe);
