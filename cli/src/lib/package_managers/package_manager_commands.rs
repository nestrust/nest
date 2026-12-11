//! Upstream source: `../nest-cli/lib/package-managers/package-manager-commands.ts`.

use super::{PackageManager, PackageManagerCommands};

pub fn commands_for(manager: PackageManager) -> PackageManagerCommands {
    manager.commands()
}
