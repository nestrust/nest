//! Upstream source: `../nest-cli/commands/build.command.ts`.

use crate::actions::ActionKind;

use super::abstract_command::AbstractCommand;
use super::{CommandName, CommandSpec, command_spec};

/// Typed wrapper for upstream `BuildCommand`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildCommand;

impl BuildCommand {
    pub const fn new() -> Self {
        Self
    }

    pub fn spec(&self) -> &'static CommandSpec {
        command_spec(CommandName::Build).expect("build command spec")
    }

    pub const fn action_kind(&self) -> ActionKind {
        ActionKind::Build
    }
}

impl AbstractCommand for BuildCommand {
    fn command_name(&self) -> CommandName {
        CommandName::Build
    }
}
