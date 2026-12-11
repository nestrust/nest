//! Source: nestjs-upstream/packages/common/pipes/parse-int.pipe.ts.

use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsePipeError {
    pub pipe: &'static str,
    pub value: String,
    pub message: &'static str,
}

impl ParsePipeError {
    pub(crate) fn new(pipe: &'static str, value: impl Into<String>, message: &'static str) -> Self {
        Self {
            pipe,
            value: value.into(),
            message,
        }
    }
}

impl fmt::Display for ParsePipeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} failed for {:?}: {}",
            self.pipe, self.value, self.message
        )
    }
}

impl std::error::Error for ParsePipeError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseIntPipe;

impl ParseIntPipe {
    pub fn transform<T>(value: impl AsRef<str>) -> Result<T, ParsePipeError>
    where
        T: FromStr,
    {
        let value = value.as_ref().trim();
        value
            .parse::<T>()
            .map_err(|_| ParsePipeError::new("ParseIntPipe", value, "expected an integer string"))
    }
}
