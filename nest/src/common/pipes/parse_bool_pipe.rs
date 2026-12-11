//! Source: nestjs-upstream/packages/common/pipes/parse-bool.pipe.ts.

use super::ParsePipeError;

pub struct ParseBoolPipe;

impl ParseBoolPipe {
    pub fn transform(value: impl AsRef<str>) -> Result<bool, ParsePipeError> {
        let value = value.as_ref().trim();
        match value {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(ParsePipeError::new(
                "ParseBoolPipe",
                value,
                "expected \"true\" or \"false\"",
            )),
        }
    }
}
