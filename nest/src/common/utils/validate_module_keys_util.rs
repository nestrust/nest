//! Source: nestjs-upstream/packages/common/utils/validate-module-keys.util.ts.

use crate::common::constants::{
    MODULE_METADATA_CONTROLLERS, MODULE_METADATA_EXPORTS, MODULE_METADATA_IMPORTS,
    MODULE_METADATA_PROVIDERS,
};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidModuleConfigError {
    message: String,
}

impl InvalidModuleConfigError {
    pub fn new(property: impl AsRef<str>) -> Self {
        Self {
            message: format!(
                "Invalid property '{}' passed into the @Module() decorator.",
                property.as_ref()
            ),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for InvalidModuleConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl std::error::Error for InvalidModuleConfigError {}

pub const MODULE_METADATA_KEYS: [&str; 4] = [
    MODULE_METADATA_IMPORTS,
    MODULE_METADATA_EXPORTS,
    MODULE_METADATA_CONTROLLERS,
    MODULE_METADATA_PROVIDERS,
];

pub fn validate_module_keys<'a>(
    keys: impl IntoIterator<Item = &'a str>,
) -> Result<(), InvalidModuleConfigError> {
    for key in keys {
        if !MODULE_METADATA_KEYS.contains(&key) {
            return Err(InvalidModuleConfigError::new(key));
        }
    }
    Ok(())
}
