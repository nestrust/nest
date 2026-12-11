//! Port of upstream `packages/common/utils/load-package.util.ts`.

use crate::common::services::Logger;
use std::fmt;

pub fn missing_required_dependency(
    package_name: impl AsRef<str>,
    reason: impl AsRef<str>,
) -> String {
    format!(
        "The \"{}\" package is missing. Please, make sure to install it to take advantage of {}.",
        package_name.as_ref(),
        reason.as_ref()
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadPackageError {
    package_name: String,
    context: String,
    message: String,
}

impl LoadPackageError {
    fn new(package_name: impl Into<String>, context: impl Into<String>) -> Self {
        let package_name = package_name.into();
        let context = context.into();
        let message = missing_required_dependency(&package_name, &context);

        Self {
            package_name,
            context,
            message,
        }
    }

    pub fn package_name(&self) -> &str {
        &self.package_name
    }

    pub fn context(&self) -> &str {
        &self.context
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for LoadPackageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl std::error::Error for LoadPackageError {}

/// Rust analogue of upstream `utils/load-package.util.ts`.
///
/// TypeScript calls `require(packageName)` when no loader is supplied. Rust has
/// no dynamic package loader with the same semantics, so callers provide the
/// crate-specific loader closure explicitly. The error branch mirrors upstream:
/// log with the `PackageLoader` context and flush buffered logs before returning
/// the failure to the caller.
pub fn load_package<T, E>(
    package_name: impl Into<String>,
    context: impl Into<String>,
    loader_fn: impl FnOnce() -> Result<T, E>,
) -> Result<T, LoadPackageError> {
    let package_name = package_name.into();
    let context = context.into();

    match loader_fn() {
        Ok(package) => Ok(package),
        Err(_error) => {
            let error = LoadPackageError::new(package_name, context);
            Logger::with_context("PackageLoader").error(error.message().to_owned(), &[]);
            Logger::flush();
            Err(error)
        }
    }
}
