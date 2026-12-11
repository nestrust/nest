//! Upstream source: `../nest-cli/lib/package-managers/package-manager.ts`.

use std::str::FromStr;

use super::{PackageManager, PackageManagerError};

pub fn parse_package_manager(value: &str) -> Result<PackageManager, PackageManagerError> {
    PackageManager::from_str(value)
}

pub fn package_manager_name(manager: PackageManager) -> &'static str {
    manager.as_str()
}
