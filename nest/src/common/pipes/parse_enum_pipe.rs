//! Source: nestjs-upstream/packages/common/pipes/parse-enum.pipe.ts.

use super::ParsePipeError;

pub struct ParseEnumPipe<'a> {
    allowed_values: &'a [&'a str],
    pub optional: bool,
}

impl<'a> ParseEnumPipe<'a> {
    pub fn new(allowed_values: &'a [&'a str]) -> Result<Self, ParsePipeError> {
        if allowed_values.is_empty() {
            return Err(ParsePipeError::new(
                "ParseEnumPipe",
                "",
                "\"ParseEnumPipe\" requires enum values",
            ));
        }
        Ok(Self {
            allowed_values,
            optional: false,
        })
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn transform<'value>(&self, value: &'value str) -> Result<&'value str, ParsePipeError> {
        if self.allowed_values.contains(&value) {
            Ok(value)
        } else {
            Err(ParsePipeError::new(
                "ParseEnumPipe",
                value,
                "Validation failed (enum string is expected)",
            ))
        }
    }

    pub fn transform_option<'value>(
        &self,
        value: Option<&'value str>,
    ) -> Result<Option<&'value str>, ParsePipeError> {
        match value {
            Some(value) => self.transform(value).map(Some),
            None if self.optional => Ok(None),
            None => Err(ParsePipeError::new(
                "ParseEnumPipe",
                "",
                "Validation failed (enum string is expected)",
            )),
        }
    }
}
