//! Source: nestjs-upstream/packages/core/injector/settlement-signal.ts.

use std::collections::HashSet;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettlementSignal {
    refs: HashSet<String>,
    completed: bool,
    settled: Option<Result<(), String>>,
}

impl SettlementSignal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn complete(&mut self) {
        self.completed = true;
        self.settled = Some(Ok(()));
    }

    pub fn error(&mut self, err: impl Into<String>) {
        self.completed = true;
        self.settled = Some(Err(err.into()));
    }

    pub fn as_result(&self) -> Option<Result<(), &str>> {
        self.settled
            .as_ref()
            .map(|result| result.as_ref().map(|_| ()).map_err(String::as_str))
    }

    pub fn insert_ref(&mut self, wrapper_id: impl Into<String>) {
        self.refs.insert(wrapper_id.into());
    }

    pub fn is_cycle(&self, wrapper_id: &str) -> bool {
        !self.completed && self.refs.contains(wrapper_id)
    }
}
