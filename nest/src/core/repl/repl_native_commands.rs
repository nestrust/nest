//! Source: nestjs-upstream/packages/core/repl/repl-native-commands.ts.

use crate::core::repl::ReplServer;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplCommand {
    pub help: String,
}

impl ReplCommand {
    pub fn new(help: impl Into<String>) -> Self {
        Self { help: help.into() }
    }
}

pub fn define_default_commands_on_repl(repl_server: &mut ReplServer) {
    repl_server.define_command("help", ReplCommand::new("Show REPL options"));
}
