//! Source: nestjs-upstream/packages/common/pipes/parse-float.pipe.ts.

use super::ParsePipeError;

pub struct ParseFloatPipe;

impl ParseFloatPipe {
    pub fn transform(value: impl AsRef<str>) -> Result<f64, ParsePipeError> {
        let value = value.as_ref().trim();
        value.parse::<f64>().map_err(|_| {
            ParsePipeError::new("ParseFloatPipe", value, "expected a floating point string")
        })
    }
}
