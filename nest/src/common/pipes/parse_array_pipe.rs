//! Source: nestjs-upstream/packages/common/pipes/parse-array.pipe.ts.

use super::ParsePipeError;
use std::str::FromStr;

pub struct ParseArrayPipe {
    pub separator: char,
    pub optional: bool,
}

impl ParseArrayPipe {
    pub fn new() -> Self {
        Self {
            separator: ',',
            optional: false,
        }
    }

    pub fn with_separator(mut self, separator: char) -> Self {
        self.separator = separator;
        self
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn transform<T>(&self, value: impl AsRef<str>) -> Result<Vec<T>, ParsePipeError>
    where
        T: FromStr,
    {
        let value = value.as_ref();
        if value.is_empty() {
            return if self.optional {
                Ok(Vec::new())
            } else {
                Err(ParsePipeError::new(
                    "ParseArrayPipe",
                    value,
                    "expected a non-empty array string",
                ))
            };
        }

        value
            .split(self.separator)
            .map(str::trim)
            .map(|item| {
                item.parse::<T>().map_err(|_| {
                    ParsePipeError::new("ParseArrayPipe", item, "array item failed to parse")
                })
            })
            .collect()
    }
}

impl Default for ParseArrayPipe {
    fn default() -> Self {
        Self::new()
    }
}
