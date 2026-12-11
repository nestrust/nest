use super::{PipeOptions, native_pipe::http_value_pipe};
use crate::{HttpError, HttpValue};

pub type ParseBoolPipeOptions = PipeOptions;
const MESSAGE: &str = "Validation failed (boolean string is expected)";

#[derive(Clone, Default)]
pub struct ParseBoolPipe {
    options: ParseBoolPipeOptions,
}
impl ParseBoolPipe {
    pub fn new(options: ParseBoolPipeOptions) -> Self {
        Self { options }
    }
    pub fn transform(&self, value: &HttpValue) -> Result<HttpValue, HttpError> {
        match value {
            HttpValue::Bool(_) => Ok(value.clone()),
            HttpValue::Null if self.options.optional => Ok(value.clone()),
            HttpValue::String(text) if text == "true" => Ok(HttpValue::Bool(true)),
            HttpValue::String(text) if text == "false" => Ok(HttpValue::Bool(false)),
            _ => Err(self.options.error(MESSAGE)),
        }
    }
}
http_value_pipe!(ParseBoolPipe, MESSAGE);
