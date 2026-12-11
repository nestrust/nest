use super::{PipeOptions, native_pipe::http_value_pipe};
use crate::{HttpError, HttpValue};

pub type ParseEnumPipeOptions = PipeOptions;
const MESSAGE: &str = "Validation failed (enum string is expected)";

#[derive(Clone, Default)]
pub struct ParseEnumPipe {
    values: Vec<HttpValue>,
    options: ParseEnumPipeOptions,
}
impl ParseEnumPipe {
    pub fn new(values: impl IntoIterator<Item = HttpValue>, options: ParseEnumPipeOptions) -> Self {
        Self {
            values: values.into_iter().collect(),
            options,
        }
    }

    pub fn transform(&self, value: &HttpValue) -> Result<HttpValue, HttpError> {
        if self.options.optionalNull(value) || self.values.contains(value) {
            return Ok(value.clone());
        }
        if let HttpValue::String(value) = value {
            for candidate in &self.values {
                let matches = match candidate {
                    HttpValue::Number(number) => number.to_string() == *value,
                    HttpValue::Integer(number) => number.to_string() == *value,
                    HttpValue::Unsigned(number) => number.to_string() == *value,
                    _ => false,
                };
                if matches {
                    return Ok(candidate.clone());
                }
            }
        }
        Err(self.options.error(MESSAGE))
    }
    pub fn getEnumValues(&self) -> &[HttpValue] {
        &self.values
    }
}
http_value_pipe!(ParseEnumPipe, MESSAGE);
