//! Upstream source: `../nest-cli/lib/utils/type-assertions.ts`.

use serde_json::Value;

pub fn assert_non_array(value: &Value) -> Result<(), TypeAssertionError> {
    if value.is_array() {
        Err(TypeAssertionError::ExpectedNonArray)
    } else {
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeAssertionError {
    ExpectedNonArray,
}

impl std::fmt::Display for TypeAssertionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ExpectedNonArray => formatter.write_str("Expected a non-array value"),
        }
    }
}

impl std::error::Error for TypeAssertionError {}
