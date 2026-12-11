//! Source: nestjs-upstream/packages/core/guards/guards-consumer.ts.

use crate::core::helpers::ExecutionContextHost;
use crate::core::metadata::{ControllerMetadata, HandlerId};

pub trait CanActivate {
    fn can_activate(&self, _context: &ExecutionContextHost) -> bool {
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardActivationResult {
    Boolean(bool),
    PromiseResolved(bool),
    Observable(Vec<bool>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardActivationError {
    EmptyObservable,
}

impl From<bool> for GuardActivationResult {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuardsConsumer;

impl GuardsConsumer {
    pub fn try_activate(
        &self,
        guards: &[&dyn CanActivate],
        context: &ExecutionContextHost,
    ) -> bool {
        guards.iter().all(|guard| guard.can_activate(context))
    }

    pub fn try_activate_results(
        &self,
        results: impl IntoIterator<Item = GuardActivationResult>,
    ) -> Result<bool, GuardActivationError> {
        for result in results {
            if !self.pick_result(result)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn create_context(
        &self,
        args: impl IntoIterator<Item = impl Into<String>>,
        instance: Option<&ControllerMetadata>,
        callback: Option<&HandlerId>,
    ) -> ExecutionContextHost {
        let mut context = ExecutionContextHost::new(args);
        if let Some(instance) = instance {
            context.set_class_name(instance.token.label());
        }
        if let Some(callback) = callback {
            context.set_handler_id(callback);
        }
        context
    }

    pub fn pick_result(&self, result: GuardActivationResult) -> Result<bool, GuardActivationError> {
        match result {
            GuardActivationResult::Boolean(value)
            | GuardActivationResult::PromiseResolved(value) => Ok(value),
            GuardActivationResult::Observable(values) => values
                .last()
                .copied()
                .ok_or(GuardActivationError::EmptyObservable),
        }
    }
}
