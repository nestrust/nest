//! Upstream source: `../nest-cli/commands/add.command.ts`.

use crate::actions::ActionKind;

use super::abstract_command::AbstractCommand;
use super::{CommandName, CommandSpec, command_spec};

/// Typed wrapper for upstream `AddCommand`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AddCommand;

impl AddCommand {
    pub const fn new() -> Self {
        Self
    }

    pub fn spec(&self) -> &'static CommandSpec {
        command_spec(CommandName::Add).expect("add command spec")
    }

    pub const fn action_kind(&self) -> ActionKind {
        ActionKind::Add
    }
}

impl AbstractCommand for AddCommand {
    fn command_name(&self) -> CommandName {
        CommandName::Add
    }
}
