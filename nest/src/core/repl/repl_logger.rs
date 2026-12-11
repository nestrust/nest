//! Source: nestjs-upstream/packages/core/repl/repl-logger.ts.

use crate::core::repl::{
    NEST_APPLICATION_LOG_CONTEXT, ROUTER_EXPLORER_LOG_CONTEXT, ROUTES_RESOLVER_LOG_CONTEXT,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplLogger {
    entries: Vec<String>,
}

impl ReplLogger {
    pub fn log(&mut self, message: impl Into<String>, context: Option<&str>) {
        if matches!(
            context,
            Some(ROUTES_RESOLVER_LOG_CONTEXT)
                | Some(ROUTER_EXPLORER_LOG_CONTEXT)
                | Some(NEST_APPLICATION_LOG_CONTEXT)
        ) {
            return;
        }
        self.entries.push(message.into());
    }

    pub fn debug(&mut self, message: impl Into<String>) {
        self.entries.push(message.into());
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }
}
